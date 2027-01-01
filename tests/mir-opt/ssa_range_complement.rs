//@ test-mir-pass: SsaRangePropagation
//@ compile-flags: -Coverflow-checks=off

// CHECK-LABEL: fn invert_tag(
// CHECK: = Not(
// CHECK: [[OK:_[0-9]+]] = const true;
// CHECK: assert(move [[OK]],
pub fn invert_tag(x: u8, table: &[u32; 8]) -> u32 {
    table[(!((x & 7) | 248)) as usize]
}

// CHECK-LABEL: fn short_table(
// CHECK: = Not(
// CHECK: [[SMALL:_[0-9]+]] = Lt(
// CHECK: assert(move [[SMALL]],
pub fn short_table(x: u8, table: &[u32; 7]) -> u32 {
    table[(!((x & 7) | 248)) as usize]
}

// CHECK-LABEL: fn inverted_mask(
// CHECK: = Not(
// CHECK: [[HI:_[0-9]+]] = const true;
// CHECK: switchInt({{(copy|move)}} [[HI]])
pub fn inverted_mask(x: u128) -> bool {
    if !(x & 15) > 31 { true } else { x == 42 }
}
