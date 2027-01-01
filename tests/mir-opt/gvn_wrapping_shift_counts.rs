//@ test-mir-pass: GVN
//@ compile-flags: -Coverflow-checks=no

// With checks off, a shift by -1 wraps to 127. The top bit of the
// result still depends on the low bit of the input.
// CHECK-LABEL: fn minus_one(
// CHECK: Shl(copy _1, const -1_i8);
// CHECK: _0 = Eq(
#[allow(arithmetic_overflow)]
pub fn minus_one(x: u128) -> bool {
    (x << -1i8) == (1 << 127)
}

// The raw bits of i8::MIN represent 128, exactly the left operand's width.
// CHECK-LABEL: fn minus_width(
// CHECK: Shl(copy _1, const i8::MIN);
// CHECK: _0 = Eq(
#[allow(arithmetic_overflow)]
pub fn minus_width(x: u128) -> bool {
    (x << -128i8) == 1
}

// CHECK-LABEL: fn full_width(
// CHECK: Shl(copy _1, const 128_u16);
// CHECK: _0 = BitAnd(
#[allow(arithmetic_overflow)]
pub fn full_width(x: u128) -> u128 {
    (x << 128u16) & 1
}

// The largest in-range count does clear the low bit.
// CHECK-LABEL: fn last_valid(
// CHECK: _0 = const 0_u128;
pub fn last_valid(x: u128) -> u128 {
    (x << 127i8) & 1
}

// Use the target's width even when the compiler runs on a wider host.
// CHECK-LABEL: fn word_width(
// CHECK: _0 = BitAnd(
#[allow(arithmetic_overflow)]
pub fn word_width(x: usize) -> usize {
    (x << (usize::BITS as u8)) & 1
}

// CHECK-LABEL: fn word_last(
// CHECK: _0 = const 0_usize;
pub fn word_last(x: usize) -> usize {
    (x << (usize::BITS - 1)) & 1
}
