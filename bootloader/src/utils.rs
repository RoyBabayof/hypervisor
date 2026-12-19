// C definitons taken from https://uefi.org/sites/default/files/resources/UEFI_Spec_2_9_2021_03_18.pdf
// and from https://krinkinmu.github.io/2020/10/11/efi-getting-started.html

// All modules under uefi are layedout in memory by c ABI
#[macro_use]
pub mod uefi {
    use crate::SYSTEM_TABLE;
    use crate::allocator::ALLOCATOR;
    use crate::types::*;
    use crate::{println, resultify_status, sleep};

    use core::alloc::GlobalAlloc;
    use core::alloc::Layout;
    use core::ffi::c_void;

    use core::ptr::{NonNull, null, null_mut};

    use uefi_raw::table::boot::MemoryDescriptor;
    use uefi_raw::{Char16, Guid, guid};

    use uefi_raw::protocol::console::{SimpleTextInputProtocol, SimpleTextOutputProtocol};
    // Using uefi_raw to define boot and runtime tables (two extremly big structs representing services avialble);
    use uefi_raw::table::{boot, runtime};

    // call macro to constract guid struct in the way the create
    // wants; guid is 16 bytes, doesn't matter to the firmware how you
    // constructed them, unclear why guid struct is not a 16 byte
    // of 1 argument, but i'll go along.

    // we load the guid representing the LOADED_IMAGE function
    const LOADED_IMAGE_GUID: Guid = guid!("5b1b31a1-9562-11d2-8e3f-00a0c969723b");

    // Wrap is c_void in some safer rust
    pub type Handle = *mut Option<NonNull<c_void>>;

    // Following types definations were taken from the uefi spec, some of the fields
    // in those types have names and types i do not fully understand nor care about
    //
    #[repr(C)]
    pub struct EfiConfigurationTable {
        vendor_guid: Guid,
        vendor_table: Handle,
    }

    // Metadata about the systable, only the signature matter to us as it can help
    // identify the systable in the memory map
    #[repr(C)]
    pub struct EfiTableHeader {
        signature: u64,
        revision: u32,
        header_size: u32,
        crc32: u32,
        reserved: u32,
    }

    // This is the most importent argument a efi application recieves at efi_main
    // it allows the application to use services this program uses to boot
    #[repr(C)]
    pub struct SystemTable {
        header: EfiTableHeader,
        firmware_vendor: *const Char16,
        firmware_revision: u32,
        console_in_handle: Handle,
        con_in: *mut SimpleTextInputProtocol,
        console_out_handle: Handle,
        con_out: *mut SimpleTextOutputProtocol,
        standard_error_handle: Handle,
        std_err: *mut SimpleTextOutputProtocol,
        runtime_services: *mut runtime::RuntimeServices,
        pub boot_services: *mut boot::BootServices,
        table_entries_count: usize,
        configuration_table: *mut EfiConfigurationTable,
    }
    impl SystemTable {
        pub fn clear_screen(&self) -> Result<EfiSuccess, EfiErr> {
            unsafe { resultify_status(((*self.con_out).clear_screen)(self.con_out)) }
        }
        pub fn print(&self, text: &str) -> Result<EfiSuccess, EfiErr> {
            // Create a buffer for one hundred charcters (each char is 2 bytes in uefi instead of 1)
            let mut buffer = EfiStringBuffer::new();
            buffer.write(text);
            unsafe {
                resultify_status(((*self.con_out).output_string)(
                    self.con_out,
                    buffer.as_ptr(),
                ))
            }
        }
        pub fn stall(&self, seconds: usize) -> Result<EfiSuccess, EfiErr> {
            unsafe { resultify_status(((*self.boot_services).stall)(seconds * 1000000)) }
        }
        pub fn load_image(
            &self,
            path: &str,
            parent_handler: *mut c_void,
        ) -> Result<EfiSuccess, EfiErr> {
            unsafe {
                let boot_service = self.boot_services.as_ref().unwrap();
                let protocl_result = null_mut();

                let _status = resultify_status((boot_service.handle_protocol)(
                    parent_handler,
                    &LOADED_IMAGE_GUID,
                    protocl_result,
                ));

                self.print("hello world").unwrap();

                let kernel_image: *mut *mut c_void = null_mut(); // define c-like pointer
                let _status = resultify_status((boot_service.load_image)(
                    Into::into(false),
                    parent_handler,
                    protocl_result.cast(),
                    null(),
                    0,
                    kernel_image,
                ));
            }
            Ok(EfiSuccess::SUCCESS)
        }
        /// load kernel image into memroy, get memory map, exit boot services
        pub fn handoff_kernel(&self) -> Result<EfiSuccess, EfiErr> {
            let mut map = null_mut();
            let mut map_size: usize = 0;
            let mut key: usize = 0;
            let mut desc_size: usize = 0;
            let mut version: u32 = 0;

            // call once to initlize values
            let stat = unsafe {
                resultify_status(((*self.boot_services).get_memory_map)(
                    &mut map_size,
                    map,
                    &mut key,
                    &mut desc_size,
                    &mut version,
                ))
            };

            // allocate buffer with extra space to not recieve BUFFER_TOO_SMALL err
            map_size = map_size * 2;
            let layout = Layout::from_size_align(map_size, align_of::<MemoryDescriptor>())
                .expect("Invalid memory map layout");
            map = unsafe { ALLOCATOR.alloc(layout).cast::<MemoryDescriptor>() };
            if stat.is_err() {
                println!("1");
                println!("{:?}", stat.unwrap_err());
            }

            // call a second time now expecting to get the memory map
            let stat = unsafe {
                resultify_status(((*self.boot_services).get_memory_map)(
                    &mut map_size,
                    map,
                    &mut key,
                    &mut desc_size,
                    &mut version,
                ))
            };

            if stat.is_ok() {
                let m = MemoryMap::new(map, map_size, desc_size);
                for d in m {
                    println!("{:?}", d);
                }
                sleep!(2000);
            } else {
                return stat;
            }

            //6672 1492 48 1
            Ok(EfiSuccess::SUCCESS)
        }
    }
    // Tell the compiler SystemTable is thread safe (its not)
    unsafe impl Send for SystemTable {}
    unsafe impl Sync for SystemTable {}

    // Wrap print function into write trait to unlock format capabillties
    impl core::fmt::Write for &&SystemTable {
        fn write_str(&mut self, s: &str) -> core::fmt::Result {
            match self.print(s) {
                Ok(_) => Ok(()),
                Err(_) => Err(core::fmt::Error),
            }
        }
    }
}
