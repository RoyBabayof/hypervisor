use crate::{color::Color, constants, screen::Screen};
use font8x8::UnicodeFonts;

pub struct Console<T: UnicodeFonts> {
    pub screen: Screen,
    font: T,
    row_length: usize,
}

impl<T: UnicodeFonts> Console<T> {
    pub fn new_from_efi(
        frame_buffer: &efi::FrameBuffer,
        defualt_text_color: Color,
        font: T,
        row_length: usize,
    ) -> Self {
        let screen = Screen::new_from_efi_frame(frame_buffer, defualt_text_color);
        Self {
            screen,
            font,
            row_length,
        }
    }
    pub fn print_char(&mut self, c: char, color_code: u32) {
        // this returns a bitmap of 64 pixels
        let pixel_layout = self.font.get(c).unwrap_or([0; 8]); // print nothing if char is no reconized by font
        let original_offset = self.screen.current_line_offset;
        for pixel_row in pixel_layout.iter() {
            for i in 0..self.row_length {
                // bit shift all the bits left so the most left bit is the index we want
                let pixel = pixel_row & (1 << i) != 0;
                if pixel {
                    self.screen.draw_pixel_from_offset(color_code);
                } else {
                    self.screen
                        .draw_pixel_from_offset(constants::BLACK_COLOR_CODE);
                }
            }
            self.screen.newline_pixel();
        }
        self.screen.current_line_offset = original_offset + 8;
    }
}
