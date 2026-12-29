// This enum was modified from the uefi_raw crate to fit better inside a Result type wrapper
use uefi_raw::{Status, newtype_enum, table::boot::MemoryDescriptor};

use crate::utils::uefi::SystemTable;

pub fn resultify_status(status: Status) -> Result<EfiSuccess, EfiErr> {
    if status.is_error() {
        Err(status.try_into().unwrap())
    } else {
        Ok(status.try_into().unwrap())
    }
}

newtype_enum! {
/// UEFI uses status codes in order to report successes, errors, and warnings.
///
/// The spec allows implementation-specific status codes, so the `Status`
/// constants are not a comprehensive list of all possible values.
pub enum EfiErr: usize => {
    /// The string contained characters that could not be rendered and were skipped.
    WARN_UNKNOWN_GLYPH      =  1,
    /// The handle was closed, but the file was not deleted.
    WARN_DELETE_FAILURE     =  2,
    /// The handle was closed, but the data to the file was not flushed properly.
    WARN_WRITE_FAILURE      =  3,
    /// The resulting buffer was too small, and the data was truncated.
    WARN_BUFFER_TOO_SMALL   =  4,
    /// The data has not been updated within the timeframe set by local policy.
    WARN_STALE_DATA         =  5,
    /// The resulting buffer contains UEFI-compliant file system.
    WARN_FILE_SYSTEM        =  6,
    /// The operation will be processed across a system reset.
    WARN_RESET_REQUIRED     =  7,

    /// The image failed to load.
    LOAD_ERROR              = Self::ERROR_BIT |  1,
    /// A parameter was incorrect.
    INVALID_PARAMETER       = Self::ERROR_BIT |  2,
    /// The operation is not supported.
    UNSUPPORTED             = Self::ERROR_BIT |  3,
    /// The buffer was not the proper size for the request.
    BAD_BUFFER_SIZE         = Self::ERROR_BIT |  4,
    /// The buffer is not large enough to hold the requested data.
    /// The required buffer size is returned in the appropriate parameter.
    BUFFER_TOO_SMALL        = Self::ERROR_BIT |  5,
    /// There is no data pending upon return.
    NOT_READY               = Self::ERROR_BIT |  6,
    /// The physical device reported an error while attempting the operation.
    DEVICE_ERROR            = Self::ERROR_BIT |  7,
    /// The device cannot be written to.
    WRITE_PROTECTED         = Self::ERROR_BIT |  8,
    /// A resource has run out.
    OUT_OF_RESOURCES        = Self::ERROR_BIT |  9,
    /// An inconsistency was detected on the file system.
    VOLUME_CORRUPTED        = Self::ERROR_BIT | 10,
    /// There is no more space on the file system.
    VOLUME_FULL             = Self::ERROR_BIT | 11,
    /// The device does not contain any medium to perform the operation.
    NO_MEDIA                = Self::ERROR_BIT | 12,
    /// The medium in the device has changed since the last access.
    MEDIA_CHANGED           = Self::ERROR_BIT | 13,
    /// The item was not found.
    NOT_FOUND               = Self::ERROR_BIT | 14,
    /// Access was denied.
    ACCESS_DENIED           = Self::ERROR_BIT | 15,
    /// The server was not found or did not respond to the request.
    NO_RESPONSE             = Self::ERROR_BIT | 16,
    /// A mapping to a device does not exist.
    NO_MAPPING              = Self::ERROR_BIT | 17,
    /// The timeout time expired.
    TIMEOUT                 = Self::ERROR_BIT | 18,
    /// The protocol has not been started.
    NOT_STARTED             = Self::ERROR_BIT | 19,
    /// The protocol has already been started.
    ALREADY_STARTED         = Self::ERROR_BIT | 20,
    /// The operation was aborted.
    ABORTED                 = Self::ERROR_BIT | 21,
    /// An ICMP error occurred during the network operation.
    ICMP_ERROR              = Self::ERROR_BIT | 22,
    /// A TFTP error occurred during the network operation.
    TFTP_ERROR              = Self::ERROR_BIT | 23,
    /// A protocol error occurred during the network operation.
    PROTOCOL_ERROR          = Self::ERROR_BIT | 24,
    /// The function encountered an internal version that was
    /// incompatible with a version requested by the caller.
    INCOMPATIBLE_VERSION    = Self::ERROR_BIT | 25,
    /// The function was not performed due to a security violation.
    SECURITY_VIOLATION      = Self::ERROR_BIT | 26,
    /// A CRC error was detected.
    CRC_ERROR               = Self::ERROR_BIT | 27,
    /// Beginning or end of media was reached
    END_OF_MEDIA            = Self::ERROR_BIT | 28,
    /// The end of the file was reached.
    END_OF_FILE             = Self::ERROR_BIT | 31,
    /// The language specified was invalid.
    INVALID_LANGUAGE        = Self::ERROR_BIT | 32,
    /// The security status of the data is unknown or compromised and
    /// the data must be updated or replaced to restore a valid security status.
    COMPROMISED_DATA        = Self::ERROR_BIT | 33,
    /// There is an address conflict address allocation
    IP_ADDRESS_CONFLICT     = Self::ERROR_BIT | 34,
    /// A HTTP error occurred during the network operation.
    HTTP_ERROR              = Self::ERROR_BIT | 35,
}}

newtype_enum! {
    pub enum EfiSuccess: usize =>{
         SUCCESS                 =  0,
    }
}

impl EfiErr {
    /// Bit indicating that a UEFI status code is an error.
    pub const ERROR_BIT: usize = 1 << (usize::BITS - 1);
}

impl TryFrom<Status> for EfiErr {
    type Error = &'static str;
    fn try_from(value: Status) -> Result<Self, Self::Error> {
        match value {
            Status::SUCCESS => Err("EfiErr does not represent sucsses"),

            Status::ABORTED => Ok(EfiErr::ABORTED),
            Status::ACCESS_DENIED => Ok(EfiErr::ACCESS_DENIED),
            Status::ALREADY_STARTED => Ok(EfiErr::ALREADY_STARTED),
            Status::BAD_BUFFER_SIZE => Ok(EfiErr::BAD_BUFFER_SIZE),
            Status::BUFFER_TOO_SMALL => Ok(EfiErr::BUFFER_TOO_SMALL),
            Status::COMPROMISED_DATA => Ok(EfiErr::COMPROMISED_DATA),
            Status::CRC_ERROR => Ok(EfiErr::CRC_ERROR),
            Status::DEVICE_ERROR => Ok(EfiErr::DEVICE_ERROR),
            Status::END_OF_FILE => Ok(EfiErr::END_OF_FILE),
            Status::END_OF_MEDIA => Ok(EfiErr::END_OF_MEDIA),
            Status::HTTP_ERROR => Ok(EfiErr::HTTP_ERROR),
            Status::ICMP_ERROR => Ok(EfiErr::ICMP_ERROR),
            Status::INCOMPATIBLE_VERSION => Ok(EfiErr::INCOMPATIBLE_VERSION),
            Status::INVALID_LANGUAGE => Ok(EfiErr::INVALID_LANGUAGE),
            Status::INVALID_PARAMETER => Ok(EfiErr::INVALID_PARAMETER),
            Status::IP_ADDRESS_CONFLICT => Ok(EfiErr::IP_ADDRESS_CONFLICT),
            Status::LOAD_ERROR => Ok(EfiErr::LOAD_ERROR),
            Status::MEDIA_CHANGED => Ok(EfiErr::MEDIA_CHANGED),
            Status::NOT_FOUND => Ok(EfiErr::NOT_FOUND),
            Status::NOT_READY => Ok(EfiErr::NOT_READY),
            Status::NOT_STARTED => Ok(EfiErr::NOT_STARTED),
            Status::NO_MAPPING => Ok(EfiErr::NO_MAPPING),
            Status::NO_MEDIA => Ok(EfiErr::NO_MEDIA),
            Status::NO_RESPONSE => Ok(EfiErr::NO_RESPONSE),
            Status::OUT_OF_RESOURCES => Ok(EfiErr::OUT_OF_RESOURCES),
            Status::PROTOCOL_ERROR => Ok(EfiErr::PROTOCOL_ERROR),
            Status::SECURITY_VIOLATION => Ok(EfiErr::SECURITY_VIOLATION),
            Status::TFTP_ERROR => Ok(EfiErr::TFTP_ERROR),
            Status::TIMEOUT => Ok(EfiErr::TIMEOUT),
            Status::UNSUPPORTED => Ok(EfiErr::UNSUPPORTED),
            Status::VOLUME_CORRUPTED => Ok(EfiErr::VOLUME_CORRUPTED),
            Status::VOLUME_FULL => Ok(EfiErr::VOLUME_FULL),
            Status::WARN_BUFFER_TOO_SMALL => Ok(EfiErr::WARN_BUFFER_TOO_SMALL),
            Status::WARN_DELETE_FAILURE => Ok(EfiErr::WARN_DELETE_FAILURE),
            Status::WARN_FILE_SYSTEM => Ok(EfiErr::WARN_FILE_SYSTEM),
            Status::WARN_RESET_REQUIRED => Ok(EfiErr::WARN_RESET_REQUIRED),
            Status::WARN_STALE_DATA => Ok(EfiErr::WARN_STALE_DATA),
            Status::WARN_UNKNOWN_GLYPH => Ok(EfiErr::WARN_UNKNOWN_GLYPH),
            Status::WARN_WRITE_FAILURE => Ok(EfiErr::WARN_WRITE_FAILURE),
            Status::WRITE_PROTECTED => Ok(EfiErr::WRITE_PROTECTED),
            _ => Err("Error not found"),
        }
    }
}

impl TryFrom<Status> for EfiSuccess {
    type Error = &'static str;
    fn try_from(value: Status) -> Result<Self, Self::Error> {
        match value {
            Status::SUCCESS => Ok(EfiSuccess::SUCCESS),
            _ => Err("EfiSuccsess does not represent error messeges"),
        }
    }
}

const STRING_BUFFER_SIZE: usize = 512;
//

pub struct EfiStringBuffer {
    char_amount: usize,
    buffer: [u16; STRING_BUFFER_SIZE],
}
impl EfiStringBuffer {
    pub fn new() -> Self {
        Self {
            char_amount: (STRING_BUFFER_SIZE),
            buffer: [0; STRING_BUFFER_SIZE],
        }
    }
    pub fn len(&self) -> usize {
        self.char_amount
    }
    pub fn as_ptr(&self) -> *const u16 {
        self.buffer.as_ptr()
    }

    pub fn as_mut_ptr(&mut self) -> *mut u16 {
        self.buffer.as_mut_ptr()
    }
    pub fn write(&mut self, text: &str) {
        let mut c = text.encode_utf16();
        for item in self.buffer.iter_mut() {
            if let Some(ch) = c.next() {
                *item = ch;
            } else {
                break; // Stop once `text` runs out of characters
            }
        }
    }
}

#[derive(Debug)]
pub struct MemoryMap<'a> {
    ptr: *const MemoryDescriptor,
    len: usize,
    descriptor_size: usize, // changes between firmwares (unknown in advanced)
    index: usize,
    _marker: core::marker::PhantomData<&'a MemoryDescriptor>,
}

impl<'a> MemoryMap<'a> {
    pub fn new(ptr: *const MemoryDescriptor, map_size: usize, descriptor_size: usize) -> Self {
        Self {
            ptr: ptr,
            len: map_size / descriptor_size,
            descriptor_size: descriptor_size,
            index: 0,
            _marker: core::marker::PhantomData,
        }
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn get(&self, index: usize) -> Option<&'a MemoryDescriptor> {
        if index >= self.len {
            return None;
        }
        unsafe { Some(&*self.ptr.byte_add(index * self.descriptor_size)) } // each member contained in the descriptor size
    }
}

impl<'a> Iterator for MemoryMap<'a> {
    type Item = &'a MemoryDescriptor;
    fn next(&mut self) -> Option<Self::Item> {
        let item = self.get(self.index)?;
        self.index += 1;
        Some(item)
    }
}
#[repr(C)]
pub struct OsInfo<'a> {
    signature: u16,
    systable: *const FrameBuffer,
    map: *const MemoryMap<'a>,
}

impl<'a> OsInfo<'a> {
    pub fn new(systable: *const FrameBuffer, map: *const MemoryMap<'a>) -> Self {
        Self {
            signature: 0x7182,
            systable,
            map,
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameBuffer {
    pub base: u64,   // physical addres of buffer
    pub size: usize, // total length of buffer
    pub width: u32,  // number of pixels per row
    pub height: u32, // number of rows
    pub stride: u32, // pixels per scan line, can be larger than width
    pub format: uefi_raw::protocol::console::GraphicsPixelFormat, // format can be RGB OR GBR
}
