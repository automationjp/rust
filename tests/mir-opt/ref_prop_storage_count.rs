//@ test-mir-pass: ReferencePropagation

#![feature(custom_mir, core_intrinsics)]
#![allow(internal_features)]

extern crate core;
use core::intrinsics::mir::*;

// The second borrow is of a local with two storage lifetimes.
// CHECK-LABEL: fn mixed(
// CHECK: StorageLive([[SLOT:_[0-9]+]]);
// CHECK: StorageDead([[SLOT]]);
// CHECK: StorageLive([[SLOT]]);
// CHECK: [[SLOT]] = copy _1;
// CHECK: [[PTR:_[0-9]+]] = &[[SLOT]];
// CHECK: _0 = copy (*[[PTR]]);
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn mixed(x: u32) -> u32 {
    mir! {
        let slot: u32;
        let a: &u32;
        let b: &u32;
        {
            StorageLive(slot);
            slot = 4;
            StorageDead(slot);
            a = &x;
            StorageLive(slot);
            slot = *a;
            b = &slot;
            RET = *b;
            StorageDead(slot);
            Return()
        }
    }
}

// No storage markers are needed when taking the address of an argument.
// CHECK-LABEL: fn unmarked(
// CHECK: _0 = copy _1;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn unmarked(x: u32) -> u32 {
    mir! {
        let a: &u32;
        {
            a = &x;
            RET = *a;
            Return()
        }
    }
}
