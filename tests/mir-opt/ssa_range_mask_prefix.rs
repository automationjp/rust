//@ test-mir-pass: SsaRangePropagation
//@ compile-flags: -Coverflow-checks=off

// CHECK-LABEL: fn keep_prefix(
// CHECK: = BitAnd(
// CHECK: [[KNOWN:_[0-9]+]] = const true;
// CHECK: switchInt({{(copy|move)}} [[KNOWN]])
pub fn keep_prefix(x: u8) -> bool {
    if (((x & 7) + 32) & 35) >= 32 { true } else { x == 4 }
}

// CHECK-LABEL: fn clear_prefix(
// CHECK: = BitAnd(
// CHECK: [[LOW:_[0-9]+]] = const true;
// CHECK: switchInt({{(copy|move)}} [[LOW]])
pub fn clear_prefix(x: u8) -> bool {
    if (15 & ((x % 5) + 32)) < 5 { true } else { x == 7 }
}

// CHECK-LABEL: fn crosses_bit(
// CHECK: = BitAnd(
// CHECK: [[DYNAMIC:_[0-9]+]] = Lt(
// CHECK: switchInt({{(copy|move)}} [[DYNAMIC]])
pub fn crosses_bit(x: u8) -> bool {
    // Both endpoints map to zero, but the interior contains 2 and 3.
    if ((x % 5) & 3) < 2 { true } else { x == 9 }
}
