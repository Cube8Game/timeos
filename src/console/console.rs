use alloc::boxed::Box;

use crate::{input::handler::KeyboardInputHandler, output::handler::ConsoleOutputHandler};

pub struct Console {
    pub input_handler: Box<dyn KeyboardInputHandler>,
    pub output_handler: Box<dyn ConsoleOutputHandler>,
}

impl Console {
    pub fn show_cursor(&mut self) {
        self.output_handler.show_cursor();
    }
    pub fn hide_cursor(&mut self) {
        self.output_handler.hide_cursor();
    }
    pub fn clear(&mut self) {
        self.output_handler.clear();
    }
}
