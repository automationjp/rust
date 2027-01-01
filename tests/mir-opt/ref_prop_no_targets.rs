//@ test-mir-pass: ReferencePropagation

#![feature(custom_mir, core_intrinsics)]
#![allow(internal_features)]

extern crate core;
use core::intrinsics::mir::*;

// A call result is a pointer with an unknown pointee. Even on the
// no-target path, the initial move-to-copy conversion must run.
// CHECK-LABEL: fn from_call(
// CHECK: [[R:_[0-9]+]] = {{.*}}_1()
// CHECK: _0 = copy _2(copy [[R]])
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn from_call(f: fn() -> &'static u32, sink: fn(&'static u32) -> u32) -> u32 {
    mir! {
        let r: &'static u32;
        {
            Call(r = f(), ReturnTo(next), UnwindContinue())
        }
        next = {
            Call(RET = sink(Move(r)), ReturnTo(exit), UnwindContinue())
        }
        exit = {
            Return()
        }
    }
}

// CHECK-LABEL: fn plain(
// CHECK: _0 = BitXor(copy _1, const 7_u32);
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn plain(x: u32) -> u32 {
    mir! {
        {
            RET = x ^ 7;
            Return()
        }
    }
}

// CHECK-LABEL: fn live(
// CHECK: _0 = copy _1;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn live(x: u32) -> u32 {
    mir! {
        let r: &u32;
        {
            r = &x;
            RET = *r;
            Return()
        }
    }
}

// CHECK-LABEL: fn copied(
// CHECK: _0 = copy (*_1);
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn copied(x: &u32) -> u32 {
    mir! {
        let r: &u32;
        {
            r = Move(x);
            RET = *r;
            Return()
        }
    }
}

// CHECK-LABEL: fn raw(
// CHECK: _0 = copy _1;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn raw(x: u32) -> u32 {
    mir! {
        let p: *const u32;
        {
            p = &raw const x;
            RET = *p;
            Return()
        }
    }
}
