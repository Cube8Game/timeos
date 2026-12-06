use crate::{
    input::{handler::KeyboardInputHandler, keyboard::KeyboardKey},
    output::handler::ConsoleOutputHandler,
    uefi::text::input::EfiSimpleTextInputProtocol,
};

use core::fmt::Write as _;

pub struct EfiKeyInputHandler {
    pub key_input_protocol: EfiSimpleTextInputProtocol,
    pub boot_services: crate::uefi::boot_services::EfiBootServices,
}

impl KeyboardInputHandler for EfiKeyInputHandler {
    fn next_key(&mut self) -> Option<KeyboardKey> {
        let key_input_protocol = &mut self.key_input_protocol;
        if let Some(key) = key_input_protocol.read_key() {
            Some(key)
        } else {
            None
        }
    }

    fn wait_for_key(&mut self) -> KeyboardKey {
        let key_input_protocol = &mut self.key_input_protocol;
        key_input_protocol.wait_for_key(&self.boot_services);
        if let Some(key) = key_input_protocol.read_key() {
            key
        } else {
            // This should never happen, as wait_for_key should block until a key is available.
            panic!("wait_for_key returned but no key was available");
        }
    }
}

pub struct EfiConsoleOutputHandler {
    pub console_output_protocol: crate::uefi::text::output::EfiSimpleTextOutputProtocol,
}

impl ConsoleOutputHandler for EfiConsoleOutputHandler {
    fn write(&mut self, message: &str) {
        let console_output_protocol = &mut self.console_output_protocol;
        write!(console_output_protocol, "{}", message).unwrap();
    }

    fn write_line(&mut self, message: &str) {
        let console_output_protocol = &mut self.console_output_protocol;
        writeln!(console_output_protocol, "{}", message).unwrap();
    }
}
