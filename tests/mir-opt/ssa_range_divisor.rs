//@ test-mir-pass: SsaRangePropagation
//@ compile-flags: -Coverflow-checks=off

// CHECK-LABEL: fn histogram(
// CHECK: = Rem(
// CHECK: [[OK:_[0-9]+]] = const true;
// CHECK: assert(move [[OK]],
pub fn histogram(i: usize, width: usize, bins: &[u32; 16]) -> u32 {
    bins[i % ((width & 15) + 1)]
}

// CHECK-LABEL: fn short_histogram(
// CHECK: = Rem(
// CHECK: [[OK:_[0-9]+]] = Lt({{.*}}, const 15_usize);
// CHECK: assert(move [[OK]],
pub fn short_histogram(i: usize, width: usize, bins: &[u32; 15]) -> u32 {
    bins[i % ((width & 15) + 1)]
}

// CHECK-LABEL: fn quotient(
// CHECK: = Div(
// CHECK: [[OK:_[0-9]+]] = const true;
// CHECK: switchInt({{(copy|move)}} [[OK]])
pub fn quotient(x: u8, y: u8) -> bool {
    if (x & 63) / ((y & 7) + 8) < 8 { true } else { x == 1 }
}

// CHECK-LABEL: fn quotient_edge(
// CHECK: = Div(
// CHECK: [[OK:_[0-9]+]] = Lt(
// CHECK: switchInt({{(copy|move)}} [[OK]])
pub fn quotient_edge(x: u8, y: u8) -> bool {
    if (x & 63) / ((y & 7) + 8) < 7 { true } else { x == 1 }
}

// On the success edge the divisor is in 1..=15. The zero check must
// still panic even when the subsequent comparison is provably true.
// CHECK-LABEL: fn maybe_zero(
// CHECK: [[ZERO:_[0-9]+]] = Eq(copy [[D:_[0-9]+]], const 0_u8);
// CHECK: assert(!move [[ZERO]],
// CHECK: = Rem({{.*}}, move [[D]]);
// CHECK: [[OK:_[0-9]+]] = const true;
// CHECK: switchInt({{(copy|move)}} [[OK]])
pub fn maybe_zero(x: u8, y: u8) -> bool {
    if x % (y & 15) < 15 { true } else { x == 1 }
}

// 14 % 15 is 14, so the stricter comparison cannot fold.
// CHECK-LABEL: fn maybe_zero_edge(
// CHECK: [[ZERO2:_[0-9]+]] = Eq(copy [[D2:_[0-9]+]], const 0_u8);
// CHECK: assert(!move [[ZERO2]],
// CHECK: = Rem({{.*}}, move [[D2]]);
// CHECK: [[EDGE:_[0-9]+]] = Lt({{.*}}, const 14_u8);
// CHECK: switchInt({{(copy|move)}} [[EDGE]])
pub fn maybe_zero_edge(x: u8, y: u8) -> bool {
    if x % (y & 15) < 14 { true } else { x == 1 }
}
