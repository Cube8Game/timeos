use core::fmt;

use alloc::string::ToString as _;

use crate::uefi::{text::EfiString, types::EfiStatus};

use super::EfiChar16;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct EfiSimpleTextOutputMode {
    pub max_mode: i32,
    pub mode: i32,
    pub attribute: i32,
    pub cursor_column: i32,
    pub cursor_row: i32,
    pub cursor_visible: bool,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct EfiSimpleTextOutputProtocol {
    pub efi_text_reset:
        unsafe extern "efiapi" fn(this: *mut Self, extended_verification: bool) -> EfiStatus,
    pub efi_text_string:
        unsafe extern "efiapi" fn(this: *mut Self, string: *mut EfiChar16) -> EfiStatus,
    efi_text_test_string: usize,
    efi_text_query_mode: unsafe extern "efiapi" fn(
        this: *mut Self,
        mode_number: usize,
        columns: *mut usize,
        rows: *mut usize,
    ) -> EfiStatus,
    efi_text_set_mode: usize,
    efi_text_set_attribute: usize,
    efi_text_clear_screen: unsafe extern "efiapi" fn(this: *mut Self) -> EfiStatus,
    efi_text_set_cursor_position:
        unsafe extern "efiapi" fn(this: *mut Self, column: usize, row: usize) -> EfiStatus,
    efi_text_enable_cursor: unsafe extern "efiapi" fn(this: *mut Self, visible: bool) -> EfiStatus,
    simple_text_output_mode: *mut EfiSimpleTextOutputMode,
}

impl EfiSimpleTextOutputProtocol {
    pub fn enable_cursor(&mut self) -> EfiStatus {
        // SAFETY: The pointer is valid for the duration of this function call.
        unsafe { (self.efi_text_enable_cursor)(self, true) }
    }

    pub fn disable_cursor(&mut self) -> EfiStatus {
        // SAFETY: The pointer is valid for the duration of this function call.
        unsafe { (self.efi_text_enable_cursor)(self, false) }
    }

    pub fn set_cursor_position(&mut self, x: usize, y: usize) -> EfiStatus {
        // SAFETY: The pointer is valid for the duration of this function call.
        unsafe { (self.efi_text_set_cursor_position)(self, x, y) }
    }

    pub fn get_cursor_position(&self) -> (i32, i32) {
        let mode = unsafe { &*self.simple_text_output_mode };
        (mode.cursor_column, mode.cursor_row)
    }

    pub fn move_cursor(&mut self, dx: isize, dy: isize) -> EfiStatus {
        let (x, y) = self.get_cursor_position();
        let new_x = (x as isize + dx).max(0) as usize;
        let new_y = (y as isize + dy).max(0) as usize;
        self.set_cursor_position(new_x, new_y)
    }

    pub fn clear_screen(&mut self) -> EfiStatus {
        unsafe { (self.efi_text_clear_screen)(self) }
    }
}

impl fmt::Write for EfiSimpleTextOutputProtocol {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let mut efi_string = EfiString::from_string(s.to_string()); // Convert the Rust string to a null-terminated EfiChar16 vector
        // SAFETY: EfiChar16::from_string(s) will always return a null-terminated string, and the pointer is valid for the duration of this function call.
        let status = unsafe { (self.efi_text_string)(self, efi_string.as_mut_ptr()) };
        if status.is_success() {
            Ok(())
        } else {
            Err(fmt::Error)
        }
    }
}
