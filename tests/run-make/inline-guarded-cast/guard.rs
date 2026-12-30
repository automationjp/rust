pub fn narrow(x: u32) -> u8 {
    assert!(x <= 255);
    x as u8
}

#[inline(never)]
pub fn keep(x: u32) -> u8 {
    assert!(x <= 255);
    x as u8
}

pub fn truncate(x: u32) -> u8 {
    assert!(x <= 511);
    x as u8
}

pub fn widen(x: u16) -> u32 {
    assert!(x <= 255);
    x as u32
}
