//@ test-mir-pass: GVN

// An OR sets a sparse mask. A subset can be read or set again.
// CHECK-LABEL: fn read(
// CHECK: _0 = const 32_u8;
pub fn read(x: u8) -> u8 {
    (x | 0xa4) & 0x20
}

// CHECK-LABEL: fn set(
// CHECK: [[VALUE:_[0-9]+]] = BitOr(
// CHECK: _0 = copy [[VALUE]];
pub fn set(x: u128) -> u128 {
    0x80 | (x | ((1 << 127) | 0x81))
}

// CHECK-LABEL: fn keep_call(
// CHECK: copy _1() ->
// CHECK: _0 = const 5_u32;
pub fn keep_call(f: fn() -> u32) -> u32 {
    5 & (7 | f())
}

// CHECK-LABEL: fn keep_check(
// CHECK: assert({{.*}}by zero
// CHECK: _0 = const 16_u16;
pub fn keep_check(x: u16, n: u16) -> u16 {
    ((x / n) | 0x90) & 0x10
}

// A single unknown bit prevents either simplification.
// CHECK-LABEL: fn partial_read(
// CHECK: _0 = BitAnd(
pub fn partial_read(x: u8) -> u8 {
    (x | 0xa4) & 0x21
}

// CHECK-LABEL: fn partial_set(
// CHECK: _0 = BitOr(
pub fn partial_set(x: u8) -> u8 {
    (0xa4 | x) | 0x21
}

// CHECK-LABEL: fn dynamic(
// CHECK: _0 = BitAnd(
pub fn dynamic(x: u32, y: u32) -> u32 {
    (x | y) & 0x20
}
