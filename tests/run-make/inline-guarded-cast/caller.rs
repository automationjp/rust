extern crate guard;

pub fn masked(x: u32) -> u8 {
    guard::narrow(x & 255)
}

pub fn unknown(x: u32) -> u8 {
    guard::narrow(x)
}

pub fn wider(x: u32) -> u8 {
    guard::narrow(x & 511)
}

pub fn forbidden(x: u32) -> u8 {
    guard::keep(x & 255)
}
