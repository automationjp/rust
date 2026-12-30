extern crate sig;

pub fn inferred(x: u8) -> u8 {
    sig::wide(x, 0, 0, 0, 0, 0, 0, 0, 3)
}

pub fn prohibited(x: u8) -> u8 {
    sig::never(x)
}

pub fn hinted(x: u8) -> u8 {
    sig::hint(x)
}
