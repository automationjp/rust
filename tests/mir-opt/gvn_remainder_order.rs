//@ test-mir-pass: GVN

// CHECK-LABEL: fn fits_byte(
// CHECK: _0 = const true;
pub fn fits_byte(x: u32) -> bool {
    x % 256 <= 255
}

// CHECK-LABEL: fn below_divisor(
// CHECK: _0 = const true;
pub fn below_divisor(x: usize) -> bool {
    x % 17 < 17
}

// CHECK-LABEL: fn at_least_divisor(
// CHECK: _0 = const false;
pub fn at_least_divisor(x: u64) -> bool {
    x % 17 >= 17
}

// CHECK-LABEL: fn reversed(
// CHECK: _0 = const false;
pub fn reversed(x: u16) -> bool {
    254 < x % 255
}

// CHECK-LABEL: fn wide(
// CHECK: _0 = const true;
pub fn wide(x: u128) -> bool {
    x % 18446744073709551617 <= 18446744073709551616
}

// CHECK-LABEL: fn can_equal(
// CHECK: _0 = Lt(
pub fn can_equal(x: u32) -> bool {
    x % 256 < 255
}

// CHECK-LABEL: fn can_exceed(
// CHECK: _0 = Le(
pub fn can_exceed(x: u32) -> bool {
    x % 256 <= 254
}

// CHECK-LABEL: fn signed(
// CHECK: _0 = Le(
pub fn signed(x: i32) -> bool {
    x % 256 <= 255
}

// CHECK-LABEL: fn constant_dividend(
// CHECK: assert(
// CHECK: _0 = Le(
pub fn constant_dividend(x: u32) -> bool {
    17 % x <= 16
}

// CHECK-LABEL: fn zero_divisor(
// CHECK: assert(!const true,
// CHECK: _0 = Le(
#[allow(unconditional_panic)]
pub fn zero_divisor(x: u32) -> bool {
    x % 0 <= 255
}

// CHECK-LABEL: fn variable(
// CHECK: assert(
// CHECK: _0 = Lt(
pub fn variable(x: u32, divisor: u32) -> bool {
    x % divisor < 256
}

// CHECK-LABEL: fn from_callback(
// CHECK: = copy _1() ->
// CHECK: _0 = const true;
pub fn from_callback(get: fn() -> u32) -> bool {
    get() % 256 <= 255
}
