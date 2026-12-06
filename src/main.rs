#![no_std]
#![no_main]

use core::panic::PanicInfo;

mod input;
mod output;
mod uefi;

extern crate alloc;

use alloc::format;
use uefi::table::EfiSystemTable;

use input::keyboard::KeyboardKey;

use crate::input::handler::KeyboardInputHandler as _;
use crate::output::handler::ConsoleOutputHandler as _;

#[global_allocator]
static mut ALLOCATOR: uefi::alloc::EfiAllocator = uefi::alloc::EfiAllocator {
    boot_services: None,
};

static mut INPUT_HANDLER: Option<uefi::abstractions::EfiKeyInputHandler> = None;
static mut OUTPUT_HANDLER: Option<uefi::abstractions::EfiConsoleOutputHandler> = None;

fn read_key() -> KeyboardKey {
    unsafe {
        if let Some(ref mut input_handler) = INPUT_HANDLER {
            input_handler.wait_for_key()
        } else {
            panic!("Input handler is not initialized");
        }
    }
}

fn print(message: &str) {
    unsafe {
        if let Some(ref mut output_handler) = OUTPUT_HANDLER {
            output_handler.write(message);
        }
    }
}

fn println(message: &str) {
    unsafe {
        if let Some(ref mut output_handler) = OUTPUT_HANDLER {
            output_handler.write_line(message);
        }
    }
}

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

    unsafe {
        INPUT_HANDLER = Some(uefi::abstractions::EfiKeyInputHandler {
            key_input_protocol: console_input_protocol.clone(),
            boot_services: system_table.boot_services.as_mut().unwrap().clone(),
        });
        OUTPUT_HANDLER = Some(uefi::abstractions::EfiConsoleOutputHandler {
            console_output_protocol: console_output_protocol.clone(),
        });
    }

    println("Welcome to TimeOS");

    console_output_protocol.enable_cursor();

    loop {
        let key = read_key();

        if let Some(c) = key.to_alphanumeric_char() {
            match c {
                _ => {
                    print(&format!("{}", c));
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
                    println("");
                }
                KeyboardKey::Space => {
                    print(" ");
                }
                KeyboardKey::Tab => {
                    println("    "); // Print four spaces for a tab
                }
                KeyboardKey::Backspace => {
                    let (x, _y) = console_output_protocol.get_cursor_position();
                    if x > 0 {
                        console_output_protocol.move_cursor(-1, 0);
                        print(" "); // Overwrite the character with a space
                        console_output_protocol.move_cursor(-1, 0); // Move back again
                    }
                }
                _ => {}
            }
        }
    }
}
