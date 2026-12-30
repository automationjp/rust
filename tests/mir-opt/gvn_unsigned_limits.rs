//@ test-mir-pass: GVN

// CHECK-LABEL: fn shifted(
// CHECK: _0 = const true;
pub fn shifted(x: u64) -> bool {
    (x >> 56) <= 255
}

// CHECK-LABEL: fn mixed_width(
// CHECK: _0 = const false;
pub fn mixed_width(x: u16) -> bool {
    256 <= (x >> 8_u128)
}

// CHECK-LABEL: fn wide(
// CHECK: _0 = const true;
pub fn wide(x: u128) -> bool {
    (x >> 127_u8) < 2
}

// CHECK-LABEL: fn quotient(
// CHECK: _0 = const false;
pub fn quotient(x: u16) -> bool {
    x / 257 > 255
}

// CHECK-LABEL: fn impossible(
// CHECK: _0 = const false;
pub fn impossible(x: u32) -> bool {
    x % 256 == 256
}

// CHECK-LABEL: fn impossible_flipped(
// CHECK: _0 = const true;
pub fn impossible_flipped(x: u8) -> bool {
    256 != x as u32
}

// CHECK-LABEL: fn strict_limit(
// CHECK: _0 = Lt(
pub fn strict_limit(x: u64) -> bool {
    (x >> 56) < 255
}

// CHECK-LABEL: fn possible(
// CHECK: _0 = Eq(
pub fn possible(x: u16) -> bool {
    x / 257 == 255
}

// CHECK-LABEL: fn variable(
// CHECK: _0 = Le(
pub fn variable(x: u32, n: u8) -> bool {
    (x >> n) <= 255
}

// CHECK-LABEL: fn signed(
// CHECK: _0 = Le(
pub fn signed(x: i32) -> bool {
    (x >> 24) <= 127
}

// CHECK-LABEL: fn left_shift(
// CHECK: _0 = Le(
pub fn left_shift(x: u32) -> bool {
    (x << 16) <= 65535
}

// CHECK-LABEL: fn zero_divisor(
// CHECK: assert(!const true,
// CHECK: _0 = Le(
#[allow(unconditional_panic)]
pub fn zero_divisor(x: u32) -> bool {
    x / 0 <= 100
}
