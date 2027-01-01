#![no_main]
#![no_std]

use efi::FrameBuffer;

use crate::{color::Color, constants::VDA_TEXT_BUFFER_ADDRESS};

pub mod color;
pub mod console;
mod constants;
pub mod screen;
