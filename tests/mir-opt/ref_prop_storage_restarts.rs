//@ test-mir-pass: ReferencePropagation

#![feature(custom_mir, core_intrinsics)]
#![allow(internal_features)]

use std::intrinsics::mir::*;

// The first slot has one live range. The third lifetime of the second
// slot must not turn it back into a single-lifetime local.
// CHECK-LABEL: fn restarted(
// CHECK: StorageLive([[ONE:_[0-9]+]]);
// CHECK: [[ONE]] = copy _1;
// CHECK: StorageLive([[MANY:_[0-9]+]]);
// CHECK: StorageDead([[MANY]]);
// CHECK: StorageLive([[MANY]]);
// CHECK: StorageDead([[MANY]]);
// CHECK: StorageLive([[MANY]]);
// CHECK: [[MANY]] = copy [[ONE]];
// CHECK: [[PTR:_[0-9]+]] = &[[MANY]];
// CHECK: _0 = copy (*[[PTR]]);
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn restarted(x: u32) -> u32 {
    mir! {
        let one: u32;
        let many: u32;
        let a: &u32;
        let b: &u32;
        {
            StorageLive(one);
            one = x;
            a = &one;
            StorageLive(many);
            StorageDead(many);
            StorageLive(many);
            StorageDead(many);
            StorageLive(many);
            many = *a;
            b = &many;
            RET = *b;
            StorageDead(many);
            StorageDead(one);
            Return()
        }
    }
}
