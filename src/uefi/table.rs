use super::{text::EfiChar16, types::{EfiHandle, EfiStatus}};

#[repr(C)]
pub struct EfiTableHeader {
    signature: u64,
    revision: u32,
    header_size: u32,
    crc32: u32,
    reserved: u32,
}

#[repr(C)]
pub struct EfiSystemTable {
    header: EfiTableHeader,
    firmware_vendor: *const EfiChar16,
    firmware_revision: u32,
    console_in_handle: EfiHandle,
    console_in: usize, // TODO: Add actual EfiSimpleTextInputProtocol struct
    console_out_handle: EfiHandle,
    pub console_out: *mut EfiSimpleTextOutputProtocol, // TODO: Add actual EfiSimpleTextOutputProtocol struct
    standard_error_handle: EfiHandle,
    standard_error: usize, // TODO: Add actual EfiSimpleTextOutputProtocol struct
    runtime_services: usize, // TODO: Add actual EfiRuntimeServices struct
    boot_services: usize, // TODO: Add actual EfiBootServices struct
    number_of_table_entries: usize,
    configuration_table: usize, // TODO: Add actual EfiConfigurationTable struct
}


#[repr(C)]
pub struct EfiSimpleTextOutputProtocol {
    pub efi_text_reset: unsafe extern "efiapi" fn(
        this: *mut Self,
        extended_verification: bool
    ) -> EfiStatus,
    pub efi_text_string: unsafe extern "efiapi" fn(
        this: *mut Self,
        string: *mut EfiChar16
    ) -> EfiStatus,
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
        unsafe {
            (self.efi_text_string)(self, s.as_mut_ptr())
        }
    }
}