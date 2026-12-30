//@ test-mir-pass: GVN

// CHECK-LABEL: fn at_most_mask(
// CHECK: _0 = const true;
pub fn at_most_mask(x: u32) -> bool {
    (x & 255) <= 255
}

// CHECK-LABEL: fn above_mask(
// CHECK: _0 = const false;
pub fn above_mask(x: usize) -> bool {
    (255 & x) > 255
}

// CHECK-LABEL: fn below_limit(
// CHECK: _0 = const true;
pub fn below_limit(x: usize) -> bool {
    (x & 255) < 256
}

// CHECK-LABEL: fn at_least_limit(
// CHECK: _0 = const false;
pub fn at_least_limit(x: u128) -> bool {
    (x & 0x111) >= 0x112
}

// CHECK-LABEL: fn reversed(
// CHECK: _0 = const true;
pub fn reversed(x: u16) -> bool {
    0xff >= (x & 0xf1)
}

// CHECK-LABEL: fn can_equal(
// CHECK: _0 = Lt(
pub fn can_equal(x: u32) -> bool {
    (x & 255) < 255
}

// CHECK-LABEL: fn can_exceed(
// CHECK: _0 = Le(
pub fn can_exceed(x: u32) -> bool {
    (x & 255) <= 254
}

// CHECK-LABEL: fn dynamic_mask(
// CHECK: _0 = Le(
pub fn dynamic_mask(x: u32, mask: u32) -> bool {
    (x & mask) <= 255
}

// CHECK-LABEL: fn signed_mask(
// CHECK: _0 = Le(
pub fn signed_mask(x: i32) -> bool {
    (x & 255) <= 255
}

// CHECK-LABEL: fn or_mask(
// CHECK: _0 = Le(
pub fn or_mask(x: u32) -> bool {
    (x | 255) <= 255
}
