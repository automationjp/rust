//@ test-mir-pass: GVN
//@ compile-flags: -Coverflow-checks=yes

// A dynamic checked operation must keep its runtime overflow test.
// CHECK-LABEL: fn checked_sum(
// CHECK: = AddWithOverflow(
// CHECK: assert(
pub fn checked_sum(x: u32, y: u32) -> u32 {
    x + y
}

// The right operand is unknown, but the subtraction is not commutative.
// CHECK-LABEL: fn checked_difference(
// CHECK: = SubWithOverflow(const 42_u16,
// CHECK: assert(
pub fn checked_difference(x: u16) -> u16 {
    42 - x
}

// A known pair still folds its result and overflow flag.
// CHECK-LABEL: fn known_product(
// CHECK-NOT: = MulWithOverflow(
// CHECK: assert(!const false,
// CHECK: _0 = const 42_u8;
pub fn known_product() -> u8 {
    let x = 6_u8;
    let y = 7_u8;
    x * y
}
