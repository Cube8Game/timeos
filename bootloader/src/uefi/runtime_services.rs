use core::ffi::c_void;
use core::fmt::Display;

use alloc::collections::BTreeMap;
use alloc::rc::Rc;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use alloc::{format, vec};

use crate::shutdown::ShutdownManager;
use crate::uefi::guids::EFI_GLOBAL_VARIABLE;
use crate::uefi::table::EfiTableHeader;
use crate::uefi::text::{EfiChar16, efi_char16_buffer_to_string};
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
    set_variable: unsafe extern "efiapi" fn(
        variable_name: *mut EfiChar16,
        vendor_guid: *mut EfiGuid,
        attributes: u32,
        data_size: usize,
        data: *mut c_void,
    ) -> EfiStatus,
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

    pub unsafe fn set_variable(
        &self,
        variable_name: *mut EfiChar16,
        vendor_guid: *mut EfiGuid,
        mut attributes: u32,
        new_value: &mut [u8],
    ) -> EfiStatus {
        unsafe {
            let mut data_size = new_value.len();
            (self.set_variable)(
                variable_name,
                vendor_guid,
                attributes,
                data_size,
                new_value.as_mut_ptr() as *mut c_void,
            )
        }
    }

    pub fn get_boot_order(&self) -> Result<BTreeMap<u16, EfiLoadOption>, EfiStatus> {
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
                        let load_option: EfiLoadOption = EfiLoadOption::from_buffer_unchecked(
                            self.get_variable_buffer(
                                variable_name.as_mut_ptr(),
                                &mut efi_global_variable,
                            )
                            .unwrap()
                            .into(),
                        );
                        (boot_index, load_option)
                    })
                    .collect()
            })
        }
    }

    pub unsafe fn set_next_boot(&self, n: u16) -> EfiStatus {
        let mut efi_global_variable = EFI_GLOBAL_VARIABLE;
        unsafe {
            self.set_variable(
                EfiChar16::from_string("BootNext".to_string())
                    .unwrap()
                    .as_mut_ptr(),
                &mut efi_global_variable,
                7,
                &mut n.to_le_bytes(),
            )
        }
    }
}

// TODO: Find some way to make this struct actually binary compatible with its UEFI counterpart
/// This struct in an abstraction around the EFI boot option struct, but it is NOT binary compatible with UEFI's EFI_LOAD_OPTION
#[derive(Debug, Clone)]
pub struct EfiLoadOption(Rc<[u8]>);

impl EfiLoadOption {
    pub unsafe fn from_buffer_unchecked(buffer: Rc<[u8]>) -> Self {
        Self(buffer)
    }
    pub fn from_buffer(buffer: Rc<[u8]>) -> Option<Self> {
        if let (Some(file_path_list_length_0), Some(file_path_list_length_1)) =
            (buffer.get(4), buffer.get(5))
        {
            let file_path_list_length =
                u16::from_le_bytes([*file_path_list_length_0, *file_path_list_length_1]);
            if buffer.len() >= 6 + file_path_list_length as usize {
                return Some(unsafe { Self::from_buffer_unchecked(buffer) });
            }
        }
        None
    }
    pub fn get_attributes(&self) -> u32 {
        u32::from_le_bytes([self.0[0], self.0[1], self.0[2], self.0[3]])
    }
    pub fn get_file_path_list_length(&self) -> u16 {
        u16::from_le_bytes([self.0[4], self.0[5]])
    }
    pub fn get_description(&self) -> String {
        efi_char16_buffer_to_string(&self.0[6..])
    }
}

impl Display for EfiLoadOption {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.get_description())
    }
}
