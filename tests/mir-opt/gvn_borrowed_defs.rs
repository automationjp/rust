//@ test-mir-pass: GVN
//@ compile-flags: -O -Zmir-opt-level=0 -Zmir-enable-passes=+GVN
#![feature(custom_mir, core_intrinsics)]
#![allow(internal_features)]

use std::intrinsics::mir::*;

// Taking a shared borrow of a Freeze argument permits its reuse.
// CHECK-LABEL: fn shared(
// CHECK: _2 = &_1;
// CHECK: _3 = copy _1;
// CHECK: _0 = copy _1;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn shared(x: u32) -> u32 {
    mir! {
        let pointer: &u32;
        let saved: u32;
        {
            pointer = &x;
            saved = x;
            RET = saved;
            Return()
        }
    }
}

// A raw borrow still disqualifies the argument as an SSA representative.
// CHECK-LABEL: fn raw(
// CHECK: _2 = &raw const _1;
// CHECK: _3 = copy _1;
// CHECK: _0 = copy _3;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn raw(x: u32) -> u32 {
    mir! {
        let pointer: *const u32;
        let saved: u32;
        {
            pointer = &raw const x;
            saved = x;
            RET = saved;
            Return()
        }
    }
}
