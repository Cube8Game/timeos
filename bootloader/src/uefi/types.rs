use core::ffi::c_void;

pub type EfiHandle = *mut c_void;
use core::fmt::Debug;

use alloc::string::ToString;
#[repr(transparent)]
#[derive(Debug, Clone, Copy)]
pub struct EfiEvent(*mut core::ffi::c_void);

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct EfiStatus(pub usize);

impl EfiStatus {
    const ERROR_BIT: usize = 1 << (usize::BITS - 1);

    const fn error(code: usize) -> Self {
        Self(code | Self::ERROR_BIT)
    }

    pub fn is_success(&self) -> bool {
        self.0 & Self::ERROR_BIT == 0
    }

    pub const SUCCESS: Self = Self(0);
    pub const LOAD_ERROR: Self = Self::error(1);
    pub const INVALID_PARAMETER: Self = Self::error(2);
    pub const UNSUPPORTED: Self = Self::error(3);
    pub const BAD_BUFFER_SIZE: Self = Self::error(4);
    pub const BUFFER_TOO_SMALL: Self = Self::error(5);
    pub const NOT_READY: Self = Self::error(6);
    pub const DEVICE_ERROR: Self = Self::error(7);
    pub const WRITE_PROTECTED: Self = Self::error(8);
    pub const OUT_OF_RESOURCES: Self = Self::error(9);
    pub const VOLUME_CORRUPTED: Self = Self::error(10);
    pub const VOLUME_FULL: Self = Self::error(11);
    pub const NO_MEDIA: Self = Self::error(12);
    pub const MEDIA_CHANGED: Self = Self::error(13);
    pub const NOT_FOUND: Self = Self::error(14);
    pub const ACCESS_DENIED: Self = Self::error(15);
    pub const NO_RESPONSE: Self = Self::error(16);
    pub const NO_MAPPING: Self = Self::error(17);
    pub const TIMEOUT: Self = Self::error(18);
    pub const NOT_STARTED: Self = Self::error(19);
    pub const ALREADY_STARTED: Self = Self::error(20);
    pub const ABORTED: Self = Self::error(21);
    pub const ICMP_ERROR: Self = Self::error(22);
    pub const TFTP_ERROR: Self = Self::error(23);
    pub const PROTOCOL_ERROR: Self = Self::error(24);
    pub const INCOMPATIBLE_VERSION: Self = Self::error(25);
    pub const SECURITY_VIOLATION: Self = Self::error(26);
    pub const CRC_ERROR: Self = Self::error(27);
    pub const END_OF_MEDIA: Self = Self::error(28);
    pub const END_OF_FILE: Self = Self::error(31);
    pub const INVALID_LANGUAGE: Self = Self::error(32);
    pub const COMPROMISED_DATA: Self = Self::error(33);
    pub const IP_ADDRESS_CONFLICT: Self = Self::error(34);
    pub const HTTP_ERROR: Self = Self::error(35);
}

impl Debug for EfiStatus {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "EfiStatus::{0}",
            match *self {
                EfiStatus::SUCCESS => "SUCCESS",
                EfiStatus::LOAD_ERROR => "LOAD_ERROR",
                EfiStatus::INVALID_PARAMETER => "INVALID_PARAMETER",
                EfiStatus::UNSUPPORTED => "UNSUPPORTED",
                EfiStatus::BAD_BUFFER_SIZE => "BAD_BUFFER_SIZE",
                EfiStatus::BUFFER_TOO_SMALL => "BUFFER_TOO_SMALL",
                EfiStatus::NOT_READY => "NOT_READY",
                EfiStatus::DEVICE_ERROR => "DEVICE_ERROR",
                EfiStatus::WRITE_PROTECTED => "WRITE_PROTECTED",
                EfiStatus::OUT_OF_RESOURCES => "OUT_OF_RESOURCES",
                EfiStatus::VOLUME_CORRUPTED => "VOLUME_CORRUPTED",
                EfiStatus::VOLUME_FULL => "VOLUME_FULL",
                EfiStatus::NO_MEDIA => "NO_MEDIA",
                EfiStatus::MEDIA_CHANGED => "MEDIA_CHANGED",
                EfiStatus::NOT_FOUND => "NOT_FOUND",
                EfiStatus::ACCESS_DENIED => "ACCESS_DENIED",
                EfiStatus::NO_RESPONSE => "NO_RESPONSE",
                EfiStatus::NO_MAPPING => "NO_MAPPING",
                EfiStatus::TIMEOUT => "TIMEOUT",
                EfiStatus::NOT_STARTED => "NOT_STARTED",
                EfiStatus::ALREADY_STARTED => "ALREADY_STARTED",
                EfiStatus::ABORTED => "ABORTED",
                EfiStatus::ICMP_ERROR => "ICMP_ERROR",
                EfiStatus::TFTP_ERROR => "TFTP_ERROR",
                EfiStatus::PROTOCOL_ERROR => "PROTOCOL_ERROR",
                EfiStatus::INCOMPATIBLE_VERSION => "INCOMPATIBLE_VERSION",
                EfiStatus::SECURITY_VIOLATION => "SECURITY_VIOLATION",
                EfiStatus::CRC_ERROR => "CRC_ERROR",
                EfiStatus::END_OF_MEDIA => "END_OF_MEDIA",
                EfiStatus::END_OF_FILE => "END_OF_FILE",
                EfiStatus::INVALID_LANGUAGE => "INVALID_LANGUAGE",
                EfiStatus::COMPROMISED_DATA => "COMPROMISED_DATA",
                EfiStatus::IP_ADDRESS_CONFLICT => "IP_ADDRESS_CONFLICT",
                EfiStatus::HTTP_ERROR => "HTTP_ERROR",

                _ => "UNKNOWN",
            }
            .to_string()
        )
    }
}

// EFI memory allocation types

// To be used in the future with EfiBootServices.allocate_pages

// pub type EfiPhysicalAddress = u64;

// #[repr(C)]
// #[derive(Debug, Clone, Copy, PartialEq, Eq)]
// pub enum EfiAllocateType {
//     AllocateAnyPages,
//     AllocateMaxAddress,
//     AllocateAddress,
//     MaxAllocateType,
// }

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EfiMemoryType {
    EfiReservedMemoryType,
    EfiLoaderCode,
    EfiLoaderData,
    EfiBootServicesCode,
    EfiBootServicesData,
    EfiRuntimeServicesCode,
    EfiRuntimeServicesData,
    EfiConventionalMemory,
    EfiUnusableMemory,
    EfiACPIReclaimMemory,
    EfiACPIMemoryNVS,
    EfiMemoryMappedIO,
    EfiMemoryMappedIOPortSpace,
    EfiPalCode,
    EfiPersistentMemory,
    EfiUnacceptedMemoryType,
    EfiMaxMemoryType,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EfiGuid {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}
