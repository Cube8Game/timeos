use alloc::boxed::Box;

use crate::{input::handler::TextInputHandlerFallbackKey, output::handler::ConsoleOutputHandler};

pub struct Console {
    pub input_handler: Box<dyn TextInputHandlerFallbackKey>,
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
    pub fn get_cursor_position(&mut self) -> (usize, usize) {
        self.output_handler.get_cursor_position()
    }
    pub fn set_cursor_position(&mut self, x: usize, y: usize) {
        self.output_handler.set_cursor_position(x, y);
    }
    pub fn move_cursor(&mut self, x: isize, y: isize) {
        self.output_handler.move_cursor(x, y);
    }
}
