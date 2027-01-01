//@ test-mir-pass: CopyProp

#![feature(custom_mir, core_intrinsics)]
#![allow(internal_features)]

use std::intrinsics::mir::*;

// A return-place copy cannot rename a parameter.
// CHECK-LABEL: fn identity(
// CHECK: _0 = copy _1;
// CHECK-NEXT: return;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn identity(x: u32) -> u32 {
    mir! {
        { RET = x; Return() }
    }
}

// The first useful copy may rename a temporary to the return place.
// CHECK-LABEL: fn first_return(
// CHECK: _0 = Add(copy _1, const 1_u32);
// CHECK-NEXT: return;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn first_return(x: u32) -> u32 {
    mir! {
        let tmp: u32;
        {
            tmp = x + 1;
            RET = tmp;
            Return()
        }
    }
}

// A nonempty class must also be remapped in full.
// CHECK-LABEL: fn remap(
// CHECK: _0 = Add(copy _1, const 1_u32);
// CHECK-NEXT: return;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn remap(x: u32) -> u32 {
    mir! {
        let tmp: u32;
        let a: u32;
        let b: u32;
        {
            tmp = x + 1;
            a = tmp;
            b = a;
            RET = b;
            Return()
        }
    }
}
