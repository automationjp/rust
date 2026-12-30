#![allow(unused_comparisons)]

pub fn below_one(x: u32) -> u8 {
    if x < 1 { 7 } else { 13 }
}

pub fn positive(x: usize) -> u8 {
    if x > 0 { 7 } else { 13 }
}

pub fn at_zero(x: u8) -> u8 {
    if x <= 0 { 7 } else { 13 }
}

pub fn flipped(x: u128) -> u8 {
    if 1 <= x { 7 } else { 13 }
}

pub fn near_max(x: u8) -> u8 {
    if 254 < x { 7 } else { 13 }
}

pub fn at_max(x: u8) -> u8 {
    if x >= 255 { 7 } else { 13 }
}

pub fn below_max(x: u8) -> u8 {
    if x < 255 { 7 } else { 13 }
}

pub fn not_max(x: u8) -> u8 {
    if 254 >= x { 7 } else { 13 }
}

pub fn signed(x: i32) -> u8 {
    if x < 1 { 7 } else { 13 }
}

pub fn interior(x: u8) -> u8 {
    if x < 2 { 7 } else { 13 }
}

fn main() {
    for x in 0..=u8::MAX {
        let input = std::hint::black_box(x);
        let (zero, nonzero) = if x == 0 { (7, 13) } else { (13, 7) };
        let (max, other) = if x == 255 { (7, 13) } else { (13, 7) };
        assert_eq!(below_one(input.into()), zero);
        assert_eq!(positive(input.into()), nonzero);
        assert_eq!(at_zero(input), zero);
        assert_eq!(flipped(input.into()), nonzero);
        assert_eq!(near_max(input), max);
        assert_eq!(at_max(input), max);
        assert_eq!(below_max(input), other);
        assert_eq!(not_max(input), other);
    }
}
