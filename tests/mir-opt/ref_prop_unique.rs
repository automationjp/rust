//@ test-mir-pass: ReferencePropagation

// Shared references do not need the uniqueness set.
// CHECK-LABEL: fn shared(
// CHECK: _0 = copy (*_1);
pub fn shared(x: &u32) -> u32 {
    let r = &*x;
    *r
}

// Both reborrows must use the same copy-class information.
// CHECK-LABEL: fn two_mutable(
// CHECK: (*_1) = const 1_u32;
// CHECK: (*_2) = const 2_u32;
pub fn two_mutable(x: &mut u32, y: &mut u32) {
    let a = &mut *x;
    let b = &mut *y;
    *a = 1;
    *b = 2;
}

// Keep a reference for the value that escapes.
// CHECK-LABEL: fn escapes(
// CHECK: (*_1) = const 4_u32;
// CHECK: _0 = &mut (*_1);
pub fn escapes(x: &mut u32) -> &mut u32 {
    let a = &mut *x;
    *a = 4;
    a
}
