extern crate alloc;

pub mod input;
pub mod output;

use alloc::{string::String, vec::Vec};

#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default)]
pub struct EfiChar16(pub u16);

impl EfiChar16 {
    /// Converts a Rust `char` to an `EfiChar16`. Returns `None` if the character cannot be represented as a single 16 bit UTF-16 character.
    pub fn from_char(c: char) -> Option<Self> {
        let mut buffer = [0; 2];
        let char_slice = c.encode_utf16(&mut buffer);
        if let Some(char_u16) = char_slice.get(0) {
            if char_slice.len() == 1 {
                return Some(Self(*char_u16));
            }
        }
        None
    }

    /// Converts a Rust `String` to a null-terminated vector of `EfiChar16`. Returns `None` if any character cannot be converted into an `EfiChar16`.
    pub fn from_string(s: String) -> Vec<Self> {
        let utf16_encoded = s.encode_utf16();
        let mut result: Vec<EfiChar16> = utf16_encoded.map(|c| Self(c)).collect();
        result.push(Self(0)); // Null-terminate the string
        result
    }

    pub fn to_char(&self) -> Option<char> {
        if self.0 == 0 {
            return None;
        }
        char::from_u32(self.0 as u32)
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

pub fn efi_char16_buffer_to_string(buffer: &[u8]) -> String {
    // TODO: Initialize result with capacity to reduce unnecessary allocations
    let mut result = String::new();
    for c in buffer.chunks_exact(2) {
        if let Some(c) = EfiChar16(u16::from_le_bytes([c[0], c[1]])).to_char() {
            result.push(c);
        } else {
            break;
        }
    }
    result
}
