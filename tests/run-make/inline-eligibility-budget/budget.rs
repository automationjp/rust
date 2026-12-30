pub fn at_limit(x: u32) -> u32 {
    (x ^ 1) & 7
}

pub fn over_limit(x: u32) -> u32 {
    ((x ^ 1) & 7) | 8
}

pub fn branches(x: u32) -> u32 {
    match x {
        0 => 7,
        1 => 13,
        2 => 23,
        _ => 29,
    }
}

#[inline(never)]
pub fn opaque(x: u32) -> u32 {
    x
}

pub fn non_leaf(x: u32) -> u32 {
    opaque(x)
}

pub fn straight(x: u32) -> u32 {
    ((((((x ^ 1) & 7) | 8) ^ 3) & 15) ^ 2) | 16
}
