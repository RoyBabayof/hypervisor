#[repr(C)]
pub struct VgaChar {
    background_color: usize,
    foreground_color: usize,
    letter: char,
}
impl VgaChar {
    pub fn new(bgcolor: usize, fgcolor: usize, letter: char) -> Self {
        Self {
            background_color: bgcolor,
            foreground_color: fgcolor,
            letter,
        }
    }
    pub fn print(&self) {}
}
