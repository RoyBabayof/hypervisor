use crate::uefi_standard::uefi;
use core::{alloc::GlobalAlloc, ffi::c_void, ptr::NonNull};
use uefi_raw::table::boot::MemoryType;
struct EfiAlloc {
    system_table: uefi::SystemTable,
    memory_type: uefi_raw::table::boot::MemoryType::LOADER_CODE,
}

unsafe impl GlobalAlloc for EfiAlloc {
    unsafe fn alloc(&self, layout: core::alloc::Layout) -> *mut u8 {
        let buffer: *mut *mut u8;
        unsafe { ((*self.system_table.boot_services).allocate_pool)() }
    }
}
