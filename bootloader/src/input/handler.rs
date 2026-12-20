use crate::input::keyboard::KeyboardKey;

// pub trait KeyboardInputHandler {
//     fn next_key(&mut self) -> Option<KeyboardKey>;
//     // Waits for a key to be pressed, but that key may or may not be able to be parsed. This means that you cannot assume next_key() will return Some after calling this function. Use wait_for_key() if you want to ensure that next_key() will return Some.
//     fn wait_for_key_no_consume(&mut self);
//     fn wait_for_key(&mut self) -> KeyboardKey {
//         loop {
//             self.wait_for_key_no_consume();
//             if let Some(key) = self.next_key() {
//                 return key;
//             }
//         }
//     }
// }

// pub trait TextInputHandler {
//     fn next_character(&mut self) -> Option<char>;
//     // Waits for a character to be pressed, but that character may or may not be able to be parsed. This means that you cannot assume next_character() will return Some after calling this function. Use wait_for_character() if you want to ensure that next_character() will return Some.
//     fn wait_for_character_no_consume(&mut self);
//     fn wait_for_character(&mut self) -> char {
//         loop {
//             self.wait_for_character_no_consume();
//             if let Some(c) = self.next_character() {
//                 return c;
//             }
//         }
//     }
// }

pub enum CharOrKey {
    Char(char),
    Key(KeyboardKey),
}

pub trait TextInputHandlerFallbackKey {
    fn next_character_or_key(&mut self) -> Option<CharOrKey>;
    fn wait_for_character_or_key_no_consume(&mut self);
    fn wait_for_character_or_key(&mut self) -> CharOrKey {
        loop {
            self.wait_for_character_or_key_no_consume();
            if let Some(c_or_k) = self.next_character_or_key() {
                return c_or_k;
            }
        }
    }
}
