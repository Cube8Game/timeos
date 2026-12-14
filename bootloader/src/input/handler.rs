// use crate::input::keyboard::KeyboardKey;

// pub trait KeyboardInputHandler {
//     fn next_key(&mut self) -> Option<KeyboardKey>;
//     fn wait_for_key(&mut self) -> KeyboardKey {
//         loop {
//             if let Some(key) = self.next_key() {
//                 return key;
//             }
//         }
//     }
// }

pub trait TextInputHandler {
    fn next_character(&mut self) -> Option<char>;
    fn wait_for_character(&mut self) -> char {
        loop {
            if let Some(c) = self.next_character() {
                return c;
            }
        }
    }
}

// impl<T: KeyboardInputHandler> TextInputHandler for T {
//     fn next_character(&mut self) -> Option<char> {
//         self.next_key().map(|k| match k {
//             KeyboardKey::Enter => Some('\n'),
//             _ => k.to_alphanumeric_char(),
//         })?
//     }
// }
