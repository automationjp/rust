//@ test-mir-pass: GVN

// CHECK-LABEL: fn pair(
// CHECK: _0 = const (3_u16, 9_u16);
pub fn pair() -> (u16, u16) {
    (3, 9)
}

// CHECK-LABEL: fn repeated(
// CHECK: _0 = const (5_u16, 5_u16);
pub fn repeated() -> (u16, u16) {
    let x: u16 = 5;
    (x, x)
}

// CHECK-LABEL: fn with_units(
// CHECK: _0 = const ((), 11_u8, (), 23_u8);
pub fn with_units() -> ((), u8, (), u8) {
    ((), 11, (), 23)
}

// CHECK-LABEL: fn nested(
// CHECK: _0 = const ((), (2_u8, 7_u8));
pub fn nested() -> ((), (u8, u8)) {
    ((), (2, 7))
}

// CHECK-LABEL: fn partial(
// CHECK: _0 = (const 3_u16, copy _1);
pub fn partial(x: u16) -> (u16, u16) {
    (3, x)
}

// CHECK-LABEL: fn project(
// CHECK: _0 = const 3_u16;
pub fn project(x: u16) -> u16 {
    (x, 3).1
}

// CHECK-LABEL: fn variant(
// CHECK: _0 = const {{.*}}Option::<u8>::Some(7_u8);
pub fn variant() -> Option<u8> {
    Some(7)
}
