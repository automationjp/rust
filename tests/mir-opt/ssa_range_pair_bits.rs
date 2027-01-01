//@ test-mir-pass: SsaRangePropagation
//@ compile-flags: -Coverflow-checks=off

// CHECK-LABEL: fn packed(
// CHECK: = BitOr(
// CHECK: [[OK:_[0-9]+]] = const true;
// CHECK: assert(move [[OK]],
pub fn packed(i: usize, j: usize, bins: &[u32; 64]) -> u32 {
    bins[((i & 7) << 3) | (j & 7)]
}

// CHECK-LABEL: fn short_packed(
// CHECK: = BitOr(
// CHECK: [[SMALL:_[0-9]+]] = Lt({{.*}}, const 63_usize);
// CHECK: assert(move [[SMALL]],
pub fn short_packed(i: usize, j: usize, bins: &[u32; 63]) -> u32 {
    bins[((i & 7) << 3) | (j & 7)]
}

// CHECK-LABEL: fn shared_tag(
// CHECK: = BitAnd(
// CHECK: [[TAG:_[0-9]+]] = const true;
// CHECK: switchInt({{(copy|move)}} [[TAG]])
pub fn shared_tag(x: u8, y: u8) -> bool {
    if (((x & 7) + 64) & ((y & 15) + 64)) >= 64 { true } else { y == 1 }
}

// CHECK-LABEL: fn differing_tag(
// CHECK: = BitXor(
// CHECK: [[TAGX:_[0-9]+]] = const true;
// CHECK: switchInt({{(copy|move)}} [[TAGX]])
pub fn differing_tag(x: u8, y: u8) -> bool {
    if (((x & 7) + 64) ^ ((y & 15) + 32)) >= 96 { true } else { y == 1 }
}

// The endpoints of the two intervals agree but the interior XOR can reach 7.
// CHECK-LABEL: fn interior(
// CHECK: = BitXor(
// CHECK: [[INNER:_[0-9]+]] = Lt(
// CHECK: switchInt({{(copy|move)}} [[INNER]])
pub fn interior(x: u8, y: u8) -> bool {
    if ((x % 5) ^ (y % 5)) < 5 { true } else { x == 1 }
}
