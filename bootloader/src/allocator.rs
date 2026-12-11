/// This allocator depends on resources given by the EFI main function efi_main()
/// Thus it cannot be its own library (it wraps the allocation methods given by the SystemTable)
use crate::SYSTEM_TABLE;
use crate::types::StatusS;
use crate::uefi_standard::uefi::SystemTable;
use core::{
    alloc::{self, Allocator, GlobalAlloc},
    ptr::{NonNull, null_mut},
};
use core::{mem, ptr, slice};
use uefi_raw::Status;
use uefi_raw::table::boot::{MemoryType, PAGE_SIZE};

// system_table lifetime is enforced by 'a
pub struct EfiAlloc<'a> {
    memory_type: uefi_raw::table::boot::MemoryType,
    allocation_type: uefi_raw::table::boot::AllocateType,
    system_table: Option<&'a SystemTable>,
}
unsafe impl<'a> Sync for EfiAlloc<'a> {}

#[global_allocator]
pub static ALLOCATOR: EfiAlloc = EfiAlloc {
    memory_type: uefi_raw::table::boot::MemoryType::LOADER_CODE,
    allocation_type: uefi_raw::table::boot::AllocateType::ANY_PAGES,
    system_table: unsafe { (SYSTEM_TABLE) },
};

/// Seems like implementing GlobalAlloc is problematic for a few reasons
/// I need to use the allocation choices given to me as a service by the
/// system table, but i can't do that because all of EfiAlloc needs to
/// initlize at compile time which isn't possible in the current layout
unsafe impl<'a> Allocator for EfiAlloc<'a> {
    fn allocate(
        &self,
        layout: core::alloc::Layout,
    ) -> Result<NonNull<[u8]>, core::alloc::AllocError> {
        // todo!() REMOVE ALL PRINTS
        self.system_table.unwrap().print("Starting allocation!!!");
        self.system_table.unwrap().stall(2);
        if self.system_table.is_none() {
            // todo!() remove debug print
            self.system_table.unwrap().print("unable to allocate");
            return Err(core::alloc::AllocError);
        }
        // todo!() USE SOMETHING CHEAPER THEN DIVISION
        let page_amount: usize = layout.size() / PAGE_SIZE;
        let memory: Option<*mut u64> = Option::None;

        let result = resultify_status!(unsafe {
            ((*self.system_table.unwrap().boot_services).allocate_pages)(
                self.allocation_type,
                self.memory_type,
                page_amount,
                memory.unwrap(),
            )
        });
        if result.is_ok() {
            // todo!() remove debug print
            self.system_table.unwrap().print("ALLOCATED!!!!!");
            Ok(unsafe {
                NonNull::new(slice::from_raw_parts_mut(
                    memory.unwrap().cast::<u8>(),
                    mem::size_of::<u8>(),
                ))
            }
            .unwrap())
        } else {
            // todo!() remove debug print
            self.system_table.unwrap().print("unable to allocate");
            Err(core::alloc::AllocError)
        }
    }
    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: core::alloc::Layout) {
        let memory: u64 = ptr.addr().get() as u64;
        // todo!() USE SOMETHING CHEAPER THEN DIVISION
        let page_amount: usize = layout.size() / PAGE_SIZE;
        unsafe { ((*self.system_table.unwrap().boot_services).free_pages)(memory, page_amount) };
    }
}

// Wrap allocator trait into global
unsafe impl<'a> GlobalAlloc for EfiAlloc<'a> {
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
