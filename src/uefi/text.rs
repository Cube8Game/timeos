#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default)]
pub struct EfiChar16(pub u16);

impl EfiChar16 {
    pub fn from_char(c: char) -> Option<Self> {
        let char_num = c as u32;
        if char_num >= 128 {
            return None;
        }
        Some(Self(c as u16))
    }
}
