use core::ffi::c_void;

pub type EfiHandle = *mut c_void;

#[repr(transparent)]
pub struct EfiStatus(pub usize);
