use crate::{
    input::{
        handler::{
            CharOrKey,
            // KeyboardInputHandler,
            // TextInputHandler,
            TextInputHandlerFallbackKey,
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

pub struct EfiKeyInputHandler<'a> {
    pub key_input_protocol: &'a mut EfiSimpleTextInputProtocol,
    pub boot_services: &'a mut EfiBootServices,
}

// impl<'a> KeyboardInputHandler for EfiKeyInputHandler<'a> {
//     fn next_key(&mut self) -> Option<KeyboardKey> {
//         let key_input_protocol = &mut self.key_input_protocol;
//         if let Some(key) = key_input_protocol.read_key() {
//             Some(key)
//         } else {
//             None
//         }
//     }

//     fn wait_for_key_no_consume(&mut self) {
//         self.key_input_protocol
//             .wait_for_key(&mut self.boot_services);
//     }
// }

// impl<'a> TextInputHandler for EfiKeyInputHandler<'a> {
//     fn next_character(&mut self) -> Option<char> {
//         self.key_input_protocol.read_efi_key()?.to_char()
//     }

//     fn wait_for_character_no_consume(&mut self) {
//         self.key_input_protocol
//             .wait_for_key(&mut self.boot_services);
//     }
// }

impl<'a> TextInputHandlerFallbackKey for EfiKeyInputHandler<'a> {
    fn next_character_or_key(&mut self) -> Option<CharOrKey> {
        let efi_key = self.key_input_protocol.read_efi_key()?;
        if let Some(c) = efi_key.to_char() {
            Some(CharOrKey::Char(c))
        } else if let Some(k) = efi_key.to_input_key() {
            Some(CharOrKey::Key(k))
        } else {
            None
        }
    }

    fn wait_for_character_or_key_no_consume(&mut self) {
        self.key_input_protocol
            .wait_for_key(&mut self.boot_services);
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
}
