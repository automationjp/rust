//@ test-mir-pass: GVN

// CHECK-LABEL: fn value(
// CHECK: = &_1;
// CHECK: _0 = copy _1;
pub fn value(x: u32) -> u32 {
    let p = &x;
    *p
}

// CHECK-LABEL: fn projected(
// CHECK: = &(_1.1: u16);
// CHECK: _0 = copy (_1.1: u16);
pub fn projected(x: (u8, u16)) -> u16 {
    let p = &x.1;
    *p
}

// CHECK-LABEL: fn constant_local(
// CHECK: = &_1;
// CHECK: _0 = const 37_u32;
pub fn constant_local() -> u32 {
    let x = 37;
    let p = &x;
    *p
}

// CHECK-LABEL: fn distinct(
// CHECK: = &_1;
// CHECK: = &_2;
// CHECK: _0 = Eq(
pub fn distinct(x: u8, y: u8) -> bool {
    &x as *const _ == &y as *const _
}

// CHECK-LABEL: fn via_pointer(
// CHECK: _0 = copy ((*_1).1: u16);
pub fn via_pointer(x: &(u8, u16)) -> u16 {
    let p = &x.1;
    *p
}

// CHECK-LABEL: fn from_constant(
// CHECK: _0 = const 42_u64;
pub fn from_constant() -> u64 {
    let p = &(37u64, 42u64).1;
    *p
}
