//@ test-mir-pass: GVN

// CHECK-LABEL: fn narrow(
// CHECK: _0 = copy _1 as *const u8 (PtrToPtr);
pub fn narrow(x: *const [u8]) -> *const u8 {
    x as *const u8
}

// CHECK-LABEL: fn keep_ref(
// CHECK: _0 = copy (_1.1: &u32);
pub fn keep_ref(x: (u8, &u32)) -> &u32 {
    x.1
}

// CHECK-LABEL: fn keep_fn(
// CHECK: _0 = copy (_1.1: fn() -> u16);
pub fn keep_fn(x: (u8, fn() -> u16)) -> fn() -> u16 {
    x.1
}

// CHECK-LABEL: fn wide_ref(
// CHECK: _0 = copy (_1.0: &[u8]);
pub fn wide_ref(x: (&[u8], u32)) -> &[u8] {
    x.0
}

// CHECK-LABEL: fn project_raw(
// CHECK: _0 = copy (_1.1: *const u8);
pub fn project_raw(x: (u32, *const u8)) -> *const u8 {
    x.1
}

// CHECK-LABEL: fn possible(
// CHECK: _0 = const 5_u16;
pub fn possible() -> u16 {
    let p = &(3u16, 5u16);
    p.1
}

// CHECK-LABEL: fn still_unit(
// CHECK: _0 = const ();
pub fn still_unit(x: (*const u8, ())) {
    x.1
}
