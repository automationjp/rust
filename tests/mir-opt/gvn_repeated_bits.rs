//@ test-mir-pass: GVN

// CHECK-LABEL: fn absorb_mask(
// CHECK: _0 = copy _1;
pub fn absorb_mask(x: u32, y: u32) -> u32 {
    (x & y) | x
}

// CHECK-LABEL: fn absorb_union(
// CHECK: _0 = copy _2;
pub fn absorb_union(x: i64, y: i64) -> i64 {
    y & (x | y)
}

// CHECK-LABEL: fn keep_mask(
// CHECK: [[MASK:_[0-9]+]] = BitAnd(
// CHECK: _0 = copy [[MASK]];
pub fn keep_mask(x: u8, y: u8) -> u8 {
    (x & y) & y
}

// CHECK-LABEL: fn keep_union(
// CHECK: [[UNION:_[0-9]+]] = BitOr(
// CHECK: _0 = copy [[UNION]];
pub fn keep_union(x: bool, y: bool) -> bool {
    x | (y | x)
}

// CHECK-LABEL: fn cancel_xor(
// CHECK: _0 = copy _1;
pub fn cancel_xor(x: u128, y: u128) -> u128 {
    y ^ (x ^ y)
}

// CHECK-LABEL: fn same(
// CHECK: _0 = copy _1;
pub fn same(x: i8) -> i8 {
    x & x
}

// CHECK-LABEL: fn different_value(
// CHECK: = BitAnd(
// CHECK: _0 = BitOr(
pub fn different_value(x: u8, y: u8, z: u8) -> u8 {
    (x & y) | z
}

// CHECK-LABEL: fn different_op(
// CHECK: = BitOr(
// CHECK: _0 = BitXor(
pub fn different_op(x: u8, y: u8) -> u8 {
    (x | y) ^ x
}
