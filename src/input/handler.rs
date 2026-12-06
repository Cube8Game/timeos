use crate::input::keyboard::KeyboardKey;

pub trait KeyboardInputHandler {
    fn next_key(&mut self) -> Option<KeyboardKey>;
    fn wait_for_key(&mut self) -> KeyboardKey {
        loop {
            if let Some(key) = self.next_key() {
                return key;
            }
        }
    }
}
