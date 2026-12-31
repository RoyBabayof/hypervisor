#![no_main] // No Rust main entery (Because we need to implement our own linking)
#![no_std] // No linking to std library (Because it depends on a non existing operating sytem)

mod panic;
use core::arch::asm;

use vga_driver::draw_pixel;
use vga_driver::types::{Color, Location};

/// main kernel function, returns never, kernel never stops running!
#[unsafe(link_section = ".start")]
#[unsafe(no_mangle)] // Don't mess with the signature of our function
extern "C" fn kernelmain(boot_info: *const efi::OsInfo) -> ! {
    // Init information from bootloader
    let raw_boot_info = unsafe { *boot_info };
    let uefi_memory_map = unsafe { &*raw_boot_info.map };
    let graphics_frame_buffer = raw_boot_info.graphics_frame_buffer;

    // Draw!
    for y in 100..300 {
        for x in 100..300 {
            draw_pixel(
                &graphics_frame_buffer,
                Color::White,
                Location::new(x, y, graphics_frame_buffer.stride),
            );
        }
    }
    unsafe { asm!("mov rdx,{address}",address = in(reg) graphics_frame_buffer.base as u64) }
    loop {}
}
fn for_debug(boot_info: *const efi::OsInfo) {
    unsafe { asm!("mov rbx, rax") }
    // Set as physical address to pass to register
    let info = boot_info as u64;
    unsafe { asm!("mov rdx,{info}",info = in(reg) info) };
}
