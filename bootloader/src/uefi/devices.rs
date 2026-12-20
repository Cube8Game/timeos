#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct EfiDevicePathProtocol {
    type_: u8,
    sub_type: u8,
    length: [u8; 2],
}

impl EfiDevicePathProtocol {
    pub fn new(type_: u8, sub_type: u8, length: u16) -> Self {
        Self {
            type_: type_,
            sub_type: sub_type,
            length: length.to_le_bytes(),
        }
    }
}
