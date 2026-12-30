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

pub fn strict(x: u32) -> u8 {
    assert!(x < 256);
    x as u8
}

pub fn reversed(x: u32) -> u8 {
    assert!(255 >= x);
    x as u8
}

pub fn reversed_strict(x: u32) -> u8 {
    assert!(256 > x);
    x as u8
}

pub fn lower_bound(x: u32) -> u8 {
    assert!(x >= 255);
    x as u8
}
