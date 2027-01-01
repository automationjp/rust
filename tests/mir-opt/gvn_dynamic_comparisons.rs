//@ test-mir-pass: GVN

// CHECK-LABEL: fn same_length(
// CHECK: _0 = Eq(
pub fn same_length(x: &[u8], y: &[u8]) -> bool {
    x.len() == y.len()
}

// CHECK-LABEL: fn same_input(
// CHECK: _0 = const true;
pub fn same_input(x: i32) -> bool {
    x == x
}

// CHECK-LABEL: fn repeated(
// CHECK: [[ZERO:_[0-9]+]] = Eq(
// CHECK-NOT: = Eq(
// CHECK: _0 = (copy [[ZERO]], copy [[ZERO]]);
pub fn repeated(x: i32) -> (bool, bool) {
    (x == 0, 0 == x)
}

// CHECK-LABEL: fn signed_limit(
// CHECK: _0 = Gt(
pub fn signed_limit(x: i64) -> bool {
    42 < x
}

// CHECK-LABEL: fn char_arg(
// CHECK: _0 = Ne(
pub fn char_arg(x: char) -> bool {
    'a' != x
}

// CHECK-LABEL: fn known(
// CHECK: _0 = const true;
pub fn known() -> bool {
    let x: i16 = -7;
    x < 1
}

// CHECK-LABEL: fn cast_bound(
// CHECK: _0 = const false;
pub fn cast_bound(x: u8) -> bool {
    (x as usize) > 255
}

// CHECK-LABEL: fn dynamic_limit(
// CHECK: assert({{.*}}divisor of zero
// CHECK: _0 = const true;
pub fn dynamic_limit(x: usize, n: usize) -> bool {
    x % n < n
}

// CHECK-LABEL: fn forced_bit(
// CHECK: _0 = const false;
pub fn forced_bit(x: u16, y: u16) -> bool {
    (x | 1) == (y << 3)
}
