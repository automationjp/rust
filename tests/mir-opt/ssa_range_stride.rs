//@ test-mir-pass: SsaRangePropagation
//@ compile-flags: -Coverflow-checks=off

// CHECK-LABEL: fn stride(
// CHECK: = Mul(
// CHECK: [[STRIDE:_[0-9]+]] = const true;
// CHECK: switchInt({{(copy|move)}} [[STRIDE]])
pub fn stride(x: u8) -> bool {
    if ((x & 31) * 4) < 125 { true } else { x == 0 }
}

// CHECK-LABEL: fn shifted(
// CHECK: = Shl(
// CHECK: [[SHIFTED:_[0-9]+]] = const true;
// CHECK: switchInt({{(copy|move)}} [[SHIFTED]])
pub fn shifted(x: u8) -> bool {
    if ((x & 15) << 4u32) <= 240 { true } else { x == 1 }
}

// CHECK-LABEL: fn wrap(
// CHECK: = Mul(
// CHECK: [[WRAP:_[0-9]+]] = Lt(
// CHECK: switchInt({{(copy|move)}} [[WRAP]])
pub fn wrap(x: u8) -> bool {
    if (9 * (x & 31)) < 24 { true } else { x == 2 }
}

// CHECK-LABEL: fn one_past(
// CHECK: = Shl(
// CHECK: [[ONE_PAST:_[0-9]+]] = Le(
// CHECK: switchInt({{(copy|move)}} [[ONE_PAST]])
pub fn one_past(x: u8) -> bool {
    if ((x & 31) << 4) <= 128 { true } else { x == 3 }
}
