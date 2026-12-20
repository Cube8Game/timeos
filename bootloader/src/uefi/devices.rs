pub struct EfiDevicePathProtocol {
    type_: u8,
    sub_type: u8,
    length: [u8; 2],
}
