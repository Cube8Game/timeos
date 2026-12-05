use core::ffi::c_void;

use crate::uefi::types::EfiStatus;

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
    pub allocate_pool:
        fn(pool_type: EfiMemoryType, size: usize, buffer: *mut *mut c_void) -> EfiStatus,
    pub free_pool: fn(buffer: *mut c_void) -> EfiStatus,
    create_event: usize,
    set_timer: usize,
    wait_for_event: usize,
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
