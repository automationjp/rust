//@ test-mir-pass: SsaRangePropagation

#![feature(custom_mir, core_intrinsics)]
#![allow(internal_features)]

extern crate core;
use core::intrinsics::mir::*;

// CHECK-LABEL: fn nonzero(
// CHECK: = Ne(copy _1, const 0_u8);
// CHECK: _0 = const true;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn nonzero(x: u8) -> bool {
    mir! {
        let test: bool;
        { test = x != 0_u8; match test { true => yes, _ => no } }
        yes = { RET = x > 0_u8; Return() }
        no = { RET = false; Return() }
    }
}

// CHECK-LABEL: fn drop_last(
// CHECK: = Eq(copy _1, const 7_u8);
// CHECK: _0 = const true;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn drop_last(x: u8) -> bool {
    mir! {
        let first: bool;
        let second: bool;
        { first = x < 8_u8; match first { true => test, _ => no } }
        test = { second = x == 7_u8; match second { true => no, _ => yes } }
        yes = { RET = x < 7_u8; Return() }
        no = { RET = false; Return() }
    }
}

// CHECK-LABEL: fn interior(
// CHECK: _0 = Lt(copy _1, const 3_u8);
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn interior(x: u8) -> bool {
    mir! {
        let test: bool;
        { test = x != 3_u8; match test { true => yes, _ => no } }
        yes = { RET = x < 3_u8; Return() }
        no = { RET = false; Return() }
    }
}

// CHECK-LABEL: fn high(
// CHECK: = Eq(copy _1,
// CHECK: _0 = const true;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn high(x: u128) -> bool {
    mir! {
        let test: bool;
        { test = x == 340282366920938463463374607431768211455_u128; match test { true => no, _ => yes } }
        yes = { RET = x < 340282366920938463463374607431768211455_u128; Return() }
        no = { RET = false; Return() }
    }
}
