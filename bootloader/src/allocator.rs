use crate::uefi_standard::uefi;
use core::{alloc::GlobalAlloc, ffi::c_void, ptr::NonNull};
use uefi_raw::table::boot::MemoryType;
use core::cell::UnsafeCell;
struct EfiAlloc {
    system_table: uefi::SystemTable,
    memory_type: uefi_raw::table::boot::MemoryType::LOADER_CODE,
}

#[global_allocator]
static efi_allocator: EfiAlloc = EfiAlloc{
    system_table: 
}
/// Seems like implementing GlobalAlloc is problematic for a few reasons
/// I need to use the allocation choices given to me as a service by the
/// system table, but i can't do that because all of EfiAlloc needs to
/// initlize at compile time which isn't possible in the current layout
unsafe impl GlobalAlloc for EfiAlloc {
    unsafe fn alloc(&self, layout: core::alloc::Layout) -> *mut u8 {
        let buffer: *mut *mut u8;
        unsafe { ((*self.system_table.boot_services).allocate_pool)() }
    }
}
