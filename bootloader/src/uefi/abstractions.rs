use crate::{
    input::{
        handler::{
            // KeyboardInputHandler,
            TextInputHandler,
        },
        // keyboard::KeyboardKey,
    },
    output::handler::ConsoleOutputHandler,
    uefi::{
        boot_services::EfiBootServices,
        text::{input::EfiSimpleTextInputProtocol, output::EfiSimpleTextOutputProtocol},
    },
};

use core::fmt::Write as _;

// pub struct EfiKeyInputHandler<'a> {
//     pub key_input_protocol: &'a mut EfiSimpleTextInputProtocol,
//     pub boot_services: &'a mut EfiBootServices,
// }

// impl<'a> KeyboardInputHandler for EfiKeyInputHandler<'a> {
//     fn next_key(&mut self) -> Option<KeyboardKey> {
//         let key_input_protocol = &mut self.key_input_protocol;
//         if let Some(key) = key_input_protocol.read_key() {
//             Some(key)
//         } else {
//             None
//         }
//     }

//     fn wait_for_key(&mut self) -> KeyboardKey {
//         let key_input_protocol = &mut self.key_input_protocol;
//         key_input_protocol.wait_for_key(&self.boot_services);
//         if let Some(key) = key_input_protocol.read_key() {
//             key
//         } else {
//             // This should only happen if the key is not registered in the KeyboardKey enum
//             KeyboardKey::Space
//         }
//     }
// }

pub struct EfiTextInputHandler<'a> {
    pub key_input_protocol: &'a mut EfiSimpleTextInputProtocol,
    pub boot_services: &'a mut EfiBootServices,
}

impl<'a> TextInputHandler for EfiTextInputHandler<'a> {
    fn next_character(&mut self) -> Option<char> {
        self.key_input_protocol.read_efi_key()?.to_char()
    }

    fn wait_for_character(&mut self) -> char {
        loop {
            self.key_input_protocol
                .wait_for_key(&mut self.boot_services);
            if let Some(k) = self.key_input_protocol.read_efi_key() {
                // Should always return Some unless the wait_for_key event fails for some reason
                if let Some(c) = k.to_char() {
                    return c;
                }
            }
        }
    }
}

pub struct EfiConsoleOutputHandler<'a> {
    pub console_output_protocol: &'a mut EfiSimpleTextOutputProtocol,
}

impl<'a> ConsoleOutputHandler for EfiConsoleOutputHandler<'a> {
    fn write(&mut self, message: &str) {
        let console_output_protocol = &mut self.console_output_protocol;
        // HACK: Fails silently
        let _ = write!(console_output_protocol, "{}", message);
    }

    fn write_line(&mut self, message: &str) {
        let console_output_protocol = &mut self.console_output_protocol;
        // HACK: Fails silently
        let _ = writeln!(console_output_protocol, "{}", message);
    }

    fn show_cursor(&mut self) {
        self.console_output_protocol.enable_cursor();
    }

    fn hide_cursor(&mut self) {
        self.console_output_protocol.disable_cursor();
    }

    fn clear(&mut self) {
        self.console_output_protocol.clear_screen();
    }

    fn get_cursor_position(&mut self) -> (usize, usize) {
        match self.console_output_protocol.get_cursor_position() {
            (x, y) => (x as usize, y as usize),
        }
    }

    fn set_cursor_position(&mut self, x: usize, y: usize) {
        self.console_output_protocol.set_cursor_position(x, y);
    }

    fn move_cursor(&mut self, x: isize, y: isize) {
        self.console_output_protocol.move_cursor(x, y);
    }
}
