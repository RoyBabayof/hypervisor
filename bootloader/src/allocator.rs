/// This allocator depends on resources given by the EFI main function efi_main()
/// Thus it cannot be its own library (it wraps the allocation methods given by the SystemTable)
use crate::SYSTEM_TABLE;
use crate::types::StatusS;
use core::{
    alloc::{self, Allocator, GlobalAlloc},
    ptr::{NonNull, null_mut},
};
use core::{mem, slice};
use uefi_raw::Status;
use uefi_raw::table::boot::PAGE_SIZE;

// system_table lifetime is enforced by 'a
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
        unsafe {
            SYSTEM_TABLE.get_unchecked().print("Starting allocation!!!");
            SYSTEM_TABLE.get_unchecked().stall(2);
        }
        // todo!() USE SOMETHING CHEAPER THEN DIVISION
        let mut page_amount: Option<usize> = self.get_page_amount(layout.size());
        if page_amount.is_none() {
            page_amount = Some(layout.size() / PAGE_SIZE)
        }
        // Giving null
        let memory: *mut u64 = null_mut();

        unsafe {
            SYSTEM_TABLE.get_unchecked().print("Starting allocation 2");
            SYSTEM_TABLE.get_unchecked().stall(2);
        }

        let result = resultify_status!(unsafe {
            ((*SYSTEM_TABLE.get_unchecked().boot_services).allocate_pages)(
                self.allocation_type,
                self.memory_type,
                page_amount.unwrap(),
                memory,
            )
        });

        unsafe {
            SYSTEM_TABLE.get_unchecked().print("Allocated memory");
            SYSTEM_TABLE.get_unchecked().stall(2);
        }

        memory.cast::<u8>()
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: alloc::Layout) {
        let memory: u64 = ptr.addr() as u64;
        // todo!() USE SOMETHING CHEAPER THEN DIVISION
        let mut page_amount: Option<usize> = self.get_page_amount(layout.size());
        if page_amount.is_none() {
            page_amount = Some(layout.size() / PAGE_SIZE)
        }
        unsafe {
            ((*SYSTEM_TABLE.get_unchecked().boot_services).free_pages)(memory, page_amount.unwrap())
        };
    }
}
