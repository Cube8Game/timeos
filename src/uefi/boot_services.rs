use core::ffi::c_void;

use crate::uefi::types::{EfiEvent, EfiStatus};

use super::{table::EfiTableHeader, types::EfiMemoryType};

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct EfiBootServices {
    header: EfiTableHeader,
    raise_tpl: usize,
    restore_tpl: usize,
    allocate_pages: usize,
    free_pages: usize,
    get_memory_map: usize,
    pub allocate_pool: unsafe extern "efiapi" fn(
        pool_type: EfiMemoryType,
        size: usize,
        buffer: *mut *mut c_void,
    ) -> EfiStatus,
    pub free_pool: unsafe extern "efiapi" fn(buffer: *mut c_void) -> EfiStatus,
    create_event: usize,
    set_timer: usize,
    pub(crate) wait_for_event: unsafe extern "efiapi" fn(
        number_of_events: usize,
        event: *mut *mut EfiEvent,
        index: *mut usize,
    ) -> EfiStatus,
    signal_event: usize,
    close_event: usize,
    check_event: usize,
    install_protocol_interface: usize,
    reinstall_protocol_interface: usize,
    uninstall_protocol_interface: usize,
    calculate_crc32: usize,
    copy_mem: usize,
    set_mem: usize,
    create_event_ex: usize,
}
