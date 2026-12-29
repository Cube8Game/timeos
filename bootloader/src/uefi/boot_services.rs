use core::ffi::c_void;

use alloc::{string::String, vec::Vec};

use crate::uefi::{
    devices::{EfiDevicePathProtocol, EfiDevicePathToTextProtocol},
    guids::EFI_DEVICE_PATH_TO_TEXT_PROTOCOL_GUID,
    text::EfiChar16,
    types::{EfiEvent, EfiGuid, EfiHandle, EfiStatus},
};

use super::{table::EfiTableHeader, types::EfiMemoryType};

#[repr(u32)]
#[derive(Debug, Clone, Copy)]
pub enum EfiLocateSearchType {
    AllHandles = 0,
    ByRegister = 1,
    ByProtocol = 2,
}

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
    locate_handle: unsafe extern "efiapi" fn(
        search_type: EfiLocateSearchType,
        protocol: *const EfiGuid,
        search_key: *mut c_void,
        buffer_size: *mut usize,
        buffer: *mut EfiHandle,
    ) -> EfiStatus,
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

    pub unsafe fn locate_all_handles(&self) -> Result<Vec<EfiHandle>, EfiStatus> {
        let mut buffer_size: usize = 0;
        let status = unsafe {
            (self.locate_handle)(
                EfiLocateSearchType::AllHandles,
                core::ptr::null(),
                core::ptr::null_mut(),
                &mut buffer_size,
                core::ptr::null_mut(),
            )
        };
        if status != EfiStatus::BUFFER_TOO_SMALL {
            if status.is_success() && buffer_size == 0 {
                return Ok(Vec::new());
            }
            return Err(status);
        }

        let mut handles: Vec<EfiHandle> =
            Vec::with_capacity(buffer_size / core::mem::size_of::<EfiHandle>());
        let status = unsafe {
            (self.locate_handle)(
                EfiLocateSearchType::AllHandles,
                core::ptr::null(),
                core::ptr::null_mut(),
                &mut buffer_size,
                handles.as_mut_ptr(),
            )
        };
        if !status.is_success() {
            return Err(status);
        }

        unsafe { handles.set_len(buffer_size / core::mem::size_of::<EfiHandle>()) };
        Ok(handles)
    }

    pub unsafe fn locate_all_bootable_devices(
        &self,
    ) -> Result<Vec<(EfiHandle, *const EfiDevicePathProtocol, String)>, EfiStatus> {
        let handles = unsafe { self.locate_all_handles()? };
        let mut bootable_handles = Vec::new();
        let path_to_text_protocol =
            unsafe { self.get_device_path_to_text_protocol()?.as_ref() }.unwrap();

        for handle in handles {
            let mut device_path: *mut EfiDevicePathProtocol = core::ptr::null_mut();
            let status = unsafe {
                (self.handle_protocol)(
                    handle,
                    &crate::uefi::guids::EFI_DEVICE_PATH_PROTOCOL_GUID,
                    &mut device_path as *mut _ as *mut *mut c_void,
                )
            };
            if !status.is_success() || device_path.is_null() {
                continue;
            }

            bootable_handles.push((handle, device_path.cast_const(), unsafe {
                path_to_text_protocol
                    .device_path_to_display_text(device_path.as_ref().unwrap())
                    .unwrap()
            }));
        }

        Ok(bootable_handles)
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
