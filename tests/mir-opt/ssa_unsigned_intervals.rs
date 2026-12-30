//@ compile-flags: -Zmir-opt-level=0 -Zmir-enable-passes=+GVN,+SsaRangePropagation

// CHECK-LABEL: fn upper(
// CHECK: _0 = const true;
pub fn upper(x: u32) -> bool {
    if x <= 30 { x < 31 } else { false }
}

// CHECK-LABEL: fn lower(
// CHECK: _0 = const true;
pub fn lower(x: u8) -> bool {
    if 4 < x { x != 3 } else { false }
}

// CHECK-LABEL: fn fallback(
// CHECK: _0 = const true;
pub fn fallback(len: usize) -> bool {
    if len < 8 { false } else { 6 < len }
}

// CHECK-LABEL: fn both_edges(
// CHECK: _0 = const false;
// CHECK: _0 = const false;
pub fn both_edges(x: u8) -> bool {
    if x < 4 { x > 3 } else { x < 2 }
}

// CHECK-LABEL: fn high_bit(
// CHECK: _0 = const true;
pub fn high_bit(x: u128) -> bool {
    if x >= 1 << 127 { x > 1 } else { false }
}

// CHECK-LABEL: fn partial(
// CHECK: _0 = Gt(copy _1, const 6_u128);
pub fn partial(x: u128) -> bool {
    if 1 < x { x > 6 } else { false }
}

// CHECK-LABEL: fn signed(
// CHECK: _0 = Lt(copy _1, const 31_i32);
pub fn signed(x: i32) -> bool {
    if x <= 30 { x < 31 } else { false }
}

// CHECK-LABEL: fn join(
// CHECK: _0 = Gt(copy _1, const 20_u32);
pub fn join(x: u32, flag: bool) -> bool {
    if flag || x >= 40 { x > 20 } else { false }
}

// CHECK-LABEL: fn different_local(
// CHECK: _0 = Gt(copy _2, const 20_u32);
pub fn different_local(x: u32, y: u32) -> bool {
    if x >= 40 { y > 20 } else { false }
}

// CHECK-LABEL: fn disjoint(
// CHECK: _0 = const true;
pub fn disjoint(x: u8, y: u8) -> bool {
    if x >= 4 || y < 4 { false } else { x < y }
}

// CHECK-LABEL: fn nested(
// CHECK: _0 = const true;
pub fn nested(x: u16) -> bool {
    if x >= 8 && x < 16 { x > 4 } else { false }
}

// CHECK-LABEL: fn point(
// CHECK: _0 = const 13_u32;
pub fn point(x: u32) -> u32 {
    if x >= 13 && x <= 13 { x } else { 1 }
}

// CHECK-LABEL: fn separated(
// CHECK: _0 = const true;
pub fn separated(x: u64, y: u64) -> bool {
    if x < 10 && y > 10 { x != y } else { false }
}

// CHECK-LABEL: fn touching(
// CHECK: _0 = const true;
pub fn touching(x: u32, y: u32) -> bool {
    if x <= 4 && y >= 4 { x <= y } else { false }
}

// CHECK-LABEL: fn overlap(
// CHECK: _0 = Lt(copy _1, copy _2);
pub fn overlap(x: u32, y: u32) -> bool {
    if x <= 4 && y >= 4 { x < y } else { false }
}

// CHECK-LABEL: fn signed_pair(
// CHECK: _0 = Lt(copy _1, copy _2);
pub fn signed_pair(x: i32, y: i32) -> bool {
    if x < 4 && y >= 4 { x < y } else { false }
}
