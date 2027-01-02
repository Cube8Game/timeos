use core::cell::RefCell;

use alloc::{
    collections::BTreeMap,
    format,
    rc::Rc,
    string::{String, ToString as _},
    vec::Vec,
};

use crate::{
    console::Console,
    input::{
        handler::{CharOrKey, TextInputHandlerFallbackKey},
        keyboard::KeyboardKey::{self},
    },
    output::handler::ConsoleOutputHandler,
    shutdown::ShutdownManager,
    uefi::{runtime_services::EfiLoadOption, text::EfiString},
};

pub struct CliLineBuffer {
    buffer: String,
    initial_cursor_position: (usize, usize),
    cursor_position: usize,
}

impl CliLineBuffer {
    pub fn new(console: &mut Console) -> Self {
        Self {
            buffer: String::new(),
            initial_cursor_position: console.get_cursor_position(),
            cursor_position: 0,
        }
    }

    pub fn get_string_buffer(&self) -> &str {
        &self.buffer
    }

    pub fn update_cursor_position(&mut self, console: &mut Console) {
        console.set_cursor_position(
            self.initial_cursor_position.0 + self.cursor_position,
            self.initial_cursor_position.1,
        );
    }

    pub fn set_string_buffer(&mut self, buffer: String, console: &mut Console) {
        if buffer.len() < self.buffer.len() {
            console.set_cursor_position(
                self.initial_cursor_position.0 + buffer.len(),
                self.initial_cursor_position.1,
            );
            console
                .output_handler
                .write(&" ".repeat(self.buffer.len() - buffer.len()));
        }
        self.buffer = buffer;
        console.set_cursor_position(
            self.initial_cursor_position.0,
            self.initial_cursor_position.1,
        );
        console.output_handler.write(&self.buffer);
        self.update_cursor_position(console);
    }

    pub fn pop(&mut self, console: &mut Console) {
        if self.cursor_position == 0 {
            return;
        }
        self.move_cursor(-1, console);
        self.set_string_buffer(
            [
                self.buffer.get(..self.cursor_position).unwrap_or(""),
                self.buffer.get(self.cursor_position + 1..).unwrap_or(""),
            ]
            .concat(),
            console,
        );
    }

    pub fn push(&mut self, c: char, console: &mut Console) {
        self.set_string_buffer(
            [
                self.buffer.get(..self.cursor_position).unwrap_or(""),
                c.to_string().as_str(),
                self.buffer.get(self.cursor_position..).unwrap_or(""),
            ]
            .concat(),
            console,
        );
        self.move_cursor(1, console);
    }

    pub fn move_cursor(&mut self, offset: isize, console: &mut Console) {
        let new_cursor_position =
            (self.cursor_position as isize + offset).clamp(0, self.buffer.len() as isize);
        if new_cursor_position < 0 {
            return;
        }
        if new_cursor_position > self.buffer.len() as isize {
            return;
        }
        let new_cursor_position = new_cursor_position as usize;
        self.cursor_position = new_cursor_position;
        self.update_cursor_position(console);
    }

    pub fn reset_cursor(&mut self, console: &mut Console) {
        self.cursor_position = 0;
        self.update_cursor_position(console);
    }

    pub fn set_cursor_position(&mut self, position: usize, console: &mut Console) {
        self.reset_cursor(console);
        self.move_cursor(position as isize, console);
    }
}

pub trait Cli {
    fn get_console(&mut self) -> &mut Console;
    fn get_input_handler(&mut self) -> &mut dyn TextInputHandlerFallbackKey {
        self.get_console().input_handler.as_mut()
    }
    fn get_output_handler(&mut self) -> &mut dyn ConsoleOutputHandler {
        self.get_console().output_handler.as_mut()
    }
    fn on_line_entered(&mut self, line: &str);
    fn print(&mut self, message: &str) {
        self.get_output_handler().write(message);
    }
    fn print_line(&mut self, message: &str) {
        self.get_output_handler().write_line(message);
    }
    fn set_prompt(&mut self, _prompt: &str) {}
    fn get_prompt(&self) -> &str {
        "timeos"
    }
    fn show_prompt(&mut self) {
        let prompt = self.get_prompt().to_string();
        self.print(&prompt);
        self.print("> ");
    }
    fn show_initial_message(&mut self) {
        self.print_line("Welcome to TimeOS");
    }
    fn show_cursor(&mut self) {
        self.get_console().show_cursor();
    }
    fn hide_cursor(&mut self) {
        self.get_console().hide_cursor();
    }
    fn clear(&mut self) {
        self.get_console().clear();
    }
    fn complete(&mut self, _line: &str) -> Option<String> {
        None
    }
    fn start(&mut self) -> ! {
        self.show_initial_message();
        self.show_prompt();
        let mut buffer = CliLineBuffer::new(self.get_console());
        let mut history: Vec<String> = Vec::new();
        let mut history_position = 0;
        loop {
            let c = self.get_input_handler().wait_for_character_or_key();
            match c {
                CharOrKey::Char('\n') | CharOrKey::Char('\r') => {
                    self.get_output_handler().write_line("");
                    self.on_line_entered(buffer.get_string_buffer());
                    self.show_prompt();
                    history.push(buffer.get_string_buffer().to_string());
                    history_position = history.len();
                    buffer = CliLineBuffer::new(self.get_console());
                }
                CharOrKey::Char('\t') => {
                    if let Some(completion) = self.complete(buffer.get_string_buffer()) {
                        // Currently only completes from the end of the line
                        buffer.set_string_buffer(completion, self.get_console());
                        buffer.set_cursor_position(
                            buffer.get_string_buffer().len(),
                            self.get_console(),
                        );
                    }
                }
                CharOrKey::Char('\x08') => {
                    if !buffer.get_string_buffer().is_empty() {
                        buffer.pop(self.get_console());
                    }
                }
                CharOrKey::Char(' ') => {
                    buffer.push(' ', self.get_console());
                }
                CharOrKey::Char(c) => {
                    buffer.push(c, self.get_console());
                }
                CharOrKey::Key(KeyboardKey::Left) => {
                    buffer.move_cursor(-1, self.get_console());
                }
                CharOrKey::Key(KeyboardKey::Right) => {
                    buffer.move_cursor(1, self.get_console());
                }
                CharOrKey::Key(KeyboardKey::Up) => {
                    if history_position > 0 {
                        history_position -= 1;
                    }
                    if let Some(previous_command) = history.get(history_position) {
                        buffer.set_string_buffer(previous_command.clone(), self.get_console());
                        buffer.set_cursor_position(previous_command.len(), self.get_console());
                    }
                }
                CharOrKey::Key(KeyboardKey::Down) => {
                    if history_position >= history.len() {
                        buffer.set_string_buffer(String::new(), self.get_console());
                        continue;
                    }
                    let next_command = match history.get(history_position + 1) {
                        Some(command) => command.clone(),
                        None => String::new(),
                    };
                    history_position += 1;
                    let command_length = next_command.len();
                    buffer.set_string_buffer(next_command, self.get_console());
                    buffer.set_cursor_position(command_length, self.get_console());
                }
                CharOrKey::Key(_) => {}
            }
        }
    }
}

#[derive(Clone)]
pub struct SimpleCommand {
    function: Rc<RefCell<dyn FnMut(&mut SimpleCli, Vec<String>)>>,
    usage: String,
    description: String,
}

impl SimpleCommand {
    pub fn new<F: 'static + FnMut(&mut SimpleCli, Vec<String>)>(
        function: F,
        usage: String,
        description: String,
    ) -> Self {
        Self {
            function: Rc::new(RefCell::new(function)),
            usage,
            description,
        }
    }
}

const STARTUP_ASCII: &str = "###### ###### ### ### ######
###### ###### ####### ######
  ##     ##   ## # ## ####  
  ##     ##   ##   ## ##    
  ##   ###### ##   ## ######
  ##   ###### ##   ## ######
                            
        #####   #####       
       ####### ######       
       ##   ## ##           
       ##   ## #####        
       ##   ##  #####       
       ##   ##     ##       
       ####### ######       
        #####  #####        ";

pub struct SimpleCli<'a> {
    pub console: Console,
    commands: BTreeMap<String, SimpleCommand>,
    shutdown_manager: &'a mut dyn ShutdownManager,
    uefi_boot_services: Option<&'a mut crate::uefi::boot_services::EfiBootServices>,
    uefi_runtime_services: Option<&'a mut crate::uefi::runtime_services::EfiRuntimeServices>,
    uefi_image: Option<crate::uefi::types::EfiHandle>,
    uefi_boot_order_cache: Option<Vec<(u16, EfiLoadOption)>>,
    prompt: String,
}

impl<'a> SimpleCli<'a> {
    pub fn new(console: Console, shutdown_manager: &'a mut dyn ShutdownManager) -> Self {
        let mut commands = BTreeMap::new();
        commands.insert(
            "echo".to_string(),
            SimpleCommand::new(
                |cli: &mut SimpleCli, args: Vec<String>| {
                    cli.print_line(&args.join(" "));
                },
                "<message>".to_string(),
                "Print a message to the screen".to_string(),
            ),
        );
        commands.insert(
            "cursor".to_string(),
            SimpleCommand::new(
                |cli: &mut SimpleCli, args: Vec<String>| {
                    if let Some(state) = args.iter().next() {
                        match state.as_str() {
                            "on" => {
                                cli.show_cursor();
                            }
                            "off" => {
                                cli.hide_cursor();
                            }
                            _ => {
                                cli.print("Unknown cursor state: \"");
                                cli.print(state);
                                cli.print("\".");
                            }
                        }
                    }
                },
                "<on/off>".to_string(),
                "Show or hide the console's cursor".to_string(),
            ),
        );
        commands.insert(
            "clear".to_string(),
            SimpleCommand::new(
                |cli: &mut SimpleCli, _args: Vec<String>| {
                    cli.clear();
                },
                "".to_string(),
                "Clears the screen".to_string(),
            ),
        );
        commands.insert(
            "shutdown".to_string(),
            SimpleCommand::new(
                |cli: &mut SimpleCli, _args: Vec<String>| {
                    cli.shutdown_manager.shutdown();
                },
                "".to_string(),
                "Shuts down the system".to_string(),
            ),
        );
        commands.insert(
            "reboot".to_string(),
            SimpleCommand::new(
                |cli: &mut SimpleCli, _args: Vec<String>| {
                    cli.shutdown_manager.reboot(false);
                },
                "".to_string(),
                "Reboots the system".to_string(),
            ),
        );
        commands.insert(
            "set-prompt".to_string(),
            SimpleCommand::new(
                |cli: &mut SimpleCli, args: Vec<String>| {
                    cli.set_prompt(&args.join(" "));
                },
                "<message>".to_string(),
                "Sets the command prompt".to_string(),
            ),
        );
        commands.insert(
            "help".to_string(),
            SimpleCommand::new(
                |cli: &mut SimpleCli, args: Vec<String>| {
                    cli.help(args);
                },
                "[command]".to_string(),
                "Prints a help message".to_string(),
            ),
        );
        Self {
            console,
            commands,
            shutdown_manager,
            uefi_boot_services: None,
            uefi_runtime_services: None,
            uefi_image: None,
            uefi_boot_order_cache: None,
            prompt: "timeos".to_string(),
        }
    }

    pub fn new_uefi(
        console: Console,
        shutdown_manager: &'a mut dyn ShutdownManager,
        uefi_boot_services: &'a mut crate::uefi::boot_services::EfiBootServices,
        uefi_runtime_services: &'a mut crate::uefi::runtime_services::EfiRuntimeServices,
        uefi_image: crate::uefi::types::EfiHandle,
    ) -> Self {
        let mut cli: SimpleCli<'_> = Self::new(console, shutdown_manager);
        cli.uefi_boot_services = Some(uefi_boot_services);
        cli.uefi_runtime_services = Some(uefi_runtime_services);
        cli.uefi_image = Some(uefi_image);
        cli.commands.insert(
            "uefi-debug-cache-bootorder".to_string(),
            SimpleCommand::new(
                |cli: &mut SimpleCli, _args: Vec<String>| {
                    if let Some(ref uefi_runtime_services) = cli.uefi_runtime_services {
                        let message = match uefi_runtime_services.get_boot_order() {
                            Ok(boot_order) => {
                                cli.uefi_boot_order_cache = Some(boot_order.clone());
                                &format!(
                                    "{:?}",
                                    boot_order
                                        .iter()
                                        .map(|(_name, boot_option)| boot_option.get_description())
                                        .collect::<Vec<EfiString>>()
                                )
                            }
                            Err(e) => &format!("{:?}", e),
                        };
                        cli.print_line(message);
                    }
                },
                "".to_string(),
                "Gets the BootOrder global variable from UEFI".to_string(),
            ),
        );
        cli.commands.insert(
            "uefi-debug-reboot-nth".to_string(),
            SimpleCommand::new(
                |cli: &mut SimpleCli, args: Vec<String>| {
                    let Some(n_str) = args.get(0) else {
                        cli.print("Please enter which boot option you want to proceed with.");
                        return;
                    };
                    let Ok(n): Result<usize, _> = n_str.parse() else {
                        cli.print("Please enter a number.");
                        return;
                    };
                    let Some(ref boot_order) = cli.uefi_boot_order_cache else {
                        cli.print("Boot order not cached.");
                        return;
                    };
                    let Some((boot_option, _)) = boot_order.get(n) else {
                        cli.print("Please enter a number in range.");
                        return;
                    };
                    let Some(ref runtime_services) = cli.uefi_runtime_services else {
                        cli.print("Runtime services not found.");
                        return;
                    };
                    let status = unsafe { runtime_services.set_next_boot(*boot_option) };
                    if !status.is_success() {
                        cli.print(&format!("Failed to set NextBoot: {:?}", status));
                        return;
                    }
                    cli.shutdown_manager.reboot(false);
                },
                "".to_string(),
                "Reboots into the nth entry in the cached BootOrder".to_string(),
            ),
        );
        cli
    }

    pub fn parse_args(args: &str) -> Vec<String> {
        let mut result = Vec::new();
        let mut current_arg = String::new();
        let mut in_quotes = false;
        for c in args.trim().chars() {
            match c {
                '"' => {
                    in_quotes = !in_quotes;
                }
                ' ' if !in_quotes => {
                    if !current_arg.is_empty() {
                        result.push(current_arg.clone());
                        current_arg.clear();
                    }
                }
                _ => {
                    current_arg.push(c);
                }
            }
        }
        if !current_arg.is_empty() {
            result.push(current_arg);
        }
        result
    }

    pub fn unknown_command(&mut self, command: &str) {
        self.print("Unknown command: \"");
        self.print(command);
        self.print_line("\"");
    }

    pub fn help_command(&mut self, name: &str, command: &SimpleCommand) {
        self.print(name);
        if command.usage != "" {
            self.print(" ");
            self.print(&command.usage);
        }
        self.print(" - ");
        self.print_line(&command.description);
    }

    pub fn help_all(&mut self) {
        self.print_line("Available commands:");
        for (name, command) in self.commands.clone() {
            self.print("    ");
            self.help_command(&name, &command);
        }
    }

    pub fn help(&mut self, args: Vec<String>) {
        if let Some(name) = args.get(0) {
            if let Some(command) = self.commands.get(name).cloned() {
                self.help_command(name, &command);
            } else {
                self.unknown_command(name);
            }
        } else {
            self.help_all();
        }
    }
}

impl<'a> Cli for SimpleCli<'a> {
    fn get_console(&mut self) -> &mut Console {
        &mut self.console
    }

    fn set_prompt(&mut self, prompt: &str) {
        self.prompt = prompt.to_string();
    }

    fn get_prompt(&self) -> &str {
        &self.prompt
    }

    fn show_initial_message(&mut self) {
        self.print_line(STARTUP_ASCII);
    }

    fn complete(&mut self, line: &str) -> Option<String> {
        let args = Self::parse_args(line);
        // Don't complete arguments for now, only complete the command name
        if args.len() > 1 {
            return None;
        }
        let line = args.get(0)?;
        let matches: Vec<&String> = self
            .commands
            .keys()
            .filter(|command| command.starts_with(line))
            .collect();
        if matches.len() == 1 {
            Some([matches[0], " "].concat())
        } else {
            None
        }
    }

    fn on_line_entered(&mut self, line: &str) {
        let mut args = Self::parse_args(line).into_iter();
        let command = if let Some(c) = args.next() {
            c.clone()
        } else {
            return;
        };
        let args = args.map(|arg| arg.to_string()).collect();
        if let Some(command) = self.commands.get(&command) {
            (command.function.clone().borrow_mut())(self, args)
        } else {
            self.unknown_command(&command);
        }
    }
}
