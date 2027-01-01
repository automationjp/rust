//@ test-mir-pass: SsaRangePropagation

#![feature(custom_mir, core_intrinsics)]
#![allow(internal_features)]

extern crate core;
use core::intrinsics::mir::*;

// CHECK-LABEL: fn low(
// CHECK: switchInt(copy _1)
// CHECK: _0 = const true;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn low(x: u8) -> bool {
    mir! {
        {
            match x { 1 => hit, 0 => hit, 2 => hit, _ => rest }
        }
        hit = { RET = false; Return() }
        rest = { RET = x >= 3; Return() }
    }
}

// CHECK-LABEL: fn high(
// CHECK: switchInt(copy _1)
// CHECK: _0 = const true;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn high(x: u8) -> bool {
    mir! {
        {
            match x { 254 => hit, 255 => hit, _ => rest }
        }
        hit = { RET = false; Return() }
        rest = { RET = x < 254; Return() }
    }
}

// CHECK-LABEL: fn gap(
// CHECK: _0 = Ge(copy _1, const 3_u8);
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn gap(x: u8) -> bool {
    mir! {
        {
            match x { 0 => hit, 2 => hit, _ => rest }
        }
        hit = { RET = false; Return() }
        rest = { RET = x >= 3; Return() }
    }
}

// CHECK-LABEL: fn shared(
// CHECK: _0 = Gt(copy _1, const 0_u8);
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn shared(x: u8, flag: bool) -> bool {
    mir! {
        {
            match flag { true => test, _ => rest }
        }
        test = { match x { 0 => hit, _ => rest } }
        hit = { RET = false; Return() }
        rest = { RET = x > 0; Return() }
    }
}
