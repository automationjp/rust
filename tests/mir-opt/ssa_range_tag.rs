//@ test-mir-pass: SsaRangePropagation
//@ compile-flags: -Coverflow-checks=off

// CHECK-LABEL: fn add_tag(
// CHECK: = BitOr(
// CHECK: [[TAG:_[0-9]+]] = const true;
// CHECK: switchInt({{(copy|move)}} [[TAG]])
pub fn add_tag(x: u8) -> bool {
    if ((x & 7) | 8) < 16 { true } else { x == 0 }
}

// CHECK-LABEL: fn clear_tag(
// CHECK: = BitXor(
// CHECK: [[CLEAR:_[0-9]+]] = const true;
// CHECK: switchInt({{(copy|move)}} [[CLEAR]])
pub fn clear_tag(x: u8) -> bool {
    if (128 ^ ((x & 15) + 128)) <= 15 { true } else { x == 1 }
}

// CHECK-LABEL: fn inside_or(
// CHECK: = BitOr(
// CHECK: [[OR:_[0-9]+]] = Lt(
// CHECK: switchInt({{(copy|move)}} [[OR]])
pub fn inside_or(x: u8) -> bool {
    // The endpoints map to 4 and 4, but 3 maps to 7.
    if ((x % 5) | 4) < 5 { true } else { x == 2 }
}

// CHECK-LABEL: fn inside_xor(
// CHECK: = BitXor(
// CHECK: [[XOR:_[0-9]+]] = Ge(
// CHECK: switchInt({{(copy|move)}} [[XOR]])
pub fn inside_xor(x: u8) -> bool {
    // Endpoints map to 2 and 6, but 2 maps to zero.
    if ((x % 5) ^ 2) >= 2 { true } else { x == 3 }
}
