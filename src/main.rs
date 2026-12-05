#![no_std]
#![no_main]

use core::panic::PanicInfo;

mod uefi;

extern crate alloc;

use alloc::string::ToString as _;
use uefi::table::EfiSystemTable;

#[global_allocator]
static mut ALLOCATOR: uefi::alloc::EfiAllocator = uefi::alloc::EfiAllocator {
    boot_services: None,
};

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[unsafe(no_mangle)]
pub extern "efiapi" fn efi_main(
    _image_handle: usize, // TODO: Replace with actual image handle type
    system_table: *mut EfiSystemTable,
) -> ! {
    let system_table = unsafe { system_table.as_mut() }.expect("System table is null");

    // Initialize the global allocator with the boot services from the system table
    unsafe {
        ALLOCATOR.boot_services = Some(system_table.boot_services.as_mut().unwrap().clone());
    }

    let console_output_protocol = unsafe { system_table.console_out.as_mut().unwrap() };

    console_output_protocol.print("Welcome to TimeOS".to_string());
    loop {}
}
