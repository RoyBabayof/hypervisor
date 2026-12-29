#![no_main] // No Rust main entery (Because we need to implement our own linking)
#![no_std] // No linking to std library (Because it depends on a non existing operating sytem)

mod panic;
use core::arch::asm;

use vgaDriver::print;
use vgaDriver::types::Color;

/// main kernel function, returns never, kernel never stops running!
#[unsafe(link_section = ".start")]
#[unsafe(no_mangle)] // Don't mess with the signature of our function
extern "C" fn kernelmain() -> ! {
    unsafe { asm!("mov rbx, rax") }
    print("hello world", Color::White);
    loop {}
}
// objdump -D -b binary -m i386:x86-64 -M intel --adjust-vma=0x06a42020 ../target/x86_64-unknown-none/debug/kernel | less
