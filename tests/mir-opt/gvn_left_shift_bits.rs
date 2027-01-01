//@ test-mir-pass: GVN
//@ compile-flags: -Coverflow-checks=yes

// A left shift always clears low bits, even when high bits wrap out.
// CHECK-LABEL: fn low(
// CHECK: _0 = const 0_u8;
pub fn low(x: u8) -> u8 {
    (x << 4u16) & 15
}

// CHECK-LABEL: fn high(
// CHECK: [[V:_[0-9]+]] = Shl(
// CHECK: _0 = copy [[V]];
pub fn high(x: u128) -> u128 {
    (x << 127u8) & (1 << 127)
}

// CHECK-LABEL: fn odd(
// CHECK: _0 = const false;
pub fn odd(x: u32) -> bool {
    (x << 1i16) == 3
}

// The maximum result of a four-bit shift on u8 is 240.
// CHECK-LABEL: fn safe_add(
// CHECK: assert(!const false, "attempt to compute
pub fn safe_add(x: u8) -> u8 {
    (x << 4) + 15
}

// CHECK-LABEL: fn keep_call(
// CHECK: copy _1() ->
// CHECK: _0 = const 0_u16;
pub fn keep_call(f: fn() -> u16) -> u16 {
    (f() << 8) & 255
}

// CHECK-LABEL: fn can_overflow(
// CHECK: assert(!move (
pub fn can_overflow(x: u8) -> u8 {
    (x << 4) + 16
}

// CHECK-LABEL: fn possible(
// CHECK: _0 = Eq(
pub fn possible(x: u8) -> bool {
    (x << 4) == 240
}

// CHECK-LABEL: fn partial(
// CHECK: _0 = BitAnd(
pub fn partial(x: u8) -> u8 {
    (x << 4) & 31
}

// CHECK-LABEL: fn variable(
// CHECK: _0 = BitAnd(
pub fn variable(x: u8, n: u16) -> u8 {
    (x << n) & 15
}

// CHECK-LABEL: fn oversized(
// CHECK: assert(
// CHECK: _0 = BitAnd(
#[allow(arithmetic_overflow)]
pub fn oversized(x: u8) -> u8 {
    (x << 8u32) & 15
}

// CHECK-LABEL: fn signed(
// CHECK: _0 = BitAnd(
pub fn signed(x: i8) -> i8 {
    (x << 4) & 15
}
