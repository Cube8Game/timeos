use core::ffi::c_void;

use crate::uefi::{
    devices::{EfiDevicePathProtocol, EfiDevicePathToTextProtocol},
    guids::EFI_DEVICE_PATH_TO_TEXT_PROTOCOL_GUID,
    text::EfiChar16,
    types::{EfiEvent, EfiGuid, EfiHandle, EfiStatus},
};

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
    handle_protocol: unsafe extern "efiapi" fn(
        handle: EfiHandle,
        protocol: *const EfiGuid,
        interface: *mut *mut c_void,
    ) -> EfiStatus,
    _reserved: usize,
    register_protocol_notify: usize,
    locate_handle: usize,
    locate_device_path: usize,
    install_configuration_table: usize,
    load_image: unsafe extern "efiapi" fn(
        boot_policy: bool,
        parent_image_handle: EfiHandle,
        device_path: *const EfiDevicePathProtocol,
        source_buffer: *mut c_void,
        source_size: usize,
        image_handle: *mut EfiHandle,
    ) -> EfiStatus,
    start_image: unsafe extern "efiapi" fn(
        image_handle: EfiHandle,
        exit_data_size: *mut usize,
        exit_data: *mut *mut EfiChar16,
    ) -> EfiStatus,
    exit: usize,
    unload_image: usize,
    exit_boot_services: usize,
    get_next_monotonic_count: usize,
    stall: usize,
    set_watchdog_timer: usize,
    connect_controller: usize,
    disconnect_controller: usize,
    open_protocol: usize,
    close_protocol: usize,
    open_protocol_information: usize,
    protocols_per_handle: usize,
    locate_handle_buffer: usize,
    locate_protocol: unsafe extern "efiapi" fn(
        protocol: *mut EfiGuid,
        registration: *mut c_void,
        interface: *mut *mut c_void,
    ) -> EfiStatus,
    install_multiple_protocol_interfaces: usize,
    uninstall_multiple_protocol_interfaces: usize,
    calculate_crc32: usize,
    copy_mem: usize,
    set_mem: usize,
    create_event_ex: usize,
}

impl EfiBootServices {
    pub unsafe fn load_image(
        &self,
        parent_image_handle: EfiHandle,
        device_path: *const EfiDevicePathProtocol,
    ) -> Result<EfiHandle, EfiStatus> {
        let mut new_image_handle: EfiHandle = core::ptr::null_mut();
        let status = unsafe {
            (self.load_image)(
                false,
                parent_image_handle,
                device_path,
                core::ptr::null_mut(),
                0,
                &mut new_image_handle,
            )
        };
        if status.is_success() {
            Ok(new_image_handle)
        } else {
            Err(status)
        }
    }

    pub unsafe fn chainload_image(
        &self,
        parent_image_handle: EfiHandle,
        device_path: *const EfiDevicePathProtocol,
    ) -> Result<EfiHandle, EfiStatus> {
        let new_image_handle = unsafe { self.load_image(parent_image_handle, device_path) }?;

        let status = unsafe {
            (self.start_image)(
                new_image_handle,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            )
        };
        if !status.is_success() {
            return Err(status);
        }

        Ok(new_image_handle)
    }

    pub unsafe fn get_device_path_to_text_protocol(
        &self,
    ) -> Result<*mut EfiDevicePathToTextProtocol, EfiStatus> {
        let mut protocol: *mut c_void = core::ptr::null_mut();
        let mut guid = EFI_DEVICE_PATH_TO_TEXT_PROTOCOL_GUID;
        let status =
            unsafe { (self.locate_protocol)(&mut guid, core::ptr::null_mut(), &mut protocol) };
        if !status.is_success() {
            return Err(status);
        }
        Ok(protocol as *mut EfiDevicePathToTextProtocol)
    }
}
