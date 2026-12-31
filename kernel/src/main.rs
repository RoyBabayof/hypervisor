#![no_main] // No Rust main entery (Because we need to implement our own linking)
#![no_std] // No linking to std library (Because it depends on a non existing operating sytem)

mod panic;
use core::arch::asm;

use vga_driver::types::Color;
use vga_driver::{draw_pixel, print};

/// main kernel function, returns never, kernel never stops running!
#[unsafe(link_section = ".start")]
#[unsafe(no_mangle)] // Don't mess with the signature of our function
extern "C" fn kernelmain(boot_info: *const efi::OsInfo) -> ! {
    assert_eq!(1, 2);

    // Init information from bootloader
    let raw_boot_info = unsafe { *boot_info };
    let uefi_memory_map = unsafe { &*raw_boot_info.map };
    let graphics_frame_buffer = unsafe { &*raw_boot_info.graphics_frame_buffer };

    // Draw!
    draw_pixel(graphics_frame_buffer, Color::Brown);
    loop {}
}
fn for_debug(boot_info: *const efi::OsInfo) {
    unsafe { asm!("mov rbx, rax") }
    // Set as physical address to pass to register
    let info = boot_info as u64;
    unsafe { asm!("mov rdx,{info}",info = in(reg) info) };
}
// objdump -D -b binary -m i386:x86-64 -M intel --adjust-vma=0x06a42020 ../target/x86_64-unknown-none/debug/kernel | less
