//@ test-mir-pass: GVN

#![allow(unused_comparisons)]

// CHECK-LABEL: fn below_zero(
// CHECK: _0 = const false;
pub fn below_zero(x: usize) -> bool {
    x < 0
}

// CHECK-LABEL: fn zero_above(
// CHECK: _0 = const false;
pub fn zero_above(x: u128) -> bool {
    0 > x
}

// CHECK-LABEL: fn at_least_zero(
// CHECK: _0 = const true;
pub fn at_least_zero(x: u8) -> bool {
    x >= 0
}

// CHECK-LABEL: fn zero_at_most(
// CHECK: _0 = const true;
pub fn zero_at_most(x: u32) -> bool {
    0 <= x
}

// CHECK-LABEL: fn signed(
// CHECK: _0 = Lt(copy _1, const 0_i32);
pub fn signed(x: i32) -> bool {
    x < 0
}

// CHECK-LABEL: fn at_most_zero(
// CHECK: _0 = Le(copy _1, const 0_usize);
pub fn at_most_zero(x: usize) -> bool {
    x <= 0
}

// CHECK-LABEL: fn below_one(
// CHECK: _0 = Lt(copy _1, const 1_u8);
pub fn below_one(x: u8) -> bool {
    x < 1
}
