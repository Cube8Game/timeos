extern crate alloc;

use core::fmt::self;

use alloc::{string::{String, ToString as _}, vec::Vec};

use super::types::EfiStatus;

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
                result.push(efi_char);
            } else {
                return None;
            }
        }
        result.push(Self(0)); // Null-terminate the string
        Some(result)
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct EfiSimpleTextOutputProtocol {
    pub efi_text_reset:
        unsafe extern "efiapi" fn(this: *mut Self, extended_verification: bool) -> EfiStatus,
    pub efi_text_string:
        unsafe extern "efiapi" fn(this: *mut Self, string: *mut EfiChar16) -> EfiStatus,
    efi_text_test_string: usize,
    efi_text_query_mode: usize,
    efi_text_set_mode: usize,
    efi_text_set_attribute: usize,
    efi_text_clear_screen: usize,
    efi_text_set_cursor_position: usize,
    efi_text_enable_cursor: usize,
    simple_text_output_mode: usize,
}

impl fmt::Write for EfiSimpleTextOutputProtocol {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let mut efi_string =
            EfiChar16::from_string(s.to_string()).ok_or(fmt::Error)?; // Convert the Rust string to a null-terminated EfiChar16 vector
        // SAFETY: EfiChar16::from_string(s) will always return a null-terminated string, and the pointer is valid for the duration of this function call.
        let status = unsafe { (self.efi_text_string)(self, efi_string.as_mut_ptr()) };
        if status.0 == 0 {
            Ok(())
        } else {
            Err(fmt::Error)
        }
    }
}
