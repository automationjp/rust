//@ test-mir-pass: GVN
//@ compile-flags: -Coverflow-checks=yes

// CHECK-LABEL: fn quotient(
// CHECK: _0 = const 0_u32;
pub fn quotient(x: u32, y: u32) -> u32 {
    (x & 15) / (y | 16)
}

// CHECK-LABEL: fn residue(
// CHECK: [[NUM:_[0-9]+]] = Rem(copy _1, const 17_u32);
// CHECK: _0 = copy [[NUM]];
pub fn residue(x: u32, y: u32) -> u32 {
    (x % 17) % (y | 17)
}

// CHECK-LABEL: fn disjoint(
// CHECK: _0 = const true;
pub fn disjoint(x: u8, y: u16) -> bool {
    (x as u16) != (y | 256)
}

// CHECK-LABEL: fn shifted(
// CHECK: _0 = const true;
pub fn shifted(x: u128, y: u128) -> bool {
    (128 | y) > (x >> 121u8)
}

// CHECK-LABEL: fn touching(
// CHECK: assert(!const false, "attempt to compute
pub fn touching(x: u8, y: u8) -> u8 {
    (y | 15) - (x & 15)
}

// CHECK-LABEL: fn equal_divisor(
// CHECK: _0 = Div(
pub fn equal_divisor(x: u32, y: u32) -> u32 {
    (x & 16) / (y | 16)
}

// CHECK-LABEL: fn overlapping(
// CHECK: _0 = Rem(
pub fn overlapping(x: u32, y: u32) -> u32 {
    (x & 31) % (y | 16)
}

// CHECK-LABEL: fn unknown(
// CHECK: assert(
// CHECK: _0 = Div(
pub fn unknown(x: u32, y: u32, z: u32) -> u32 {
    (x & 15) / (y | z)
}

// CHECK-LABEL: fn signed(
// CHECK: _0 = Lt(
pub fn signed(x: i32, y: i32) -> bool {
    (x & 15) < (y | 16)
}
