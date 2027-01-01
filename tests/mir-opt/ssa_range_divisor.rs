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

// CHECK-LABEL: fn maybe_zero(
// CHECK: assert(
// CHECK: = Rem(
// CHECK: [[OK:_[0-9]+]] = Lt(
// CHECK: switchInt({{(copy|move)}} [[OK]])
pub fn maybe_zero(x: u8, y: u8) -> bool {
    if x % (y & 15) < 15 { true } else { x == 1 }
}
