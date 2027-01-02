extern crate alloc;

pub mod input;
pub mod output;

use core::{
    fmt::{Debug, Display},
    iter::Map,
};

use alloc::{
    string::{FromUtf16Error, String},
    vec,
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

    pub fn from_vec_no_replace(mut vec: Vec<EfiChar16>) -> Self {
        vec.push(EfiChar16(0));
        Self { vec }
    }

    fn fix_newline(iter: impl Iterator<Item = EfiChar16>) -> impl Iterator<Item = EfiChar16> {
        iter.flat_map(|c| match c.to_char() {
            Some('\n' | '\r') => vec![EfiChar16(b'\n' as u16), EfiChar16(b'\r' as u16)],
            _ => vec![c],
        })
    }

    pub fn from_vec(vec: Vec<EfiChar16>) -> Self {
        Self::from_vec_no_replace(Self::fix_newline(vec.iter().copied()).collect())
    }

    pub fn from_string(s: String) -> Self {
        let utf16_encoded = s.encode_utf16();
        let result = Self::from_vec(utf16_encoded.map(|c| EfiChar16(c)).collect());
        result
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

    pub fn as_mut_ptr(&mut self) -> *mut EfiChar16 {
        self.vec.as_mut_ptr()
    }
}

impl Display for EfiString {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.to_string().ok().ok_or(core::fmt::Error)?)
    }
}

impl Debug for EfiString {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "\"{}\"", self)
    }
}
