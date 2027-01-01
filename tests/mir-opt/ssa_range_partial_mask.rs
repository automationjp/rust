//@ test-mir-pass: SsaRangePropagation
//@ compile-flags: -Coverflow-checks=off

// CHECK-LABEL: fn lookup(
// CHECK: = BitAnd(
// CHECK: = BitAnd(
// CHECK: [[OK:_[0-9]+]] = const true;
// CHECK: assert(move [[OK]],
pub fn lookup(x: usize, mask: usize, table: &[u8; 16]) -> u8 {
    table[x & (mask & 15)]
}

// CHECK-LABEL: fn lookup_reverse(
// CHECK: = BitAnd(
// CHECK: = BitAnd(
// CHECK: [[REV:_[0-9]+]] = const true;
// CHECK: assert(move [[REV]],
pub fn lookup_reverse(x: usize, mask: usize, table: &[u8; 16]) -> u8 {
    table[(mask & 15) & x]
}

// CHECK-LABEL: fn tag(
// CHECK: = BitOr(
// CHECK: [[TAG:_[0-9]+]] = const true;
// CHECK: switchInt({{(copy|move)}} [[TAG]])
pub fn tag(x: u8, y: u8) -> bool {
    if (x | ((y & 7) + 128)) >= 128 { true } else { y == 19 }
}

// CHECK-LABEL: fn xor_not_bounded(
// CHECK: = BitXor(
// CHECK: [[CHECKED:_[0-9]+]] = Lt(
// CHECK: assert(move [[CHECKED]],
pub fn xor_not_bounded(x: usize, mask: usize, table: &[u8; 16]) -> u8 {
    table[x ^ (mask & 15)]
}
