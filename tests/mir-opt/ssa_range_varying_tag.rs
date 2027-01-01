//@ test-mir-pass: SsaRangePropagation
//@ compile-flags: -Coverflow-checks=off

// CHECK-LABEL: fn overlap_or(
// CHECK: = BitOr(
// CHECK: [[OR:_[0-9]+]] = const true;
// CHECK: switchInt({{(copy|move)}} [[OR]])
pub fn overlap_or(x: u8) -> bool {
    if ((x % 5) | 4) < 8 { true } else { x == 2 }
}

// CHECK-LABEL: fn forced_bits(
// CHECK: = BitOr(
// CHECK: [[TAG:_[0-9]+]] = const true;
// CHECK: switchInt({{(copy|move)}} [[TAG]])
pub fn forced_bits(x: u8) -> bool {
    if (10 | (x & 7)) >= 10 { true } else { x == 2 }
}

// CHECK-LABEL: fn overlap_xor(
// CHECK: = BitXor(
// CHECK: [[XOR:_[0-9]+]] = const true;
// CHECK: switchInt({{(copy|move)}} [[XOR]])
pub fn overlap_xor(x: u8) -> bool {
    if (34 ^ ((x % 5) + 32)) < 8 { true } else { x == 3 }
}

// CHECK-LABEL: fn varying_top_bit(
// CHECK: = BitXor(
// CHECK: [[DYNAMIC:_[0-9]+]] = Ge(
// CHECK: switchInt({{(copy|move)}} [[DYNAMIC]])
pub fn varying_top_bit(x: u8) -> bool {
    if ((x % 129) ^ 128) >= 1 { true } else { x == 3 }
}
