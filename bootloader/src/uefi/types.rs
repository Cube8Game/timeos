use core::ffi::c_void;

pub type EfiHandle = *mut c_void;

#[repr(transparent)]
#[derive(Debug, Clone, Copy)]
pub struct EfiEvent(*mut core::ffi::c_void);

#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EfiStatus(pub usize);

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
