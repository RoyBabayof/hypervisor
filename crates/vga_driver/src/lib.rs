#![no_main]
#![no_std]

use efi::FrameBuffer;

use crate::{
    constants::VDA_TEXT_BUFFER_ADDRESS,
    types::{Attribute, Color, Location, VgaChar},
};
mod constants;
pub mod types;

pub fn print(text: &str, fgcolor: Color) -> Result<(), ()> {
    for char in text.chars() {
        let v = VgaChar::new(char as u8, Attribute::new(fgcolor, Color::Black));
        let p = unsafe {
            core::slice::from_raw_parts(
                core::ptr::from_ref(&v).cast::<u8>(),
                core::mem::size_of_val(&v),
            )
        };
        unsafe { write_at(VDA_TEXT_BUFFER_ADDRESS, p) };
    }
    Ok(())
}

unsafe fn write_at(addr: u64, data: &[u8]) {
    let ptr = addr as usize as *mut u8;
    unsafe {
        core::ptr::copy_nonoverlapping(data.as_ptr(), ptr, data.len());
    }
}

/// Put color in top left pixel
pub fn draw_pixel(frame_buffer: &efi::FrameBuffer, color: Color, location: Location) {
    let rgb = color.rgb();
    // Check for RGB OR BGR
    let value = if frame_buffer.format == uefi_raw::protocol::console::GraphicsPixelFormat::PIXEL_RED_GREEN_BLUE_RESERVED_8_BIT_PER_COLOR {
        rgb.swap_bytes() >> 8 // Swap bytes from rgb and move everything 8 bits left on little idian (we have 24 bits of data and 8 empty bits)
    } else {
        rgb
    };
    let buffer = frame_buffer.base as *mut u32;
    unsafe {
        buffer
            .add(location.buffer_offest)
            .write_volatile(value as u32);
    }
}
