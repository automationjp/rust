//@ test-mir-pass: GVN

// CHECK-LABEL: fn rem(
// CHECK: _0 = copy _2;
pub fn rem(x: u8) -> u32 {
    (x as u32) % 256
}

// CHECK-LABEL: fn quo(
// CHECK: _0 = const 0_u32;
pub fn quo(x: u32) -> u32 {
    (x & 0xff) / 256
}

// CHECK-LABEL: fn repeat(
// CHECK: _0 = copy _2;
pub fn repeat(x: u64) -> u64 {
    (x % 10) % 20
}

// CHECK-LABEL: fn keep(
// CHECK: _0 = copy _2;
pub fn keep(x: u8) -> u32 {
    (x as u32) & 511
}

// CHECK-LABEL: fn clear(
// CHECK: _0 = const 0_u32;
pub fn clear(x: u16) -> u32 {
    0xff00_0000 & (x as u32)
}

// CHECK-LABEL: fn shift(
// CHECK: _0 = const 0_u64;
pub fn shift(x: u8) -> u64 {
    (x as u64) >> 8u16
}

// CHECK-LABEL: fn high(
// CHECK: _0 = const 0_u128;
pub fn high(x: u128) -> u128 {
    (x >> 72) >> 56
}

// CHECK-LABEL: fn filled(
// CHECK: _0 = const 127_u16;
pub fn filled(x: u16) -> u16 {
    (x % 100) | 127
}

// CHECK-LABEL: fn effects(
// CHECK: copy _1() ->
// CHECK: _0 = const 0_u32;
pub fn effects(f: fn() -> u8) -> u32 {
    (f() as u32) / 256
}

// CHECK-LABEL: fn dynamic(
// CHECK: _0 = Rem(
pub fn dynamic(x: u8, n: u32) -> u32 {
    (x as u32) % n
}

// CHECK-LABEL: fn edge(
// CHECK: _0 = Rem(
pub fn edge(x: u8) -> u32 {
    (x as u32) % 255
}

// CHECK-LABEL: fn changes(
// CHECK: _0 = BitAnd(
pub fn changes(x: u8) -> u32 {
    (x as u32) & 0x1fe
}

// CHECK-LABEL: fn edge_shift(
// CHECK: _0 = Shr(
pub fn edge_shift(x: u8) -> u32 {
    (x as u32) >> 7u16
}

// CHECK-LABEL: fn neg(
// CHECK: _0 = Rem(
pub fn neg(x: i8) -> i32 {
    (x as i32) % 256
}

// CHECK-LABEL: fn zero(
// CHECK: assert(!const true,
// CHECK: _0 = Rem(
#[allow(unconditional_panic)]
pub fn zero(x: u8) -> u32 {
    (x as u32) % 0
}

// CHECK-LABEL: fn filled_miss(
// CHECK: _0 = BitOr(
pub fn filled_miss(x: u8) -> u32 {
    (x as u32) | 254
}
