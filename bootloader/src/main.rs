#![no_main]
// ![] attributes for the whole file, no_main is needed because a UEFI application entery point is different then rust a normall binary
#![no_std]
// no_std is needed because the standard library is used via a dynamic linker, that is not yet accessible
#![feature(negative_impls)]
#[macro_use]

mod uefi_standard;
mod allocator;
mod types;

use core::alloc::{Allocator, Layout};
use core::{panic::PanicInfo, ptr::NonNull};
use uefi_raw::Status;
use uefi_standard::uefi::*;

extern crate alloc;
use crate::allocator::ALLOCATOR;
use crate::types::EfiStringBuffer;
use alloc::vec::Vec;
use alloc::{fmt, format, vec};
use core::fmt::Arguments;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    let sys = unsafe { SYSTEM_TABLE };
    if sys.is_some() {
        sys.unwrap().clear_screen();
        sys.unwrap().print("PANICKED!");
    }
    loop {
        core::hint::spin_loop(); // busy waiting
    }
}
// Create a static refrence
static mut SYSTEM_TABLE: Option<&SystemTable> = Option::None;

#[unsafe(no_mangle)]
// use extern efiapi to use the standard UEFI ABI
unsafe extern "efiapi" fn efi_main(
    _image_handle: Handle,
    system_table: *const SystemTable,
) -> Status {
    // Initlize allocation api for global allocator
    let deref_system_table = unsafe { &*system_table };
    unsafe { SYSTEM_TABLE = Some(deref_system_table) };

    if deref_system_table.clear_screen().is_err() {
        deref_system_table.print("Unable to clear screen").unwrap();
    }
    if deref_system_table.print("Initlizing system!\n").is_ok() {
        deref_system_table.stall(2).unwrap();
        let layout = Layout::new::<u16>();
        ALLOCATOR.allocate(layout);
        deref_system_table.print("allocated space").unwrap();
        deref_system_table.stall(2).unwrap();
    } else {
        return Status::ABORTED;
    }

    Status::SUCCESS
}
