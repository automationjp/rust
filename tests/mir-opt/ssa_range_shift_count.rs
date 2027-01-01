//@ test-mir-pass: SsaRangePropagation
//@ compile-flags: -Coverflow-checks=off

// CHECK-LABEL: fn top_bits(
// CHECK: = Shr(
// CHECK: [[OK:_[0-9]+]] = const true;
// CHECK: assert(move [[OK]],
pub fn top_bits(x: u8, y: u32, table: &[u8; 8]) -> u8 {
    table[(x >> ((y & 1) + 5)) as usize]
}

// CHECK-LABEL: fn scale(
// CHECK: = Shl(
// CHECK: [[MAX:_[0-9]+]] = const true;
// CHECK: switchInt({{(copy|move)}} [[MAX]])
pub fn scale(x: u8, y: u16) -> bool {
    if (x & 7) << (y & 3) <= 56 { true } else { y == 10 }
}

// An excessive count can be masked back to zero.
// CHECK-LABEL: fn oversized(
// CHECK: = Shr(
// CHECK: = Lt(
pub fn oversized(x: u8, y: u32) -> bool {
    if x >> ((y & 1) + 7) < 2 { true } else { y == 9 }
}

// A shift of 1 can discard the top bit of 128.
// CHECK-LABEL: fn discards_bit(
// CHECK: = Shl(
// CHECK: = Ge(
pub fn discards_bit(x: u8, y: u32) -> bool {
    if ((x & 1) | 128) << (y & 1) >= 128 { true } else { y == 9 }
}
