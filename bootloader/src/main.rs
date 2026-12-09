#![no_main]
// ![] attributes for the whole file, no_main is needed because a UEFI application entery point is different then rust a normall binary
#![no_std] // no_std is needed because the standard library is used via a dynamic linker, that is not yet accessible
#[macro_use]
mod uefi_standard;
mod allocator;
mod types;

use core::cell::UnsafeCell;
use uefi_raw::Status;
use uefi_standard::uefi::*;

use core::{panic::PanicInfo, ptr::NonNull};

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        core::hint::spin_loop(); // halt cpu usage
    }
}

// Create a static refrence
static mut SYSTEM_TABLE: Option<&SystemTable> = Option::None;

#[unsafe(no_mangle)]
// use extern efiapi to use the standard UEFI ABI
unsafe extern "efiapi" fn efi_main(
    image_handle: Handle,
    system_table: *const SystemTable,
) -> Status {
    let deref_system_table = unsafe { &*system_table };
    unsafe { SYSTEM_TABLE = Some(deref_system_table) };

    if deref_system_table.clear_screen().is_err() {
        deref_system_table.print("Unable to clear screen").unwrap();
    }
    if deref_system_table.print("Initlizing system...").is_ok() {
        deref_system_table.stall(20).unwrap();
    } else {
        return Status::ABORTED;
    }

    Status::SUCCESS
}
