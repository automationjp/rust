//@ test-mir-pass: CopyProp

#![feature(custom_mir, core_intrinsics)]
#![allow(internal_features)]

use std::intrinsics::mir::*;

// A class with several direct uses still has one representative.
// CHECK-LABEL: fn repeated(
// CHECK: _0 = Add(copy _1, copy _1);
// CHECK-NEXT: return;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn repeated(x: u32) -> u32 {
    mir! {
        let a: u32;
        let b: u32;
        {
            a = x;
            b = a;
            RET = a + b;
            Return()
        }
    }
}

// The address of an independent copy must remain distinct.
// CHECK-LABEL: fn address(
// CHECK: [[SLOT:_[0-9]+]] = copy _1;
// CHECK: _0 = &raw const [[SLOT]];
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn address(x: u32) -> *const u32 {
    mir! {
        let a: u32;
        let b: u32;
        {
            a = x;
            b = a;
            RET = &raw const b;
            Return()
        }
    }
}
