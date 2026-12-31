#![no_main]
#![no_std]
use uefi_raw::table::boot::MemoryDescriptor;

#[derive(Debug)]
pub struct MemoryMap<'a> {
    ptr: *const MemoryDescriptor,
    len: usize,
    descriptor_size: usize, // changes between firmwares (unknown in advanced)
    index: usize,
    _marker: core::marker::PhantomData<&'a MemoryDescriptor>,
}

impl<'a> MemoryMap<'a> {
    pub fn new(ptr: *const MemoryDescriptor, map_size: usize, descriptor_size: usize) -> Self {
        Self {
            ptr: ptr,
            len: map_size / descriptor_size,
            descriptor_size: descriptor_size,
            index: 0,
            _marker: core::marker::PhantomData,
        }
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn get(&self, index: usize) -> Option<&'a MemoryDescriptor> {
        if index >= self.len {
            return None;
        }
        unsafe { Some(&*self.ptr.byte_add(index * self.descriptor_size)) } // each member contained in the descriptor size
    }
}

impl<'a> Iterator for MemoryMap<'a> {
    type Item = &'a MemoryDescriptor;
    fn next(&mut self) -> Option<Self::Item> {
        let item = self.get(self.index)?;
        self.index += 1;
        Some(item)
    }
}
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct OsInfo<'a> {
    pub graphics_frame_buffer: *const FrameBuffer,
    pub map: *const MemoryMap<'a>,
}

impl<'a> OsInfo<'a> {
    pub fn new(graphics_frame_buffer: *const FrameBuffer, map: *const MemoryMap<'a>) -> Self {
        Self {
            graphics_frame_buffer,
            map,
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameBuffer {
    pub base: u64,   // physical addres of buffer
    pub size: usize, // total length of buffer
    pub width: u32,  // number of pixels per row
    pub height: u32, // number of rows
    pub stride: u32, // pixels per scan line, can be larger than width
    pub format: uefi_raw::protocol::console::GraphicsPixelFormat, // format can be RGB OR GBR
}
