//@ test-mir-pass: GVN
//@ compile-flags: -Coverflow-checks=yes

// CHECK-LABEL: fn bounded_add(
// CHECK: assert(!const false, "attempt to compute `{} + {}`
pub fn bounded_add(x: u16) -> u16 {
    (x & 255) + 65280
}

// CHECK-LABEL: fn bounded_mul(
// CHECK: assert(!const false, "attempt to compute `{} * {}`
pub fn bounded_mul(x: u8) -> u16 {
    (x as u16) * 257
}

// CHECK-LABEL: fn bounded_pair(
// CHECK: assert(!const false, "attempt to compute `{} * {}`
pub fn bounded_pair(x: u8, y: u16) -> u32 {
    x as u32 * y as u32
}

// CHECK-LABEL: fn high_bits(
// CHECK: assert(!const false, "attempt to compute `{} + {}`
pub fn high_bits(x: u128) -> u128 {
    (x >> 1) + (1 << 127)
}

// CHECK-LABEL: fn scale(
// CHECK: assert(!const false, "attempt to compute `{} * {}`
pub fn scale(x: u64) -> u64 {
    (x / 10) * 10
}

// CHECK-LABEL: fn bounded_sub(
// CHECK: assert(!const false, "attempt to compute `{} - {}`
pub fn bounded_sub(x: u32) -> u32 {
    x - (x & 255)
}

// CHECK-LABEL: fn reverse_offset(
// CHECK: assert(!const false, "attempt to compute `{} - {}`
pub fn reverse_offset(x: u32) -> u32 {
    99 - (x % 100)
}

// CHECK-LABEL: fn too_large(
// CHECK: assert(!move (
pub fn too_large(x: u16) -> u16 {
    (x & 255) + 65281
}

// CHECK-LABEL: fn too_wide(
// CHECK: assert(!move (
pub fn too_wide(x: u8) -> u16 {
    (x as u16) * 258
}

// CHECK-LABEL: fn can_exceed(
// CHECK: assert(!move (
pub fn can_exceed(x: u128) -> u128 {
    (x >> 1) + 170141183460469231731687303715884105729
}

// CHECK-LABEL: fn underflow(
// CHECK: assert(!move (
pub fn underflow(x: u32) -> u32 {
    (x & 255) - x
}

// CHECK-LABEL: fn signed(
// CHECK: assert(!move (
pub fn signed(x: i16) -> i16 {
    (x & 255) * 257
}
