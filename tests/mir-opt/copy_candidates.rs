//@ test-mir-pass: CopyProp

#![feature(custom_mir, core_intrinsics)]
#![allow(internal_features)]

use std::intrinsics::mir::*;

// Projected sources alone cannot form a copy class.
// CHECK-LABEL: fn field_only(
// CHECK: _0 = copy (_1.0: u32);
// CHECK-NEXT: return;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn field_only(x: (u32, u32)) -> u32 {
    mir! {
        { RET = x.0; Return() }
    }
}

// A field read in the entry block must not hide a later direct move.
// CHECK-LABEL: fn later_move(
// CHECK: _0 = copy (_1.1: u32);
// CHECK-NOT: move
// CHECK: return;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn later_move(x: (u32, u32)) -> u32 {
    mir! {
        let value: u32;
        {
            value = x.1;
            Goto(done)
        }
        done = {
            RET = Move(value);
            Return()
        }
    }
}
