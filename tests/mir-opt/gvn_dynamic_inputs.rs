//@ test-mir-pass: GVN
//@ compile-flags: -Coverflow-checks=off

// Both operands are dynamic. Keep one result available for reuse.
// CHECK-LABEL: fn repeated_sum(
// CHECK: [[SUM:_[0-9]+]] = Add(
// CHECK-NOT: = Add(
// CHECK: _0 = (copy [[SUM]], copy [[SUM]]);
pub fn repeated_sum(x: u32, y: u32) -> (u32, u32) {
    (x + y, x + y)
}

// Identical dynamic operands can still cancel.
// CHECK-LABEL: fn cancel(
// CHECK: _0 = const 0_u16;
pub fn cancel(x: u16) -> u16 {
    x ^ x
}

// A known operand still enables constant folding.
// CHECK-LABEL: fn neutral(
// CHECK: _0 = copy _1;
pub fn neutral(x: u32) -> u32 {
    x | 0
}

// Two dynamic values can have a proven order.
// CHECK-LABEL: fn bounded(
// CHECK: _0 = const true;
pub fn bounded(x: u32, y: u32) -> bool {
    (x & 7) < (y | 8)
}
