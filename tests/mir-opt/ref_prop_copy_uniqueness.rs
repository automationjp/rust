//@ test-mir-pass: ReferencePropagation

#![feature(custom_mir, core_intrinsics)]
#![allow(internal_features)]

use std::intrinsics::mir::*;

// No copies and no direct uses. The reborrow can be eliminated.
// CHECK-LABEL: fn write_only(
// CHECK: (*_1) = const 9_u32;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn write_only(x: &mut u32) {
    mir! {
        let p: &mut u32;
        {
            p = &mut *x;
            *p = 9;
            Return()
        }
    }
}

// A use as a call argument prevents full replacement even without copies.
// CHECK-LABEL: fn hand_off(
// CHECK: _3 = &mut (*_1);
// CHECK: (*_3) = const 7_u32;
// CHECK: copy _2(copy _3)
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn hand_off(x: &mut u32, f: fn(&mut u32)) {
    mir! {
        let p: &mut u32;
        {
            p = &mut *x;
            *p = 7;
            Call(RET = f(Move(p)), ReturnTo(done), UnwindContinue())
        }
        done = { Return() }
    }
}

// A use of a copy still prevents rewriting through the original reborrow.
// CHECK-LABEL: fn hand_off_copy(
// CHECK: _3 = &mut (*_1);
// CHECK: (*_3) = const 8_u32;
// CHECK: _4 = copy _3;
// CHECK: copy _2(copy _4)
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn hand_off_copy(x: &mut u32, f: fn(&mut u32)) {
    mir! {
        let p: &mut u32;
        let q: &mut u32;
        {
            p = &mut *x;
            *p = 8;
            q = Move(p);
            Call(RET = f(Move(q)), ReturnTo(done), UnwindContinue())
        }
        done = { Return() }
    }
}
