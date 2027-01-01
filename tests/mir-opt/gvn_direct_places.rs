//@ test-mir-pass: GVN
//@ compile-flags: -O -Zmir-opt-level=0 -Zmir-enable-passes=+GVN
#![feature(custom_mir, core_intrinsics)]
#![allow(internal_features)]

use std::intrinsics::mir::*;

// A local for the complete value wins over rebuilding a field projection.
// CHECK-LABEL: fn field(
// CHECK: _2 = copy (_1.1: u32);
// CHECK: _0 = copy _2;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn field(x: (u32, u32)) -> u32 {
    mir! {
        let first: u32;
        {
            first = x.1;
            RET = x.1;
            Return()
        }
    }
}

// A reused reference must keep both field projections after the dereference.
// CHECK-LABEL: fn nested(
// CHECK: _2 = copy _1;
// CHECK: _0 = copy (((*_1).1: (u32, u32)).0: u32);
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn nested(x: &(u32, (u32, u32))) -> u32 {
    mir! {
        let alias: &(u32, (u32, u32));
        {
            alias = x;
            RET = (*alias).1.0;
            Return()
        }
    }
}
