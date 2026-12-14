use crate::shutdown::ShutdownManager;
use crate::uefi::table::EfiTableHeader;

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
    get_variable: usize,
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
