use crate::uefi::{text::EfiChar16, types::EfiStatus};

#[repr(C)]
pub struct EfiInputKey {
    scan_code: u16,
    unicode_char: EfiChar16,
}

impl EfiInputKey {
    pub fn to_char(&self) -> Option<char> {
        let char_num = self.unicode_char.0 as u32;
        if char_num >= 128 {
            // TODO: Handle non-ASCII characters properly (i.e., UTF-16 encoding)
            None
        } else {
            Some(char::from_u32(char_num).unwrap())
        }
    }
}

#[repr(C)]
pub struct EfiSimpleTextInputProtocol {
    reset: usize, // TODO: Add actual function pointer type
    read_key_stroke: unsafe extern "C" fn(*mut Self, *mut EfiInputKey) -> EfiStatus,
    wait_for_key: usize, // TODO: Add actual event type
}

impl EfiSimpleTextInputProtocol {
    pub fn read_key(&mut self) -> Option<char> {
        let buffer = &mut EfiInputKey {
            scan_code: 0,
            unicode_char: EfiChar16(0),
        };
        let status = unsafe { (self.read_key_stroke)(self, buffer) };
        if status == EfiStatus(0) {
            // EFI_SUCCESS
            buffer.to_char()
        } else {
            None
        }
    }
}
