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

// CHECK-LABEL: fn sparse_keep(
// CHECK: _2 = BitAnd(
// CHECK: _0 = copy _2;
pub fn sparse_keep(x: u8) -> u8 {
    (x & 0xa0) & 0xa5
}

// CHECK-LABEL: fn sparse_clear(
// CHECK: _0 = const 0_u8;
pub fn sparse_clear(x: u8) -> u8 {
    0x0f & (0xa0 & x)
}

// CHECK-LABEL: fn sparse_fill(
// CHECK: _0 = const 165_u8;
pub fn sparse_fill(x: u8) -> u8 {
    0xa5 | (x & 0xa0)
}

// CHECK-LABEL: fn sparse_call(
// CHECK: copy _1() ->
// CHECK: _0 = const 0_u8;
pub fn sparse_call(f: fn() -> u8) -> u8 {
    (f() & 0xa0) & 0x0f
}

// CHECK-LABEL: fn sparse_div(
// CHECK: assert({{.*}}by zero
// CHECK: _0 = const 0_u8;
pub fn sparse_div(x: u8, n: u8) -> u8 {
    ((x / n) & 0xa0) & 0x0f
}

// CHECK-LABEL: fn partial_keep(
// CHECK: _0 = BitAnd(
pub fn partial_keep(x: u8) -> u8 {
    (x & 0xa0) & 0x85
}

// CHECK-LABEL: fn partial_fill(
// CHECK: _0 = BitOr(
pub fn partial_fill(x: u8) -> u8 {
    (0xa0 & x) | 0x85
}

// CHECK-LABEL: fn remainder_bound(
// CHECK: _0 = BitAnd(
pub fn remainder_bound(x: u8) -> u8 {
    // The upper bound is 0xa0, but x = 1 must return 1.
    (x % 161) & 0x0f
}

// CHECK-LABEL: fn sparse_signed(
// CHECK: _0 = BitAnd(
pub fn sparse_signed(x: i16) -> i16 {
    (x & 0xa0) & 0x0f
}

// CHECK-LABEL: fn variable_mask(
// CHECK: _0 = BitAnd(
pub fn variable_mask(x: u8, m: u8) -> u8 {
    (x & m) & 0x0f
}
