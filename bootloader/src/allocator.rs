/// This allocator depends on resources given by the EFI main function efi_main()
/// Thus it cannot be its own library (it wraps the allocation methods given by the SystemTable)
use crate::SYSTEM_TABLE;
use crate::types::StatusS;
use core::{
    alloc::{self, GlobalAlloc},
    ptr::null_mut,
};
use uefi_raw::Status;
use uefi_raw::table::boot::PAGE_SIZE;

// system_table lifetime is enforced by 'a
#[repr(C, align(8))]
pub struct EfiAlloc {
    memory_type: uefi_raw::table::boot::MemoryType,
    allocation_type: uefi_raw::table::boot::AllocateType,
}
unsafe impl Sync for EfiAlloc {}

#[global_allocator]
pub static ALLOCATOR: EfiAlloc = EfiAlloc {
    memory_type: uefi_raw::table::boot::MemoryType::LOADER_DATA,
    allocation_type: uefi_raw::table::boot::AllocateType::ANY_PAGES,
};

impl EfiAlloc {
    pub fn get_page_amount(&self, size: usize) -> Option<usize> {
        if size < PAGE_SIZE {
            Some(1)
        } else if size < (PAGE_SIZE * 2) {
            Some(2)
        } else if size < PAGE_SIZE * 4 {
            Some(4)
        } else if size < PAGE_SIZE * 16 {
            Some(16)
        } else if size < PAGE_SIZE * 64 {
            Some(64)
        } else {
            None
        }
    }
}

/// Seems like implementing GlobalAlloc is problematic for a few reasons
/// I need to use the allocation choices given to me as a service by the
/// system table, but i can't do that because all of EfiAlloc needs to
/// initlize at compile time which isn't possible in the current layout

// Wrap allocator trait into global
unsafe impl GlobalAlloc for EfiAlloc {
    unsafe fn alloc(&self, layout: alloc::Layout) -> *mut u8 {
        // Giving null
        let mut memory: *mut u8 = null_mut();

        let result = resultify_status!(unsafe {
            ((*SYSTEM_TABLE.get_unchecked().boot_services).allocate_pool)(
                self.memory_type,
                layout.size(),
                &mut memory,
            )
        });
        if result.is_err() {
            unsafe {
                SYSTEM_TABLE
                    .get_unchecked()
                    .print("Error allocating memory");
                SYSTEM_TABLE.get_unchecked().stall(2);
            }
        }
        memory
    }
    unsafe fn dealloc(&self, ptr: *mut u8, _layout: alloc::Layout) {
        unsafe { ((*SYSTEM_TABLE.get_unchecked().boot_services).free_pool)(ptr) };
    }
}
