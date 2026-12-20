#![no_std]
#![no_main]

use core::panic::PanicInfo;

mod console;
mod input;
mod output;
mod shutdown;

mod uefi;

extern crate alloc;

use alloc::boxed::Box;
use uefi::table::EfiSystemTable;

use crate::{
    console::cli::{Cli, SimpleCli},
    shutdown::ShutdownManager,
};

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
    let console_input_protocol = unsafe { system_table.console_in.as_mut().unwrap() };

    let input_handler = uefi::abstractions::EfiKeyInputHandler {
        key_input_protocol: console_input_protocol,
        boot_services: unsafe { system_table.boot_services.as_mut().unwrap() },
    };
    let output_handler = uefi::abstractions::EfiConsoleOutputHandler {
        console_output_protocol: console_output_protocol,
    };
    let console = console::Console {
        input_handler: Box::new(input_handler),
        output_handler: Box::new(output_handler),
    };

    let shutdown_manager =
        unsafe { system_table.runtime_services.as_mut().unwrap() } as &mut dyn ShutdownManager;
    let mut cli = Box::new(SimpleCli::new(console, shutdown_manager));

    let startup_ascii = "
###### ###### ### ### ######
###### ###### ####### ######
  ##     ##   ## # ## ####
  ##     ##   ##   ## ##
  ##   ###### ##   ## ######
  ##   ###### ##   ## ######

        #####   #####
       ####### ######
       ##   ## ##
       ##   ## #####
       ##   ##  #####
       ##   ##     ##
       ####### ######
        #####  #####
"
    .trim();

    cli.print_line(startup_ascii);

    cli.show_cursor();

    cli.start();
}
