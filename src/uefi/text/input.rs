use core::num::NonZeroU16;

use crate::{
    input::keyboard::KeyboardKey,
    uefi::{
        boot_services::EfiBootServices,
        text::EfiChar16,
        types::{EfiEvent, EfiStatus},
    },
};

#[repr(C)]
pub struct EfiInputKey {
    scan_code: u16,
    unicode_char: EfiChar16,
}

impl EfiInputKey {
    pub fn to_char(&self) -> Option<char> {
        let char_num = self.unicode_char.0 as u32;
        // Don't accept the null character, as it means that either a scan code was used instead, or reading failed.
        if char_num >= 128 || char_num == 0 {
            // TODO: Handle non-ASCII characters properly (i.e., UTF-16 encoding)
            None
        } else {
            Some(char::from_u32(char_num).unwrap())
        }
    }

    pub fn get_scan_code(&self) -> Option<NonZeroU16> {
        NonZeroU16::new(self.scan_code)
    }

    pub fn to_input_key(&self) -> Option<KeyboardKey> {
        if let Some(c) = self.to_char() {
            KeyboardKey::from_char(c)
        } else if let Some(scan_code) = self.get_scan_code() {
            KeyboardKey::from_uefi_scan_code(scan_code.get())
        } else {
            None
        }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct EfiSimpleTextInputProtocol {
    reset: usize, // TODO: Add actual function pointer type
    read_key_stroke: unsafe extern "C" fn(*mut Self, *mut EfiInputKey) -> EfiStatus,
    wait_for_key: *mut EfiEvent,
}

impl EfiSimpleTextInputProtocol {
    pub fn read_efi_key(&mut self) -> Option<EfiInputKey> {
        let mut buffer = EfiInputKey {
            scan_code: 0,
            unicode_char: EfiChar16(0),
        };
        let status = unsafe { (self.read_key_stroke)(self, &mut buffer) };
        if status == EfiStatus(0) {
            // EFI_SUCCESS
            Some(buffer)
        } else {
            None
        }
    }

    pub fn read_key(&mut self) -> Option<KeyboardKey> {
        if let Some(efi_key) = self.read_efi_key() {
            efi_key.to_input_key()
        } else {
            None
        }
    }

    pub fn wait_for_key(&mut self, boot_services: &EfiBootServices) -> EfiStatus {
        unsafe { (boot_services.wait_for_event)(1, &mut self.wait_for_key, core::ptr::null_mut()) }
    }
}
