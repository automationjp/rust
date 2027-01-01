//@ test-mir-pass: GVN

// CHECK-LABEL: fn clear(
// CHECK: _0 = const 0_u32;
pub fn clear(x: u32) -> u32 {
    x & !x
}

// CHECK-LABEL: fn set(
// CHECK: _0 = const -1_i8;
pub fn set(x: i8) -> i8 {
    !x | x
}

// CHECK-LABEL: fn wide(
// CHECK: _0 = const u128::MAX;
pub fn wide(x: u128) -> u128 {
    x ^ !x
}

// A true boolean is represented by 1, even if the storage is a byte.
// CHECK-LABEL: fn both(
// CHECK: _0 = const false;
pub fn both(x: bool) -> bool {
    !x & x
}

// CHECK-LABEL: fn either(
// CHECK: _0 = const true;
pub fn either(x: bool) -> bool {
    x | !x
}

// CHECK-LABEL: fn exactly_one(
// CHECK: _0 = const true;
pub fn exactly_one(x: bool) -> bool {
    !x ^ x
}

// CHECK-LABEL: fn keep_call(
// CHECK: copy _1() ->
// CHECK: _0 = const 0_u8;
pub fn keep_call(f: fn() -> u8) -> u8 {
    let x = f();
    !x & x
}

// CHECK-LABEL: fn different(
// CHECK: _0 = BitXor(
pub fn different(x: u8, y: u8) -> u8 {
    x ^ !y
}

// Two calls need not return the same value.
// CHECK-LABEL: fn twice(
// CHECK: copy _1() ->
// CHECK: copy _1() ->
// CHECK: _0 = BitOr(
pub fn twice(f: fn() -> u8) -> u8 {
    f() | !f()
}

// CHECK-LABEL: fn negated(
// CHECK: _0 = BitAnd(
pub fn negated(x: i32) -> i32 {
    x & -x
}
