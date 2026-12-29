use alloc::string::String;

use crate::uefi::text::{EfiChar16, efi_char16_to_string};

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct EfiDevicePathProtocol {
    type_: u8,
    sub_type: u8,
    length: [u8; 2],
}

impl EfiDevicePathProtocol {
    pub fn new(type_: u8, sub_type: u8, length: u16) -> Self {
        Self {
            type_: type_,
            sub_type: sub_type,
            length: length.to_le_bytes(),
        }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct EfiDevicePathToTextProtocol {
    convert_device_node_to_text: unsafe extern "efiapi" fn(
        device_node: *const EfiDevicePathProtocol,
        display_only: bool,
        allow_shortcuts: bool,
    ) -> *const EfiChar16,
    convert_device_path_to_text: unsafe extern "efiapi" fn(
        device_path: *const EfiDevicePathProtocol,
        display_only: bool,
        allow_shortcuts: bool,
    ) -> *const EfiChar16,
}

impl EfiDevicePathToTextProtocol {
    pub unsafe fn device_path_to_display_text(
        &self,
        path: &EfiDevicePathProtocol,
    ) -> Option<String> {
        unsafe { efi_char16_to_string((self.convert_device_path_to_text)(path, true, true)) }
    }
}
