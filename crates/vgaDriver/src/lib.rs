#![no_main]
#![no_std]

use crate::{
    constants::VDA_TEXT_BUFFER_ADDRESS,
    types::{Attribute, Color, VgaChar},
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
