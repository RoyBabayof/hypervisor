use crate::{Color, color, constants::BLACK_COLOR_CODE};

#[repr(C)]
pub struct Location {
    x: usize,
    y: usize,
    stride: u32, // stride is the number of pixels that fit in one row
    pub buffer_offest: usize,
}
impl Location {
    pub fn new(x: usize, y: usize, stride: u32) -> Self {
        Self {
            x,
            y,
            stride,
            buffer_offest: (y * (stride as usize) + x), // you multifly the number of rows in the max pixels per row to get the row y means
        }
    }
}
pub struct Bounds {
    line_max_length: usize,
    size: usize,
}
impl Bounds {
    #[inline]
    pub fn len(&self) -> usize {
        self.size
    }
    #[inline]
    pub fn line_length(&self) -> usize {
        self.line_max_length
    }
}

pub struct Screen {
    pub current_line_offset: usize,
    bounds: Bounds,
    defualt_text_color: u32,
    pixel_format: uefi_raw::protocol::console::GraphicsPixelFormat,
    buffer: *mut u32,
}
impl Screen {
    pub fn new_from_efi_frame(frame_buffer: &efi::FrameBuffer, defualt_text_color: Color) -> Self {
        let bounds = Bounds {
            line_max_length: frame_buffer.stride as usize,
            size: frame_buffer.size,
        };
        // Check for RGB OR BGR
        let color_code = get_color_code(frame_buffer.format, defualt_text_color);
        Self {
            current_line_offset: 0,
            bounds,
            defualt_text_color: color_code,
            pixel_format: frame_buffer.format,
            buffer: frame_buffer.base as *mut u32,
        }
    }
    pub fn clear(&mut self) {
        let mut pixel_count: usize = 0;
        let color_code = get_color_code(self.pixel_format, Color::Black);
        loop {
            if self.bounds.len() == pixel_count {
                break;
            }
            unsafe {
                self.buffer.add(pixel_count).write_volatile(color_code);
            }
            pixel_count += 1;
        }
        self.current_line_offset = 0;
    }
    pub fn draw_pixel(&mut self, location: Location, color_code: u32) {
        unsafe {
            self.buffer
                .add(location.buffer_offest)
                .write_volatile(color_code);
        }
        self.current_line_offset += location.buffer_offest;
    }
    #[inline]
    pub fn draw_pixel_from_offset(&mut self, color_code: u32) {
        unsafe {
            self.buffer
                .add(self.current_line_offset)
                .write_volatile(color_code);
        }
        self.current_line_offset += 1;
    }
    pub fn get_pixel_format(&self) -> uefi_raw::protocol::console::GraphicsPixelFormat {
        self.pixel_format
    }
    pub fn newline_pixel(&mut self) {
        self.current_line_offset += self.bounds.line_max_length - 8;
    }
    pub fn newline(&mut self) {
        self.current_line_offset += self.bounds.line_max_length * 8;
    }
}
pub fn get_color_code(
    format: uefi_raw::protocol::console::GraphicsPixelFormat,
    color: Color,
) -> u32 {
    if format == uefi_raw::protocol::console::GraphicsPixelFormat::PIXEL_RED_GREEN_BLUE_RESERVED_8_BIT_PER_COLOR{
        // Swap bytes from rgb and move everything 8 bits left on little idian (we have 24 bits of data and 8 empty bits)
        color.rgb().swap_bytes() >> 8
    }
    else{
        color.rgb()
    }
}
