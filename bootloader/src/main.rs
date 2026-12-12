#![no_main]
// ![] attributes for the whole file, no_main is needed because a UEFI application entery point is different then rust a normall binary
#![no_std]
// no_std is needed because the standard library is used via a dynamic linker, that is not yet accessible
#![feature(negative_impls)]
#[macro_use]

mod uefi_standard;
mod allocator;
mod types;

use core::{
    alloc::{GlobalAlloc, Layout},
    fmt::Write,
    panic::PanicInfo,
};
use uefi_raw::Status;
use uefi_standard::uefi::*;

extern crate alloc;
use crate::allocator::ALLOCATOR;
use alloc::{fmt, format, string::String, vec};
use spin::Once;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let sys = SYSTEM_TABLE.get();
    if sys.is_some() {
        sys.unwrap().clear_screen();
        sys.unwrap().print("PANICKED!");
        sys.unwrap().print(format!("{}", info).as_str());
    }
    loop {
        core::hint::spin_loop(); // busy waiting
    }
}

// Create a static refrence, We can't initlize until main so wrap in Once
static SYSTEM_TABLE: Once<&SystemTable> = Once::new();

#[unsafe(no_mangle)]
// use extern efiapi to use the standard UEFI ABI
unsafe extern "efiapi" fn efi_main(
    _image_handle: Handle,
    system_table: *const SystemTable,
) -> Status {
    // Initlize allocation api for global allocator
    let deref_system_table = unsafe { &*system_table };

    // Init static refrence to SystemTable, from now the static variable is imutable
    SYSTEM_TABLE.call_once(|| deref_system_table);

    if deref_system_table.clear_screen().is_err() {
        deref_system_table.print("Unable to clear screen").unwrap();
    }
    if deref_system_table.print("Initlizing system!\n\r").is_ok() {
        deref_system_table.stall(2).unwrap();

        let mut s = String::new();
        s.write_str("hello world");

        deref_system_table
            .print("How did we get here???\n\r")
            .unwrap();
        deref_system_table.stall(2).unwrap();
    } else {
        return Status::ABORTED;
    }

    Status::SUCCESS
}
