use super::{
    boot_services::EfiBootServices,
    runtime_services::EfiRuntimeServices,
    text::{EfiChar16, input::EfiSimpleTextInputProtocol, output::EfiSimpleTextOutputProtocol},
    types::EfiHandle,
};

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct EfiTableHeader {
    signature: u64,
    revision: u32,
    header_size: u32,
    crc32: u32,
    reserved: u32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct EfiSystemTable {
    header: EfiTableHeader,
    firmware_vendor: *const EfiChar16,
    firmware_revision: u32,
    console_in_handle: EfiHandle,
    pub console_in: *mut EfiSimpleTextInputProtocol,
    console_out_handle: EfiHandle,
    pub console_out: *mut EfiSimpleTextOutputProtocol,
    standard_error_handle: EfiHandle,
    pub standard_error: *mut EfiSimpleTextOutputProtocol,
    pub runtime_services: *mut EfiRuntimeServices,
    pub boot_services: *mut EfiBootServices,
    number_of_table_entries: usize,
    configuration_table: usize, // TODO: Add actual EfiConfigurationTable struct
}
