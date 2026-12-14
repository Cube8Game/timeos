pub trait ConsoleOutputHandler {
    fn write(&mut self, message: &str);
    fn write_line(&mut self, message: &str) {
        self.write(message);
        self.write("\n\r");
    }
    fn show_cursor(&mut self);
    fn hide_cursor(&mut self);
    fn clear(&mut self);
}
