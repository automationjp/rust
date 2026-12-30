//@ compile-flags: -Zmir-opt-level=0 -Zmir-enable-passes=+GVN,+SsaRangePropagation

// CHECK-LABEL: fn identity(
// CHECK: _0 = copy _1;
pub fn identity(x: u32) -> u32 {
    if x < 10 { x % 10 } else { 1 }
}

// CHECK-LABEL: fn same_mask(
// CHECK: _0 = copy _1;
pub fn same_mask(x: u32) -> u32 {
    if x < 128 { x & 127 } else { 1 }
}

// CHECK-LABEL: fn sparse(
// CHECK: _0 = BitAnd(copy _1, const 126_u32);
pub fn sparse(x: u32) -> u32 {
    if x < 128 { x & 126 } else { 1 }
}

// CHECK-LABEL: fn signed(
// CHECK: _0 = Rem(copy _1, const 10_i32);
pub fn signed(x: i32) -> i32 {
    if x < 10 { x % 10 } else { 1 }
}

// CHECK-LABEL: fn boundary(
// CHECK: _0 = Rem(copy _1, const 10_u32);
pub fn boundary(x: u32) -> u32 {
    if x <= 10 { x % 10 } else { 1 }
}

// CHECK-LABEL: fn mixed_width(
// CHECK: _0 = BitXor(const 1_u32, const 1_u32);
pub fn mixed_width(x: u32) -> u32 {
    if x >= 512 && x < 1024 { (x >> 9i8) ^ 1 } else { 12 }
}

// CHECK-LABEL: fn signed_shift(
// CHECK: _0 = BitXor(move
pub fn signed_shift(x: i32) -> i32 {
    if x < 512 { (x >> 9i8) ^ 1 } else { 12 }
}

// CHECK-LABEL: fn too_far(
// CHECK: _0 = BitXor(move
#[allow(arithmetic_overflow)]
pub fn too_far(x: u8) -> u8 {
    if x < 16 { (x >> 8u16) ^ 1 } else { 12 }
}

// CHECK-LABEL: fn negative(
// CHECK: _0 = BitXor(move
#[allow(arithmetic_overflow)]
pub fn negative(x: u8) -> u8 {
    if x < 16 { (x >> -8i8) ^ 1 } else { 12 }
}
