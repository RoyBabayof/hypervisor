#[derive(Clone, Copy)]
#[repr(u8)]
pub enum Color {
    Black,
    Blue,
    Green,
    Cyan,
    Red,
    Magenta,
    Brown,
    LightGray,
    DarkGray,
    LightBlue,
    LightGreen,
    LightCyan,
    LightRed,
    Pink,
    Yellow,
    White,
}

impl Color {
    pub const fn rgb(self) -> u32 {
        match self {
            Color::Black => 0x000000,
            Color::Blue => 0x0000AA,
            Color::Green => 0x00AA00,
            Color::Cyan => 0x00AAAA,
            Color::Red => 0xAA0000,
            Color::Magenta => 0xAA00AA,
            Color::Brown => 0xAA5500,
            Color::LightGray => 0xAAAAAA,
            Color::DarkGray => 0x555555,
            Color::LightBlue => 0x5555FF,
            Color::LightGreen => 0x55FF55,
            Color::LightCyan => 0x55FFFF,
            Color::LightRed => 0xFF5555,
            Color::Pink => 0xFF55FF,
            Color::Yellow => 0xFFFF55,
            Color::White => 0xFFFFFF,
        }
    }
}

#[repr(C)]
pub struct Attribute(u8);

impl Attribute {
    pub const fn new(fg: Color, bg: Color) -> Self {
        // bg is masked to 3 bits, so bit 7 (blink) stays clear
        Self(((bg as u8 & 0x07) << 4) | fg as u8)
    }

    pub const fn blinking(self) -> Self {
        Self(self.0 | 0x80)
    }
}

#[repr(C)]
pub struct VgaChar {
    letter: u8,
    attribute: Attribute,
}
impl VgaChar {
    pub fn new(char: u8, attribute: Attribute) -> Self {
        Self {
            letter: char,
            attribute,
        }
    }
}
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
