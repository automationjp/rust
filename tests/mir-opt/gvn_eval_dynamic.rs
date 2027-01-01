//@ test-mir-pass: GVN
//@ compile-flags: -O -Zmir-opt-level=0 -Zmir-enable-passes=+GVN
#![feature(custom_mir, core_intrinsics)]
#![allow(internal_features)]

use std::intrinsics::mir::*;

// Both operands are dynamic. Keep the new expression available for reuse.
// CHECK-LABEL: fn dynamic(
// CHECK: _3 = Add(copy _1, copy _2);
// CHECK: _0 = copy _3;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn dynamic(x: u32, y: u32) -> u32 {
    mir! {
        let sum: u32;
        {
            sum = x + y;
            RET = x + y;
            Return()
        }
    }
}

// Unknown and failed evaluation are distinct. Constants still propagate.
// CHECK-LABEL: fn constants(
// CHECK: _0 = const 17_u32;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn constants() -> u32 {
    mir! {
        {
            RET = 12_u32 + 5_u32;
            Return()
        }
    }
}

// The input is dynamic, but this projection has zero size.
// CHECK-LABEL: fn unit(
// CHECK: _0 = const ();
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn unit(x: (u32, ())) -> () {
    mir! {
        {
            RET = x.1;
            Return()
        }
    }
}
