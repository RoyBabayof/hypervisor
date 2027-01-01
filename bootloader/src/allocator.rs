use uefi_raw::table::boot::{AllocateType, MemoryType, PAGE_SIZE};

use crate::types::{EfiErr, resultify_status};
/// This allocator depends on resources given by the EFI main function efi_main()
/// Thus it cannot be its own library (it wraps the allocation methods given by the SystemTable)
use crate::{SYSTEM_TABLE, SystemTable};
use core::alloc::Layout;
use core::{
    alloc::{self, GlobalAlloc},
    ptr::null_mut,
};

const KERNEL_ADDR: u64 = 0x100000; // kernel load address

/// Allocate pages at the fixed address KERNEL_ADDR
/// as the name suggests this function will be used only for allocation to the kernel
pub fn allocate_kernel(systable: &SystemTable, layout: Layout) -> Result<*mut u8, EfiErr> {
    let mut addr = KERNEL_ADDR;
    unsafe {
        let result = resultify_status(((*systable.boot_services).allocate_pages)(
            AllocateType::ADDRESS,
            MemoryType::LOADER_CODE,
            layout.size().div_ceil(PAGE_SIZE), // round up devision
            &mut addr,
        ));
        if result.is_err() {
            return Err(result.unwrap_err());
        }
        Ok(addr as *mut u8)
    }
}

// Define efi allocation wrapper
#[repr(C, align(8))]
pub struct EfiAlloc {
    memory_type: uefi_raw::table::boot::MemoryType,
    allocation_type: uefi_raw::table::boot::AllocateType,
}
unsafe impl Sync for EfiAlloc {}

#[global_allocator]
pub static ALLOCATOR: EfiAlloc = EfiAlloc {
    // Symbol heap data as boot service so it gets dumped after exit
    memory_type: uefi_raw::table::boot::MemoryType::BOOT_SERVICES_DATA,
    allocation_type: uefi_raw::table::boot::AllocateType::ANY_PAGES,
};

// Used for special information that the bootloader wants to pass down to the os
// like the systable
pub static KERNEL_INFORMATION_ALLOCATOR: EfiAlloc = EfiAlloc {
    memory_type: uefi_raw::table::boot::MemoryType::LOADER_DATA,
    allocation_type: uefi_raw::table::boot::AllocateType::ANY_PAGES,
};

/// Seems like implementing GlobalAlloc is problematic for a few reasons
/// I need to use the allocation choices given to me as a service by the
/// system table, but i can't do that because all of EfiAlloc needs to
/// initlize at compile time which isn't possible in the current layout

/// Fixed :) , we wrap our static type in a Once type

// Implement our global allocator
unsafe impl GlobalAlloc for EfiAlloc {
    unsafe fn alloc(&self, layout: alloc::Layout) -> *mut u8 {
        // Giving null
        let mut memory: *mut u8 = null_mut();

        // Use uefi allocator and wrap it nicely into global
        let result = resultify_status(unsafe {
            ((*SYSTEM_TABLE.get_unchecked().boot_services).allocate_pool)(
                self.memory_type,
                layout.size(),
                &mut memory,
            )
        });
        if result.is_err() {
            unsafe {
                let _ = SYSTEM_TABLE
                    .get_unchecked()
                    .print("Error allocating memory");
                let _ = SYSTEM_TABLE.get_unchecked().stall(2);
            }
        }
        memory
    }
    unsafe fn dealloc(&self, ptr: *mut u8, _layout: alloc::Layout) {
        unsafe {
            let _ = ((*SYSTEM_TABLE.get_unchecked().boot_services).free_pool)(ptr);
        };
    }
}
