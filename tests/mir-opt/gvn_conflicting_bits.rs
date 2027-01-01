//@ test-mir-pass: GVN

// The numeric ranges overlap, but bit 4 has conflicting requirements.
// CHECK-LABEL: fn different(
// CHECK: _0 = const false;
pub fn different(x: u8, y: u8) -> bool {
    (x & 0xa0) == (y | 0x10)
}

// CHECK-LABEL: fn reverse(
// CHECK: _0 = const true;
pub fn reverse(x: u16, y: u16) -> bool {
    (0x180 | y) != (0xff00 & x)
}

// CHECK-LABEL: fn shifted(
// CHECK: _0 = const false;
pub fn shifted(x: u32, y: u32) -> bool {
    (x << 3) == (y | 4)
}

// CHECK-LABEL: fn checked(
// CHECK: assert({{.*}}by zero
// CHECK: _0 = const true;
pub fn checked(x: u8, y: u8, d: u8) -> bool {
    ((x / d) & 0xa0) != (y | 0x10)
}

// All required bits are possible.
// CHECK-LABEL: fn possible(
// CHECK: _0 = Eq(
pub fn possible(x: u8, y: u8) -> bool {
    (x & 0xa0) == (y | 0x20)
}

// Two ORs may agree even with different sets of required bits.
// CHECK-LABEL: fn both_forced(
// CHECK: _0 = Ne(
pub fn both_forced(x: u8, y: u8) -> bool {
    (x | 0x80) != (y | 0x10)
}

// A remainder's maximum is not a bit mask.
// CHECK-LABEL: fn remainder(
// CHECK: _0 = Eq(
pub fn remainder(x: u8, y: u8) -> bool {
    (x % 161) == (y | 0x10)
}

// CHECK-LABEL: fn unknown_mask(
// CHECK: _0 = Eq(
pub fn unknown_mask(x: u8, y: u8, mask: u8) -> bool {
    (x & mask) == (y | 0x10)
}
