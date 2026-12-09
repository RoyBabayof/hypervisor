use crate::SYSTEM_TABLE;
use crate::types::StatusS;
use core::{
    alloc::{self, Allocator, GlobalAlloc},
    ptr::{NonNull, null_mut},
};
use core::{mem, ptr, slice};
use uefi_raw::Status;
use uefi_raw::table::boot::{MemoryType, PAGE_SIZE};

struct EfiAlloc {
    memory_type: uefi_raw::table::boot::MemoryType,
    allocation_type: uefi_raw::table::boot::AllocateType,
}

#[global_allocator]
static ALLOCATOR: EfiAlloc = EfiAlloc {
    memory_type: uefi_raw::table::boot::MemoryType::LOADER_CODE,
    allocation_type: uefi_raw::table::boot::AllocateType::ANY_PAGES,
};
/// Seems like implementing GlobalAlloc is problematic for a few reasons
/// I need to use the allocation choices given to me as a service by the
/// system table, but i can't do that because all of EfiAlloc needs to
/// initlize at compile time which isn't possible in the current layout
unsafe impl Allocator for EfiAlloc {
    fn allocate(
        &self,
        layout: core::alloc::Layout,
    ) -> Result<NonNull<[u8]>, core::alloc::AllocError> {
        if unsafe { SYSTEM_TABLE.is_none() } {
            return Err((core::alloc::AllocError));
        }
        // todo!() USE SOMETHING CHEAPER THEN DIVISION
        let page_amount: usize = layout.size() / PAGE_SIZE;
        let memory: *mut u64 = null_mut();
        let result = resultify_status!(unsafe {
            ((*SYSTEM_TABLE.unwrap().boot_services).allocate_pages)(
                self.allocation_type,
                self.memory_type,
                page_amount,
                memory,
            )
        });
        if result.is_ok() {
            Ok(unsafe {
                NonNull::new(slice::from_raw_parts_mut(
                    memory.cast(),
                    mem::size_of::<u8>(),
                ))
            }
            .unwrap())
        } else {
            Err(core::alloc::AllocError)
        }
    }
    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: core::alloc::Layout) {
        let memory: u64 = ptr.addr().get() as u64;
        // todo!() USE SOMETHING CHEAPER THEN DIVISION
        let page_amount: usize = layout.size() / PAGE_SIZE;
        unsafe { ((*SYSTEM_TABLE.unwrap().boot_services).free_pages)(memory, page_amount) };
    }
}

// Wrap allocator trait into global
unsafe impl GlobalAlloc for EfiAlloc {
    unsafe fn alloc(&self, layout: alloc::Layout) -> *mut u8 {
        match self.allocate(layout) {
            Ok(ptr) => ptr.as_ptr() as *mut u8,
            Err(_) => ptr::null_mut(),
        }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: alloc::Layout) {
        if let Some(non_null) = NonNull::new(ptr) {
            unsafe { self.deallocate(non_null, layout) };
        }
    }
}
