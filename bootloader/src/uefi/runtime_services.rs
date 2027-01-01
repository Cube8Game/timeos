use core::ffi::c_void;

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use alloc::{format, vec};

use crate::shutdown::ShutdownManager;
use crate::uefi::guids::EFI_GLOBAL_VARIABLE;
use crate::uefi::table::EfiTableHeader;
use crate::uefi::text::{EfiChar16, efi_char16_to_string};
use crate::uefi::types::{EfiGuid, EfiStatus};

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub enum EfiResetType {
    Cold = 0,
    Warm = 1,
    Shutdown = 2,
    // PlatformSpecific = 3,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct EfiRuntimeServices {
    header: EfiTableHeader,
    get_time: usize,
    set_time: usize,
    get_wakeup_time: usize,
    set_wakeup_time: usize,
    set_virtual_address_map: usize,
    convert_pointer: usize,
    get_variable: unsafe extern "efiapi" fn(
        variable_name: *mut EfiChar16,
        vendor_guid: *mut EfiGuid,
        attributes: *mut u32,
        data_size: *mut usize,
        data: *mut c_void,
    ) -> EfiStatus,
    get_next_variable_name: usize,
    set_variable: usize,
    get_next_high_monotonic_count: usize,
    reset_system: unsafe extern "efiapi" fn(
        reset_type: EfiResetType,
        reset_status: u32,
        data_size: usize,
        reset_data: *const u16,
    ),
}

impl ShutdownManager for EfiRuntimeServices {
    fn reboot(&mut self, warm: bool) -> ! {
        let reset_type = if warm {
            EfiResetType::Warm
        } else {
            EfiResetType::Cold
        };
        unsafe { (self.reset_system)(reset_type, 0, 0, core::ptr::null()) };
        loop {}
    }

    fn shutdown(&mut self) -> ! {
        unsafe { (self.reset_system)(EfiResetType::Shutdown, 0, 0, core::ptr::null()) };
        loop {}
    }
}

impl EfiRuntimeServices {
    // TODO: Verify if this function is actually unsafe; tentatively marking as unsafe
    unsafe fn get_variable_buffer(
        &self,
        variable_name: *mut EfiChar16,
        vendor_guid: *mut EfiGuid,
    ) -> Result<Vec<u8>, EfiStatus> {
        let mut data_size: usize = 0;
        let status = unsafe {
            (self.get_variable)(
                variable_name,
                vendor_guid,
                core::ptr::null_mut(),
                &mut data_size,
                core::ptr::null_mut(),
            )
        };
        if status != EfiStatus::BUFFER_TOO_SMALL {
            return if status.is_success() {
                Ok(Vec::new())
            } else {
                Err(status)
            };
        }
        let mut data: Vec<u8> = vec![0; data_size];
        let status = unsafe {
            (self.get_variable)(
                variable_name,
                vendor_guid,
                core::ptr::null_mut(),
                &mut data_size,
                data.as_mut_ptr() as *mut c_void,
            )
        };
        return if status.is_success() {
            Ok(data)
        } else {
            Err(status)
        };
    }
    pub fn get_boot_order(&self) -> Result<Vec<String>, EfiStatus> {
        // TODO: Don't unwrap; change EfiChar16 to return a Result instead of an Option and propagate the error here.
        let mut efi_global_variable = EFI_GLOBAL_VARIABLE;
        unsafe {
            self.get_variable_buffer(
                EfiChar16::from_string("BootOrder".to_string())
                    .unwrap()
                    .as_mut_ptr(),
                &mut efi_global_variable,
            )
            .map(|bytes| {
                bytes
                    .chunks_exact(2)
                    .map(|chunk| {
                        let boot_index = u16::from_le_bytes([chunk[0], chunk[1]]);
                        let mut variable_name =
                            EfiChar16::from_string(format!("Boot{:04x}", boot_index)).unwrap();
                        // TODO: Remove unwrap
                        let load_option_vec = self
                            .get_variable_buffer(
                                variable_name.as_mut_ptr(),
                                &mut efi_global_variable,
                            )
                            .unwrap();
                        // let attributes = u32::from_le_bytes([
                        //     load_option_vec[0],
                        //     load_option_vec[1],
                        //     load_option_vec[2],
                        //     load_option_vec[3],
                        // ]);
                        // let file_path_list_length =
                        //     u16::from_le_bytes([load_option_vec[4], load_option_vec[5]]);
                        let description =
                            efi_char16_to_string(load_option_vec.as_ptr().add(6) as *mut EfiChar16)
                                .unwrap();
                        // TODO: Add FilePathList and OptionalData
                        description
                    })
                    .collect()
            })
        }
    }
}
