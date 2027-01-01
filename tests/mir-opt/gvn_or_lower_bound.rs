//@ test-mir-pass: GVN
//@ compile-flags: -Coverflow-checks=yes

// CHECK-LABEL: fn high(
// CHECK: _0 = const true;
pub fn high(x: u16) -> bool {
    (x | 0x8100) >= 0x8100
}

// CHECK-LABEL: fn reverse(
// CHECK: _0 = const false;
pub fn reverse(x: u64) -> bool {
    127 >= (128 | x)
}

// CHECK-LABEL: fn wide(
// CHECK: _0 = const false;
pub fn wide(x: u128) -> bool {
    (x | 0x8000_0000_0000_0000_0000_0000_0000_0000) < 17
}

// CHECK-LABEL: fn subtract(
// CHECK: assert(!const false, "attempt to compute
pub fn subtract(x: u8) -> u8 {
    (x | 128) - 128
}

// CHECK-LABEL: fn ratio(
// CHECK: _0 = const 0_u32;
pub fn ratio(x: u32) -> u32 {
    63 / (x | 64)
}

// CHECK-LABEL: fn residue(
// CHECK: _0 = const 63_u32;
pub fn residue(x: u32) -> u32 {
    63 % (64 | x)
}

// CHECK-LABEL: fn equality_possible(
// CHECK: _0 = Gt(
pub fn equality_possible(x: u8) -> bool {
    (x | 128) > 128
}

// CHECK-LABEL: fn one_too_many(
// CHECK: assert(!move (
pub fn one_too_many(x: u8) -> u8 {
    (x | 128) - 129
}

// CHECK-LABEL: fn dividend_can_match(
// CHECK: _0 = Div(
pub fn dividend_can_match(x: u32) -> u32 {
    64 / (x | 64)
}

// CHECK-LABEL: fn dynamic(
// CHECK: assert(
// CHECK: _0 = Rem(
pub fn dynamic(x: u16, y: u16) -> u16 {
    1 % (x | y)
}

// CHECK-LABEL: fn signed(
// CHECK: _0 = Ge(
pub fn signed(x: i16) -> bool {
    (x | 32) >= 32
}
