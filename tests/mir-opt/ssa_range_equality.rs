//@ compile-flags: -Zmir-opt-level=0 -Zmir-enable-passes=+GVN,+SsaRangePropagation

// CHECK-LABEL: fn equal(
// CHECK: _0 = const 7_u32;
pub fn equal(x: u32) -> u32 {
    if x == 7 { x } else { 42 }
}

// CHECK-LABEL: fn unequal(
// CHECK: _0 = const -7_i32;
pub fn unequal(x: i32) -> i32 {
    if x != -7 { 42 } else { x }
}

// CHECK-LABEL: fn reversed(
// CHECK: _0 = const 77_u64;
pub fn reversed(x: u64) -> u64 {
    if 77 == x { x } else { 3 }
}

// CHECK-LABEL: fn transitive(
// CHECK: = BitXor(const 9_u8, const 2_u8);
pub fn transitive(x: u8, flag: bool) -> u8 {
    if x == 9 {
        if flag { x ^ 2 } else { 3 }
    } else {
        42
    }
}

// CHECK-LABEL: fn join(
// CHECK: _0 = copy _1;
pub fn join(x: u32, extra: bool) -> u32 {
    if extra || x == 7 { x } else { 42 }
}

// CHECK-LABEL: fn dynamic(
// CHECK: _0 = copy _1;
pub fn dynamic(x: u32, other: u32) -> u32 {
    if x == other { x } else { 42 }
}

// CHECK-LABEL: fn opposite(
// CHECK: _0 = copy _1;
pub fn opposite(x: u32) -> u32 {
    if x != 44 { x } else { 42 }
}

// CHECK-LABEL: fn signed_zero(
// CHECK: _0 = copy _1;
pub fn signed_zero(x: f32) -> f32 {
    if x == 0.0 { x } else { 1.0 }
}

// CHECK-LABEL: fn overwritten(
// CHECK: _0 = copy _1;
pub fn overwritten(mut x: u32, change: bool) -> u32 {
    if x == 7 {
        if change {
            x = 21;
        }
        x
    } else {
        42
    }
}

// A length check can make a subsequent indexing condition constant.
// CHECK-LABEL: fn checked_len(
// CHECK: _0 = Lt(const 4_usize, const 10_usize);
pub fn checked_len(len: usize) -> bool {
    if len != 10 {
        return false;
    }
    4 < len
}
