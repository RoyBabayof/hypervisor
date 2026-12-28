/// This allocator depends on resources given by the EFI main function efi_main()
/// Thus it cannot be its own library (it wraps the allocation methods given by the SystemTable)
use crate::SYSTEM_TABLE;
use crate::types::resultify_status;
use core::{
    alloc::{self, GlobalAlloc},
    ptr::null_mut,
};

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

// Make sure kernel doesn't get overriden by setting it to read only memory for uefi (fixing bug)
pub static KERNEL_SPACE_ALLOCATOR: EfiAlloc = EfiAlloc {
    memory_type: uefi_raw::table::boot::MemoryType::LOADER_CODE,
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
