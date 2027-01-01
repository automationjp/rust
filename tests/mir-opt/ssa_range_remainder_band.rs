//@ test-mir-pass: SsaRangePropagation
//@ compile-flags: -Coverflow-checks=off

// All possible quotients are 3. The remainders span 3..=9.
// CHECK-LABEL: fn band(
// CHECK: = Rem(
// CHECK: [[OK:_[0-9]+]] = const true;
// CHECK: assert(move [[OK]],
pub fn band(x: usize, y: usize, table: &[u32; 10]) -> u32 {
    table[((x & 3) + 36) % ((y & 1) + 10)]
}

// CHECK-LABEL: fn lower_bound(
// CHECK: = Rem(
// CHECK: [[POS:_[0-9]+]] = const true;
// CHECK: switchInt({{(copy|move)}} [[POS]])
pub fn lower_bound(x: u8, y: u8) -> bool {
    if ((x & 3) + 36) % ((y & 1) + 10) >= 3 { true } else { x == 17 }
}

// At 40 % 10 the remainder returns to zero.
// CHECK-LABEL: fn crosses_multiple(
// CHECK: = Rem(
// CHECK: [[LOW:_[0-9]+]] = Ge(
// CHECK: switchInt({{(copy|move)}} [[LOW]])
pub fn crosses_multiple(x: u8, y: u8) -> bool {
    if ((x & 3) + 37) % ((y & 1) + 10) >= 3 { true } else { x == 17 }
}
