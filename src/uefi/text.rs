use super::types::EfiStatus;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default)]
pub struct EfiChar16(pub u16);

impl EfiChar16 {
    pub fn from_char(c: char) -> Option<Self> {
        let char_num = c as u32;
        if char_num >= 128 {
            return None;
        }
        Some(Self(c as u16))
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

impl EfiSimpleTextOutputProtocol {
    pub unsafe fn print(&mut self, s: &mut [EfiChar16]) -> EfiStatus {
        unsafe { (self.efi_text_string)(self, s.as_mut_ptr()) }
    }
}
