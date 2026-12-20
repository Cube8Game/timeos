pub trait ConsoleOutputHandler {
    fn write(&mut self, message: &str);
    fn write_line(&mut self, message: &str) {
        self.write(message);
        self.write("\n\r");
    }
    fn show_cursor(&mut self);
    fn hide_cursor(&mut self);
    fn clear(&mut self);
    fn get_cursor_position(&mut self) -> (usize, usize);
    fn set_cursor_position(&mut self, x: usize, y: usize);
    fn move_cursor(&mut self, x: isize, y: isize);
}
