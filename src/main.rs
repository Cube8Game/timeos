#![no_std]
#![no_main]

use core::panic::PanicInfo;

mod uefi;

use uefi::{table::EfiSystemTable, text::EfiChar16};

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[unsafe(no_mangle)]
pub extern "efiapi" fn efi_main(
    _image_handle: usize, // TODO: Replace with actual image handle type
    system_table: *mut EfiSystemTable,
) -> ! {
    let console_output_protocol = unsafe {
        system_table.as_mut().unwrap().console_out.as_mut().unwrap()
    };

    let mut output = [EfiChar16(0); 14];

    for (i, c) in "Hello, world!".chars().enumerate() {
        output[i] = EfiChar16::from_char(c).unwrap();
    }

    unsafe {
        console_output_protocol.print(&mut output);
    }
    loop {}
}