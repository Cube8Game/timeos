#![no_std]
#![no_main]

use core::panic::PanicInfo;

mod input;
mod uefi;

extern crate alloc;

use core::fmt::Write as _;
use uefi::table::EfiSystemTable;

use crate::input::keyboard::KeyboardKey;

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

    write!(console_output_protocol, "Welcome to TimeOS").unwrap();
    write!(console_output_protocol, "\n\r").unwrap();

    console_output_protocol.enable_cursor();

    loop {
        let key = if let Some(k) = console_input_protocol.read_key() {
            k
        } else {
            continue;
        };

        if let Some(c) = key.to_alphanumeric_char() {
            match c {
                _ => {
                    write!(console_output_protocol, "{}", c).unwrap();
                }
            }
        } else {
            match key {
                KeyboardKey::Up => {
                    console_output_protocol.move_cursor(0, -1);
                }
                KeyboardKey::Down => {
                    console_output_protocol.move_cursor(0, 1);
                }
                KeyboardKey::Left => {
                    console_output_protocol.move_cursor(-1, 0);
                }
                KeyboardKey::Right => {
                    console_output_protocol.move_cursor(1, 0);
                }
                KeyboardKey::Enter => {
                    write!(console_output_protocol, "\n\r").unwrap();
                }
                KeyboardKey::Space => {
                    write!(console_output_protocol, " ").unwrap();
                }
                KeyboardKey::Tab => {
                    write!(console_output_protocol, "    ").unwrap(); // Write four spaces for a tab
                }
                KeyboardKey::Backspace => {
                    let (x, _y) = console_output_protocol.get_cursor_position();
                    if x > 0 {
                        console_output_protocol.move_cursor(-1, 0);
                        write!(console_output_protocol, " ").unwrap(); // Overwrite the character with a space
                        console_output_protocol.move_cursor(-1, 0); // Move back again
                    }
                }
                _ => {}
            }
        }
    }
}
