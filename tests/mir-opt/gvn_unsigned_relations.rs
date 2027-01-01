//@ test-mir-pass: GVN

// CHECK-LABEL: fn within(
// CHECK: assert(
// CHECK: _0 = const true;
pub fn within(x: u32, n: u32) -> bool {
    x % n < n
}

// CHECK-LABEL: fn flipped(
// CHECK: assert(
// CHECK: _0 = const false;
pub fn flipped(x: usize, n: usize) -> bool {
    n <= x % n
}

// CHECK-LABEL: fn dividend(
// CHECK: assert(
// CHECK: _0 = const false;
pub fn dividend(x: u64, n: u64) -> bool {
    x % n > x
}

// CHECK-LABEL: fn quotient(
// CHECK: assert(
// CHECK: _0 = const true;
pub fn quotient(x: u128, n: u128) -> bool {
    x / n <= x
}

// CHECK-LABEL: fn shifted(
// CHECK: _0 = const true;
pub fn shifted(x: u64, n: u8) -> bool {
    x >> n <= x
}

// CHECK-LABEL: fn masked(
// CHECK: _0 = const false;
pub fn masked(x: u16, y: u16) -> bool {
    (x & y) > y
}

// CHECK-LABEL: fn set_bits(
// CHECK: _0 = const true;
pub fn set_bits(x: u8, y: u8) -> bool {
    x <= (x | y)
}

// CHECK-LABEL: fn different_limit(
// CHECK: [[REM:_[0-9]+]] = Rem(copy _1, copy _2);
// CHECK: _0 = Gt(copy _3, move [[REM]]);
pub fn different_limit(x: u32, n: u32, m: u32) -> bool {
    x % n < m
}

// CHECK-LABEL: fn strict_mask(
// CHECK: [[MASK:_[0-9]+]] = BitAnd(copy _1, copy _2);
// CHECK: _0 = Gt(copy _1, move [[MASK]]);
pub fn strict_mask(x: u16, y: u16) -> bool {
    (x & y) < x
}

// CHECK-LABEL: fn signed(
// CHECK: [[SREM:_[0-9]+]] = Rem(copy _1, copy _2);
// CHECK: _0 = Gt(copy _2, move [[SREM]]);
pub fn signed(x: i32, n: i32) -> bool {
    x % n < n
}

// CHECK-LABEL: fn quotient_can_equal(
// CHECK: [[QUOT:_[0-9]+]] = Div(copy _1, copy _2);
// CHECK: _0 = Gt(copy _1, move [[QUOT]]);
pub fn quotient_can_equal(x: u32, n: u32) -> bool {
    x / n < x
}

// CHECK-LABEL: fn wrong_shift(
// CHECK: [[SHIFT:_[0-9]+]] = Shl(copy _1, copy _2);
// CHECK: _0 = Ge(copy _1, move [[SHIFT]]);
pub fn wrong_shift(x: u64, n: u8) -> bool {
    x << n <= x
}

// CHECK-LABEL: fn distinct(
// CHECK: assert(
// CHECK: _0 = const false;
pub fn distinct(x: u64, n: u64) -> bool {
    x % n == n
}

// CHECK-LABEL: fn reverse_distinct(
// CHECK: assert(
// CHECK: _0 = const true;
pub fn reverse_distinct(x: u128, n: u128) -> bool {
    n != x % n
}

// CHECK-LABEL: fn repeated(
// CHECK: assert(
// CHECK: [[R:_[0-9]+]] = Rem(
// CHECK-NOT: _0 = Rem(
// CHECK: _0 = copy [[R]];
pub fn repeated(x: u32, n: u32) -> u32 {
    (x % n) % n
}

// CHECK-LABEL: fn divide_residue(
// CHECK: assert(
// CHECK: _0 = const 0_usize;
pub fn divide_residue(x: usize, n: usize) -> usize {
    (x % n) / n
}

// CHECK-LABEL: fn unrelated(
// CHECK: _0 = Ne(
pub fn unrelated(x: u64, n: u64, m: u64) -> bool {
    x % n != m
}

// CHECK-LABEL: fn same_dividend(
// CHECK: _0 = Eq(
pub fn same_dividend(x: u32, n: u32) -> bool {
    x % n == x
}

// CHECK-LABEL: fn different_divisor(
// CHECK: _0 = Div(
pub fn different_divisor(x: usize, n: usize, m: usize) -> usize {
    (x % n) / m
}

// CHECK-LABEL: fn equal_mask(
// CHECK: _0 = Eq(
pub fn equal_mask(x: u8, y: u8) -> bool {
    (x & y) == x
}

// CHECK-LABEL: fn signed_remainder(
// CHECK: _0 = Eq(
pub fn signed_remainder(x: i32, n: i32) -> bool {
    x % n == n
}
