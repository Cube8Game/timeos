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
        // TODO: Handle non-ASCII characters properly (i.e., UTF-16 encoding)
        if char_num >= 128 {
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
                        result.push(Self::from_char('\n')?);
                        result.push(Self::from_char('\r')?);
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

pub unsafe fn efi_char16_to_string(efi_string: *const EfiChar16) -> Option<String> {
    if efi_string.is_null() {
        return None;
    }

    let mut result = String::new();
    let mut current = efi_string;

    while (unsafe { *current }).0 != 0 {
        let c = (unsafe { *current }).0 as u32;
        if let Some(ch) = core::char::from_u32(c) {
            result.push(ch);
        } else {
            return None;
        }
        current = unsafe { current.add(1) };
    }
    Some(result)
}
