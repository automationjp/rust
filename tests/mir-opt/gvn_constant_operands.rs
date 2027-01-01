//@ test-mir-pass: GVN

// A constant operand can be rewritten first while simplifying the operand,
// then while simplifying the assignment that owns it.
// CHECK-LABEL: fn forwarded(
// CHECK: = const 37_u32;
// CHECK: _0 = const 37_u32;
pub fn forwarded() -> u32 {
    let x = 37;
    x
}

// Reuse the RHS box even when the original operand was a place.
// CHECK-LABEL: fn from_place(
// CHECK: = const 0_u8;
// CHECK: _0 = const 0_u8;
pub fn from_place(x: u8) -> u8 {
    let y = x ^ x;
    y
}

// Keep constants in different fields independent.
// CHECK-LABEL: fn pair(
// CHECK: _0 = (const 17_u32, copy _1, const 29_u32);
pub fn pair(x: u32) -> (u32, u32, u32) {
    let a = 17;
    let b = 29;
    (a, x, b)
}
