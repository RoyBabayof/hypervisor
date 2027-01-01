// C definitons taken from https://uefi.org/sites/default/files/resources/UEFI_Spec_2_9_2021_03_18.pdf
// and from https://krinkinmu.github.io/2020/10/11/efi-getting-started.html

// All modules under uefi are layedout in memory by c ABI
pub mod uefi {
    use crate::SYSTEM_TABLE;
    use crate::allocator::{KERNEL_INFORMATION_ALLOCATOR, allocate_kernel};
    use crate::println;
    use crate::types::*;

    use core::alloc::GlobalAlloc;
    use core::alloc::Layout;
    use core::ffi::c_void;
    use efi::*;

    use core::ptr::null_mut;

    use uefi_raw::protocol::console::GraphicsOutputProtocol;
    use uefi_raw::protocol::file_system::{
        FileAttribute, FileInfo, FileMode, SimpleFileSystemProtocol,
    };
    use uefi_raw::protocol::loaded_image::LoadedImageProtocol;
    use uefi_raw::table::boot::MemoryDescriptor;
    use uefi_raw::{Char16, Guid};

    use uefi_raw::protocol::console::{SimpleTextInputProtocol, SimpleTextOutputProtocol};
    // Using uefi_raw to define boot and runtime tables (two extremly big structs representing services avialble);
    use uefi_raw::table::{boot, runtime};

    // call macro to constract guid struct in the way the create
    // wants; guid is 16 bytes, doesn't matter to the firmware how you
    // constructed them, unclear why guid struct is not a 16 byte
    // of 1 argument, but i'll go along.
    // Wrap is c_void in some safer rust

    pub type Handle = *mut Option<c_void>;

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
    // this table will be passed from bootloader to -> os as it has some importent capabilties we will need
    // in later stage of setup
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
    fn jmp_kernel(ptr_to_jmp: *mut u8, boot_info: *const OsInfo) -> ! {
        unsafe {
            // Set rdi register (kmain argument first register) to boot info
            let info = boot_info as u64;
            core::arch::asm!("mov rdi, {info}",info = in(reg) info);
            // Make pointer a full physical address
            let ptr = ptr_to_jmp as u64;
            // Put pointer into a general purpose register for later usage
            core::arch::asm!("mov rax,{ptr}",ptr = in(reg) ptr);
            // Jmp to pointer to start executing kernel code
            core::arch::asm!("jmp rax", options(noreturn));
        }
    }
    impl SystemTable {
        pub fn clear_screen(&self) -> Result<EfiSuccess, EfiErr> {
            unsafe { resultify_status(((*self.con_out).clear_screen)(self.con_out)) }
        }
        pub fn print(&self, text: &str) -> Result<EfiSuccess, EfiErr> {
            // Create a buffer for a fixed size of chars then write it out to screen using efi service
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
            // stall recieves usize of mili seconds
            unsafe { resultify_status(((*self.boot_services).stall)(seconds * 1000000)) }
        }
        pub fn alloc_cache_space<'b>(&self) -> *mut OsInfo<'b> {
            let l: Layout = Layout::new::<OsInfo>();
            unsafe {
                let raw = KERNEL_INFORMATION_ALLOCATOR.alloc(l).cast::<OsInfo>();
                raw
            }
        }

        pub fn handoff_kernel(&self, parent_handler: Handle, path: &str) -> ! {
            let file_memory = self.load_kernel_image(parent_handler, &path);
            println!("{:?}", file_memory);
            println!("exiting boot!");
            let os_info = self.exit(parent_handler).unwrap();
            jmp_kernel(file_memory.unwrap(), os_info)
        }
        pub fn get_vga_info(&self) -> Result<FrameBuffer, EfiErr> {
            // Get grapics protocol
            let mut ptr = null_mut();
            let status = unsafe {
                resultify_status(((*self.boot_services).locate_protocol)(
                    &GraphicsOutputProtocol::GUID,
                    null_mut(),
                    &mut ptr,
                ))
            };
            if status.is_err() {
                return Err(status.unwrap_err());
            }

            let gop = ptr.cast::<GraphicsOutputProtocol>();
            let mode = unsafe { &*(*gop).mode };
            let info = unsafe { &*(*mode).info };

            let buffer = FrameBuffer {
                base: (mode.frame_buffer_base),
                size: (mode.frame_buffer_size),
                width: (info.horizontal_resolution),
                height: (info.vertical_resolution),
                stride: (info.pixels_per_scan_line),
                format: (info.pixel_format),
            };
            // println!("frame buffer: {:?}", buffer);
            Ok(buffer)
        }
        /// Exit boot services and cache information for kernel
        #[inline]
        fn exit(&self, parent_handler: Handle) -> Result<*const OsInfo, EfiErr> {
            // We call get memory map twice, first time to initlize the map size, then we allocate a buffer
            // then we call get memory map again this time expecting the actual memory map as an answer
            let mut map = null_mut();
            let mut map_size: usize = 0;
            let mut key: usize = 0;
            let mut desc_size: usize = 0;
            let mut version: u32 = 0;

            // call once to initlize values
            let _status = unsafe {
                ((*self.boot_services).get_memory_map)(
                    &mut map_size,
                    map,
                    &mut key,
                    &mut desc_size,
                    &mut version,
                )
                // Should fail here so no check on fails
            };
            // Allocate space one last time before locking in the memory map
            let raw = self.alloc_cache_space();
            println!("os info physical address memory: {:?}", raw);

            // Allocate buffer with extra space to not recieve BUFFER_TOO_SMALL err
            map_size = map_size * 2;
            let layout = Layout::from_size_align(map_size, align_of::<MemoryDescriptor>())
                .expect("Invalid memory map layout");
            map = unsafe {
                KERNEL_INFORMATION_ALLOCATOR
                    .alloc(layout)
                    .cast::<MemoryDescriptor>()
            };

            // Call a second time now expecting to get the memory map
            unsafe {
                let status = resultify_status(((*self.boot_services).get_memory_map)(
                    &mut map_size,
                    map,
                    &mut key,
                    &mut desc_size,
                    &mut version,
                ));
                if status.is_err() {
                    return Err(status.unwrap_err());
                }
            };
            let final_map = MemoryMap::new(map, map_size, desc_size);
            // for m in final_map {
            //     println!("{:?}", m);
            // }
            unsafe { raw.write(OsInfo::new(self.get_vga_info().unwrap(), &final_map)) };
            unsafe {
                let status = resultify_status(((*self.boot_services).exit_boot_services)(
                    parent_handler.cast(),
                    key,
                ));
                if status.is_err() {
                    println!("Something went wrong");
                    return Err(status.unwrap_err());
                }
            };
            Ok(raw)
        }
        #[inline]
        fn load_kernel_image(&self, parent_handler: Handle, path: &str) -> Result<*mut u8, EfiErr> {
            let mut interface_loadedimage = null_mut();

            // Get loaded image protcol interface

            unsafe {
                let status = ((*self.boot_services).open_protocol)(
                    parent_handler.cast(),
                    &LoadedImageProtocol::GUID,
                    &mut interface_loadedimage,
                    parent_handler.cast(),
                    null_mut(),
                    0000_0002, // Get protocol flag
                );
                if status.is_error() {
                    return Err(resultify_status(status).unwrap_err());
                }
            };

            // Get the device handler of that interface (the hdd/ssd handler)
            let device_handle =
                unsafe { (*interface_loadedimage.cast::<LoadedImageProtocol>()).device_handle };
            let mut interface_filesys = null_mut();

            // Get interface to filesystem protocol
            unsafe {
                let status = ((*self.boot_services).open_protocol)(
                    device_handle.cast(),
                    &SimpleFileSystemProtocol::GUID,
                    &mut interface_filesys,
                    parent_handler.cast(),
                    null_mut(),
                    0000_0002, // Get protocol flag
                );
                if status.is_error() {
                    return Err(resultify_status(status).unwrap_err());
                }
            };

            // Create a utf16 buffer containing path text
            let mut buffer = EfiStringBuffer::new();
            buffer.write(path);
            let mut _filesystem_protocol = interface_filesys.cast::<SimpleFileSystemProtocol>();

            // Get the directory the entire volume sits on
            let mut fv1 = null_mut();
            unsafe {
                let status = ((*_filesystem_protocol).open_volume)(_filesystem_protocol, &mut fv1);
                if status.is_error() {
                    return Err(resultify_status(status).unwrap_err());
                }
            }

            // Get object representing the file we want to read
            let mut kernel_file = null_mut();
            unsafe {
                let status = ((*fv1).open)(
                    fv1,
                    &mut kernel_file,
                    buffer.as_ptr(),
                    FileMode::READ,
                    FileAttribute::READ_ONLY,
                );
                if status.is_error() {
                    return Err(resultify_status(status).unwrap_err());
                }
            };

            // Get file size info for read service (requires length of bytes we want to read)
            let mut b = EfiStringBuffer::new();
            unsafe {
                let status = ((*kernel_file).get_info)(
                    kernel_file,
                    &FileInfo::ID,
                    &mut b.len(),
                    b.as_mut_ptr().cast(),
                );
                if status.is_error() {
                    return Err(resultify_status(status).unwrap_err());
                }
            }

            // Create a buffer with given file length and read into it the file
            let mut info = unsafe { (*b.as_ptr().cast::<FileInfo>()).file_size as usize };
            let layout = Layout::from_size_align(info, 8).expect("Invalid file layout");
            let file_buffer = allocate_kernel(self, layout).unwrap();
            unsafe {
                let status = ((*kernel_file).read)(kernel_file, &mut info, file_buffer.cast());
                if status.is_error() {
                    return Err(resultify_status(status).unwrap_err());
                }
            };

            Ok(file_buffer)
        }
    }
    // Tell the compiler SystemTable is thread safe (its not)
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
