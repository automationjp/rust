//@ test-mir-pass: Inline

#[inline(never)]
pub fn opaque(x: u32) -> u32 {
    x
}

#[inline]
pub fn leaf(x: u32) -> u32 {
    x ^ 42
}

#[inline]
pub fn one_call(x: u32) -> u32 {
    opaque(leaf(x))
}

#[inline]
pub fn many_calls(x: u32) -> u32 {
    opaque(opaque(opaque(opaque(opaque(opaque(x))))))
}

#[inline]
pub fn wide(x: u32) -> u32 {
    match x {
        0 => 10,
        1 => 11,
        2 => 12,
        3 => 13,
        4 => 14,
        _ => 15,
    }
}

// CHECK-LABEL: fn simple(
// CHECK: (inlined one_call)
// CHECK: (inlined leaf)
// CHECK: BitXor(
// CHECK: = opaque(
pub fn simple(x: u32) -> u32 {
    one_call(x)
}

// CHECK-LABEL: fn costly(
// CHECK: = many_calls(
pub fn costly(x: u32) -> u32 {
    many_calls(x)
}

// CHECK-LABEL: fn branch(
// CHECK: (inlined wide)
// CHECK: switchInt(
// CHECK: _0 = const 15_u32;
// CHECK: _0 = const 10_u32;
pub fn branch(x: u32) -> u32 {
    wide(x)
}
