use crate::{Color, Screen};
use spin::Once;
static SCREEN: Once<&Screen> = Once::new();

/// Initilize console and clear screen from bootloader
pub fn init_screen(boot_info: *const efi::OsInfo) {
    // Init information from bootloader
    let raw_boot_info = unsafe { *boot_info };
    let graphics_frame_buffer = raw_boot_info.graphics_frame_buffer;

    SCREEN.call_once(|| &Screen::new_from_efi_frame(&graphics_frame_buffer, Color::White));
    SCREEN.clear();
}
