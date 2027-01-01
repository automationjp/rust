//@ test-mir-pass: ReferencePropagation

#![feature(custom_mir, core_intrinsics)]
#![allow(internal_features)]

use std::intrinsics::mir::*;

// The first copy can read an argument with no known target in the table.
// CHECK-LABEL: fn argument(
// CHECK: _0 = copy (*_1);
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn argument(x: &u32) -> u32 {
    mir! {
        let p: &u32;
        {
            p = x;
            RET = *p;
            Return()
        }
    }
}

// A variable index is not a stable offset. Keep it behind the original
// reference while still collapsing the later, independent chain.
// CHECK-LABEL: fn delayed(
// CHECK: _4 = &(*_1)[_2];
// CHECK: _0 = (copy (*_4), copy (*_3));
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn delayed(x: &[u32; 4], i: usize, y: &u32) -> (u32, u32) {
    mir! {
        let a: &u32;
        let b: &u32;
        let c: &u32;
        {
            a = &(*x)[i];
            b = &*y;
            c = b;
            RET = (*a, *c);
            Return()
        }
    }
}
