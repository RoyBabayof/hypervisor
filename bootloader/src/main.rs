// ![] attributes for the whole file, no_main is needed because a UEFI application entery point is different then rust a normall binary
#![no_main]
#![no_std]
#![feature(format_args_nl)]
#[macro_use]

mod utils;
mod allocator;
mod macros;
mod types;

use core::panic::PanicInfo;
use macros::*;
use uefi_raw::Status;
use utils::uefi::*;

extern crate alloc;
use spin::Once;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    sleep!(10);

    loop {}
}

// Create a static refrence, We can't initlize until main so wrap in Once
static SYSTEM_TABLE: Once<&SystemTable> = Once::new();

#[unsafe(no_mangle)]
// use extern efiapi to use the standard UEFI ABI
// image_handler is a pointer to the application itself
unsafe extern "efiapi" fn efi_main(
    image_handle: Handle,
    system_table: *const SystemTable,
) -> Status {
    // Init static refrence to SystemTable, from now the static variable is imutable
    SYSTEM_TABLE.call_once(|| unsafe { &*system_table });

    clear_screen!();
    println!("Initlizing system");

    let status = SYSTEM_TABLE
        .get()
        .unwrap()
        .handoff_kernel(image_handle, r"\EFI\BOOT\test");
    if status.is_ok() {
        println!("Bootloader finished successfuly");
    } else {
        println!("Bootloader had a problem: {:?}", status)
    }

    sleep!(10);

    Status::SUCCESS
}
