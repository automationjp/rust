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
