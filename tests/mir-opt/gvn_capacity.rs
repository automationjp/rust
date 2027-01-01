//@ test-mir-pass: GVN
//@ compile-flags: -O -Zmir-opt-level=0 -Zmir-enable-passes=+GVN
#![feature(custom_mir, core_intrinsics)]
#![allow(internal_features)]

use std::intrinsics::mir::*;

// More distinct constants than locals and blocks put together. Revisit the
// first value after the table has grown, then look up the original sum.
// CHECK-LABEL: fn grow(
// CHECK: _2 = Add(copy _1, const 1_u32);
// CHECK: _3 = [const 2_u32, const 3_u32, const 4_u32, const 5_u32,
// CHECK-SAME: const 6_u32, const 7_u32, const 8_u32, const 9_u32, const 10_u32, const 1_u32];
// CHECK: _0 = copy _2;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn grow(x: u32) -> u32 {
    mir! {
        let y: u32;
        let values: [u32; 10];
        {
            y = x + 1;
            values = [2, 3, 4, 5, 6, 7, 8, 9, 10, 1];
            RET = x + 1;
            Return()
        }
    }
}
