//@ test-mir-pass: GVN

// CHECK-LABEL: fn missing_bit(
// CHECK: _0 = const false;
pub fn missing_bit(x: u8) -> bool {
    x & 0xa0 == 0x10
}

// CHECK-LABEL: fn required_bit(
// CHECK: _0 = const true;
pub fn required_bit(x: u16) -> bool {
    0x80 != (0x24 | x)
}

// CHECK-LABEL: fn zero(
// CHECK: _0 = const false;
pub fn zero(x: u128) -> bool {
    (x | (1 << 127)) == 0
}

// CHECK-LABEL: fn side_effect(
// CHECK: copy _1() ->
// CHECK: _0 = const true;
pub fn side_effect(f: fn() -> u8) -> bool {
    (0xa0 & f()) != 1
}

// CHECK-LABEL: fn divisor(
// CHECK: assert(
// CHECK: _0 = const false;
pub fn divisor(x: u32, n: u32) -> bool {
    ((x / n) | 8) == 16
}

// CHECK-LABEL: fn possible_and(
// CHECK: _0 = Eq(
pub fn possible_and(x: u8) -> bool {
    (x & 0xa0) == 0x80
}

// CHECK-LABEL: fn possible_or(
// CHECK: _0 = Ne(
pub fn possible_or(x: u16) -> bool {
    (0x24 | x) != 0xa4
}

// CHECK-LABEL: fn dynamic(
// CHECK: _0 = Eq(
pub fn dynamic(x: u32, mask: u32) -> bool {
    (x | mask) == 2
}

// CHECK-LABEL: fn numeric_limit(
// CHECK: _0 = Eq(
pub fn numeric_limit(x: u16) -> bool {
    x % 161 == 1
}

// CHECK-LABEL: fn signed(
// CHECK: _0 = Eq(
pub fn signed(x: i8) -> bool {
    (x & 0x60) == 1
}

// CHECK-LABEL: fn folded_and(
// CHECK: _0 = const false;
pub fn folded_and(x: u64) -> bool {
    x & (0x03 << 32) == (1 << 34)
}

// CHECK-LABEL: fn folded_possible(
// CHECK: _0 = Eq(
pub fn folded_possible(x: u128) -> bool {
    x | (1 << 127) == (1 << 127)
}

// CHECK-LABEL: fn runtime_shift(
// CHECK: _0 = Eq(
pub fn runtime_shift(x: u32, n: u32) -> bool {
    x | (1 << n) == 16
}
