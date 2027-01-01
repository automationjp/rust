//@ test-mir-pass: GVN
//@ compile-flags: -O -Zmir-opt-level=0 -Zmir-enable-passes=+GVN
#![feature(custom_mir, core_intrinsics)]
#![allow(internal_features)]

use std::intrinsics::mir::*;

// On the second path, the only definition is in the sibling block.
// On the third occurrence, the second local does dominate the use.
// CHECK-LABEL: fn sibling(
// CHECK-COUNT-2: = Add(copy _1, const 2_u32);
// CHECK: _0 = copy _4;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn sibling(x: u32, b: bool) -> u32 {
    mir! {
        let first: u32;
        let second: u32;
        {
            match b {
                true => other,
                _ => one,
            }
        }
        one = {
            first = x + 2;
            RET = first;
            Return()
        }
        other = {
            second = x + 2;
            Goto(reuse)
        }
        reuse = {
            RET = x + 2;
            Return()
        }
    }
}
