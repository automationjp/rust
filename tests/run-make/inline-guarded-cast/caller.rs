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

pub fn swapped(x: u32) -> u8 {
    guard::narrow(255 & x)
}

pub fn remainder(x: u32) -> u8 {
    guard::narrow(x % 256)
}

pub fn wider_remainder(x: u32) -> u8 {
    guard::narrow(x % 257)
}

pub fn or_mask(x: u32) -> u8 {
    guard::narrow(x | 255)
}

pub fn lossy(x: u32) -> u8 {
    guard::truncate(x & 511)
}

pub fn widening(x: u16) -> u32 {
    guard::widen(x & 255)
}

pub fn strict_mask(x: u32) -> u8 {
    guard::strict(x & 255)
}

pub fn reverse_mask(x: u32) -> u8 {
    guard::reversed(x & 255)
}

pub fn reverse_remainder(x: u32) -> u8 {
    guard::reversed_strict(x % 256)
}

pub fn wrong_direction(x: u32) -> u8 {
    guard::lower_bound(x & 255)
}

pub fn from_byte(x: u8) -> u8 {
    guard::narrow(x as u32)
}

pub fn from_word(x: u16) -> u8 {
    guard::narrow(x as u32)
}

pub fn from_signed(x: i8) -> u8 {
    guard::narrow(x as u32)
}

pub fn divide(x: u32) -> u8 {
    guard::narrow(x / 16_777_216)
}

pub fn divided_wide(x: u32) -> u8 {
    guard::narrow(x / 16_777_215)
}

pub fn shift(x: u32) -> u8 {
    guard::narrow(x >> 24)
}

pub fn shift_byte(x: u32) -> u8 {
    guard::narrow(x >> 24_u8)
}

pub fn shift_wide(x: u32) -> u8 {
    guard::narrow(x >> 23)
}

pub fn dynamic(x: u32, d: u32) -> u8 {
    guard::narrow(x / d)
}

pub fn variable_shift(x: u32, d: i8) -> u8 {
    guard::narrow(x >> d)
}

pub fn signed_shift(x: i32) -> u8 {
    guard::narrow((x >> 24) as u32)
}

#[allow(unconditional_panic)]
pub fn zero_divisor(x: u32) -> u8 {
    guard::narrow(x / 0)
}

#[allow(arithmetic_overflow)]
pub fn overshift(x: u32) -> u8 {
    guard::narrow(x >> 32_u128)
}

#[allow(arithmetic_overflow)]
pub fn negative_shift(x: u32) -> u8 {
    guard::narrow(x >> -8_i8)
}
