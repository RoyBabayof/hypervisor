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
            attribute: attribute,
        }
    }
}
