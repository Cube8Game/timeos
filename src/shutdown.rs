pub trait ShutdownManager {
    fn shutdown(&mut self) -> !;
    fn reboot(&mut self, warm: bool) -> !;
}
