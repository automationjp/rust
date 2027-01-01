//@ test-mir-pass: GVN
//@ compile-flags: -O -Zmir-opt-level=0 -Zmir-enable-passes=+GVN
#![feature(custom_mir, core_intrinsics)]
#![allow(internal_features)]

use std::intrinsics::mir::*;

// One read through a projection only copies. In a different block a move
// from the same base must still become a copy when the base is reused.
// CHECK-LABEL: fn mixed(
// CHECK: _3 = copy (_1.0: u32);
// CHECK: bb1:
// CHECK: _4 = copy (_1.1: u32);
// CHECK: bb2:
// CHECK: _0 = (copy _3, copy _4, copy _1);
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn mixed(x: (u32, u32)) -> (u32, u32, (u32, u32)) {
    mir! {
        let pair: (u32, u32);
        let left: u32;
        let right: u32;
        {
            StorageLive(pair);
            pair = x;
            left = x.0;
            Goto(next)
        }
        next = {
            right = Move(x.1);
            Goto(done)
        }
        done = {
            RET = (left, right, pair);
            StorageDead(pair);
            Return()
        }
    }
}
