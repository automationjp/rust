//@ test-mir-pass: GVN

// CHECK-LABEL: fn same_lt(
// CHECK: _0 = const false;
pub fn same_lt(x: usize) -> bool {
    let end = x;
    x < end
}

// CHECK-LABEL: fn same_gt(
// CHECK: _0 = const false;
pub fn same_gt(x: i128) -> bool {
    x > x
}

// CHECK-LABEL: fn same_le(
// CHECK: _0 = const true;
pub fn same_le(x: i32) -> bool {
    x <= x
}

// CHECK-LABEL: fn same_ge(
// CHECK: _0 = const true;
pub fn same_ge(x: u16) -> bool {
    x >= x
}

// CHECK-LABEL: fn different(
// CHECK: _0 = Lt(copy _1, copy _2);
pub fn different(x: usize, y: usize) -> bool {
    x < y
}

// CHECK-LABEL: fn float(
// CHECK: _0 = Le(copy _1, copy _1);
pub fn float(x: f64) -> bool {
    x <= x
}

// CHECK-LABEL: fn pointer(
// CHECK: _0 = Ge(copy _1, copy _1);
pub fn pointer(x: *const u8) -> bool {
    x >= x
}
