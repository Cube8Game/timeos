extern crate alloc;

pub mod input;
pub mod output;

use alloc::{string::String, vec::Vec};

#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default)]
pub struct EfiChar16(pub u16);

impl EfiChar16 {
    /// Converts a Rust `char` to an `EfiChar16`. Returns `None` if the character cannot be represented in ASCII (i.e., if it is greater than 127).
    pub fn from_char(c: char) -> Option<Self> {
        let char_num = c as u32;
        if char_num >= 128 {
            // TODO: Handle non-ASCII characters properly (i.e., UTF-16 encoding)
            return None;
        }
        Some(Self(c as u16))
    }

    /// Converts a Rust `String` to a null-terminated vector of `EfiChar16`. Returns `None` if any character cannot be converted into an `EfiChar16`.
    pub fn from_string(s: String) -> Option<Vec<Self>> {
        let mut result = Vec::new();
        for c in s.chars() {
            if let Some(efi_char) = Self::from_char(c) {
                match c {
                    '\n' => {
                        result.push(Self::from_char('\n').unwrap());
                        result.push(Self::from_char('\r').unwrap());
                    }
                    _ => result.push(efi_char),
                }
            } else {
                return None;
            }
        }
        result.push(Self(0)); // Null-terminate the string
        Some(result)
    }
}
