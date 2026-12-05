use core::ffi::c_void;

pub type EfiHandle = *mut c_void;

#[repr(transparent)]
pub struct EfiStatus(pub usize);

// EFI memory allocation types

// To be used in the future with EfiBootServices.allocate_pages

// pub type EfiPhysicalAddress = u64;

// #[repr(C)]
// pub enum EfiAllocateType {
//     AllocateAnyPages,
//     AllocateMaxAddress,
//     AllocateAddress,
//     MaxAllocateType,
// }

#[repr(C)]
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
