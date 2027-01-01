//@ test-mir-pass: GVN
//@ compile-flags: -O -Zmir-opt-level=0 -Zmir-enable-passes=+GVN
#![feature(custom_mir, core_intrinsics)]
#![allow(internal_features)]

use std::intrinsics::mir::*;

// Preserve the first dominating representative even with many duplicates.
// CHECK-LABEL: fn chain(
// CHECK: _2 = BitXor(copy _1, const 7_u32);
// CHECK: _3 = copy _2;
// CHECK: _4 = copy _2;
// CHECK: _5 = copy _2;
// CHECK: _0 = copy _2;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn chain(x: u32) -> u32 {
    mir! {
        let a: u32;
        let b: u32;
        let c: u32;
        let d: u32;
        {
            a = x ^ 7;
            b = x ^ 7;
            c = x ^ 7;
            d = x ^ 7;
            RET = x ^ 7;
            Return()
        }
    }
}

// Both branches enter the same list. A sibling does not dominate the other
// branch, and neither branch dominates the join.
// CHECK-LABEL: fn diamond(
// CHECK: _3 = BitXor(copy _1, const 7_u32);
// CHECK: _4 = copy _3;
// CHECK: _5 = BitXor(copy _1, const 7_u32);
// CHECK: _6 = copy _5;
// CHECK: _0 = BitXor(copy _1, const 7_u32);
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn diamond(x: u32, flag: bool) -> u32 {
    mir! {
        let a: u32;
        let b: u32;
        let c: u32;
        let d: u32;
        {
            match flag {
                false => left,
                _ => right,
            }
        }
        left = {
            a = x ^ 7;
            b = x ^ 7;
            Goto(join)
        }
        right = {
            c = x ^ 7;
            d = x ^ 7;
            Goto(join)
        }
        join = {
            RET = x ^ 7;
            Return()
        }
    }
}
