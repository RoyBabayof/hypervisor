use crate::types::{EfiErr, EfiSuccess};
use uefi_raw::Status;

#[macro_export]
macro_rules! print {
    ($($args:tt)*) => {
        use core::fmt::Write;
        SYSTEM_TABLE
            .get()
            .unwrap()
            .write_fmt(format_args!($($args)*))
    };
}
#[macro_export]
macro_rules! println {
    () => {
        $crate::print!("\r\n")
    };
    ($($args:tt)*) => {{
        use core::fmt::Write;
        SYSTEM_TABLE
            .get()
            .unwrap()
            .write_fmt(format_args!($($args)*));
          SYSTEM_TABLE
            .get()
            .unwrap()
            .write_str("\r\n");
    }};
}

#[macro_export]
macro_rules! sleep {
    ($x:expr) => {
        SYSTEM_TABLE.get().unwrap().stall($x);
    };
}

#[macro_export]
macro_rules! clear_screen {
    () => {
        SYSTEM_TABLE.get().unwrap().clear_screen();
    };
}

#[macro_export]
pub fn resultify_status(status: Status) -> Result<EfiSuccess, EfiErr> {
    if status.is_error() {
        Err(status.try_into().unwrap())
    } else {
        Ok(status.try_into().unwrap())
    }
}
