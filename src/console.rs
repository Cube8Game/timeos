use alloc::{
    boxed::Box,
    format,
    string::{String, ToString},
    vec::Vec,
};

use crate::{
    input::{handler::KeyboardInputHandler, keyboard::KeyboardKey},
    output::handler::ConsoleOutputHandler,
};

pub struct Console {
    pub input_handler: Box<dyn KeyboardInputHandler>,
    pub output_handler: Box<dyn ConsoleOutputHandler>,
}

impl Console {
    fn show_cursor(&mut self) {
        self.output_handler.show_cursor();
    }
    fn hide_cursor(&mut self) {
        self.output_handler.hide_cursor();
    }
}

pub trait Cli {
    fn get_console(&mut self) -> &mut Console;
    fn get_input_handler(&mut self) -> &mut dyn KeyboardInputHandler {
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
    fn show_prompt(&mut self) {
        self.print("> ");
    }
    fn show_cursor(&mut self) {
        self.get_console().show_cursor();
    }
    fn hide_cursor(&mut self) {
        self.get_console().hide_cursor();
    }
    fn start(&mut self) -> ! {
        self.show_prompt();
        let mut buffer = String::new();
        loop {
            let key = self.get_input_handler().wait_for_key();
            match key {
                KeyboardKey::Enter => {
                    self.get_output_handler().write_line("");
                    self.on_line_entered(&buffer);
                    buffer.clear();
                    self.show_prompt();
                }
                KeyboardKey::Backspace => {
                    if !buffer.is_empty() {
                        buffer.pop();
                        self.get_output_handler().write("\x08 \x08");
                    }
                }
                KeyboardKey::Space => {
                    buffer.push(' ');
                    self.get_output_handler().write(" ");
                }
                _ => {
                    if let Some(c) = key.to_alphanumeric_char() {
                        buffer.push(c);
                        self.get_output_handler().write(&c.to_string());
                    };
                }
            }
        }
    }
}

pub struct SimpleCli {
    pub console: Console,
}

impl Cli for SimpleCli {
    fn get_console(&mut self) -> &mut Console {
        &mut self.console
    }

    fn on_line_entered(&mut self, line: &str) {
        let commands = line.trim().split_whitespace();
        let first_command = commands.clone().next();
        match first_command {
            Some("echo") => {
                let message = commands.skip(1).collect::<Vec<&str>>().join(" ");
                self.print_line(&message);
            }
            Some("help") => {
                self.print_line("Available commands:");
                self.print_line("  echo <message> - Prints the message to the console");
                self.print_line("  help - Displays this help message");
            }
            Some(command) => {
                self.print_line(format!("Unknown command: {:?}", command).as_str());
            }
            None => {
                // No command entered, do nothing
            }
        }
    }
}
