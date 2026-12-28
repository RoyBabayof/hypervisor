#![no_main]
#![no_std]

use crate::{
    constants::{BLACK, CHAR_ARRAY_SIZE, VDA_TEXT_BUFFER_ADDRESS},
    types::VgaChar,
};

mod constants;
mod types;

pub fn print(text: &str, fgcolor: usize) -> Result<(), ()> {
    for char in text.chars() {
        let v = VgaChar::new(BLACK, fgcolor, char);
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
