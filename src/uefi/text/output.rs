use core::fmt;

use alloc::string::ToString as _;

use crate::uefi::types::EfiStatus;

use super::EfiChar16;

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
        let mut efi_string = EfiChar16::from_string(s.to_string()).ok_or(fmt::Error)?; // Convert the Rust string to a null-terminated EfiChar16 vector
        // SAFETY: EfiChar16::from_string(s) will always return a null-terminated string, and the pointer is valid for the duration of this function call.
        let status = unsafe { (self.efi_text_string)(self, efi_string.as_mut_ptr()) };
        if status.0 == 0 {
            Ok(())
        } else {
            Err(fmt::Error)
        }
    }
}
