//@ test-mir-pass: GVN
//@ compile-flags: -O -Zmir-opt-level=0 -Zmir-enable-passes=+GVN
#![feature(custom_mir, core_intrinsics)]
#![allow(internal_features)]

use std::intrinsics::mir::*;

// A call's destination is available on its normal return edge.
// CHECK-LABEL: fn returned(
// CHECK: _2 = copy _1() ->
// CHECK: _3 = copy _2;
// CHECK: _0 = copy _2;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn returned(f: fn() -> u32) -> u32 {
    mir! {
        let value: u32;
        let saved: u32;
        {
            Call(value = f(), ReturnTo(next), UnwindContinue())
        }
        next = {
            saved = value;
            RET = saved;
            Return()
        }
    }
}

// Do not propagate a multiply defined local through a join.
// CHECK-LABEL: fn reassigned(
// CHECK: _3 = copy _1;
// CHECK: _3 = const 4_u32;
// CHECK: _0 = copy _3;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn reassigned(x: u32, flag: bool) -> u32 {
    mir! {
        let y: u32;
        {
            y = x;
            match flag {
                false => change,
                _ => done,
            }
        }
        change = {
            y = 4;
            Goto(done)
        }
        done = {
            RET = y;
            Return()
        }
    }
}
