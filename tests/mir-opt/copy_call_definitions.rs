//@ test-mir-pass: CopyProp

#![feature(custom_mir, core_intrinsics)]
#![allow(internal_features)]

use std::intrinsics::mir::*;

// Call returns and arguments are still valid class heads even though
// neither has an assignment statement to process.
// CHECK-LABEL: fn returned(
// CHECK: [[CALL:_[0-9]+]] = {{.*}}_1(copy _2)
// CHECK: _0 = Add(copy [[CALL]], copy _2);
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn returned(f: fn(u32) -> u32, x: u32) -> u32 {
    mir! {
        let arg: u32;
        let value: u32;
        let copy: u32;
        {
            arg = x;
            Call(value = f(arg), ReturnTo(next), UnwindContinue())
        }
        next = {
            copy = value;
            RET = copy + arg;
            Return()
        }
    }
}

// A return that overwrites a parameter is still a second definition.
// CHECK-LABEL: fn overwritten(
// CHECK: [[SAVED:_[0-9]+]] = copy _2;
// CHECK: _2 = {{.*}}_1(copy _2)
// CHECK: _0 = Sub(copy _2, copy [[SAVED]]);
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn overwritten(f: fn(u32) -> u32, mut x: u32) -> u32 {
    mir! {
        let saved: u32;
        {
            saved = x;
            Call(x = f(x), ReturnTo(next), UnwindContinue())
        }
        next = {
            RET = x - saved;
            Return()
        }
    }
}
