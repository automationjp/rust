pub fn wide(a: u8, _: u8, _: u8, _: u8, _: u8, _: u8, _: u8, _: u8, i: u8) -> u8 {
    a ^ i
}

#[inline(never)]
pub fn never(x: u8) -> u8 {
    x
}

#[inline]
pub fn hint(x: u8) -> u8 {
    x
}
