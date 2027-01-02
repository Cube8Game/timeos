extern crate alloc;

pub mod input;
pub mod output;

use core::{fmt::Display, ptr::NonNull};

use alloc::{
    string::{FromUtf16Error, String},
    vec::Vec,
};

#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd, Eq, Ord)]
pub struct EfiChar16(pub u16);

impl EfiChar16 {
    /// Converts a Rust `char` to an `EfiChar16`. Returns `None` if the character cannot be represented as a single 16 bit UTF-16 character.
    pub fn from_char(c: char) -> Option<Self> {
        let mut buffer = [0; 2];
        let char_slice = c.encode_utf16(&mut buffer);
        if let Some(char_u16) = char_slice.get(0) {
            if char_slice.len() == 1 {
                return Some(Self(*char_u16));
            }
        }
        None
    }

    /// Converts a Rust `String` to a null-terminated vector of `EfiChar16`. Returns `None` if any character cannot be converted into an `EfiChar16`.
    pub fn from_string(s: String) -> Vec<Self> {
        let utf16_encoded = s.encode_utf16();
        let mut result: Vec<EfiChar16> = utf16_encoded.map(|c| Self(c)).collect();
        result.push(Self(0)); // Null-terminate the string
        result
    }

    pub fn to_char(&self) -> Option<char> {
        if self.0 == 0 {
            return None;
        }
        char::from_u32(self.0 as u32)
    }
}

#[derive(PartialEq, PartialOrd, Eq, Ord)]
pub struct EfiString {
    vec: Vec<EfiChar16>,
}

impl EfiString {
    pub fn to_string(&self) -> Result<String, FromUtf16Error> {
        String::from_utf16(
            self.vec
                .iter()
                .map(|c| c.0)
                .collect::<Vec<u16>>()
                .as_slice(),
        )
    }

    pub fn to_string_lossy(&self) -> String {
        String::from_utf16_lossy(
            self.vec
                .iter()
                .map(|c| c.0)
                .collect::<Vec<u16>>()
                .as_slice(),
        )
    }

    pub fn from_vec(mut vec: Vec<EfiChar16>) -> Self {
        vec.push(EfiChar16(0));
        Self { vec }
    }

    pub fn from_slice(slice: &[EfiChar16]) -> Self {
        Self::from_vec(Vec::from(slice))
    }

    pub fn empty() -> Self {
        Self::from_vec(Vec::new())
    }

    pub unsafe fn from_ptr(ptr: *const EfiChar16) -> Self {
        let mut result_vec = Vec::new();
        let mut current = ptr;

        while unsafe { current.read() } != EfiChar16(0) {
            result_vec.push(unsafe { current.read() });
            current = unsafe { current.add(1) };
        }

        Self::from_vec(result_vec)
    }

    pub fn push(&mut self, c: EfiChar16) {
        self.vec.insert(self.vec.len(), c);
    }

    pub fn as_ptr(&self) -> *const EfiChar16 {
        self.vec.as_ptr()
    }

    pub fn as_mut_ptr(&mut self) -> *const EfiChar16 {
        self.vec.as_mut_ptr()
    }
}

impl Display for EfiString {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.to_string().ok().ok_or(core::fmt::Error)?)
    }
}

pub unsafe fn efi_char16_to_string(efi_string: *const EfiChar16) -> Option<String> {
    if efi_string.is_null() {
        return None;
    }
    Some(unsafe { EfiString::from_ptr(efi_string).to_string().ok() }?)
}

pub fn efi_char16_buffer_to_string(buffer: &[u8]) -> String {
    EfiString::from_vec(
        buffer
            .chunks_exact(2)
            .map(|c| EfiChar16(u16::from_le_bytes([c[0], c[1]])))
            .collect(),
    )
    .to_string_lossy()
}
