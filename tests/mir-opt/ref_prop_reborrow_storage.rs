//@ test-mir-pass: ReferencePropagation

#![feature(custom_mir, core_intrinsics)]
#![allow(internal_features)]

use std::intrinsics::mir::*;

// The reborrow survives the end of first's storage. Rewriting the final
// dereference to use first must also extend its storage.
// CHECK-LABEL: fn chain(
// CHECK: bb0: {
// CHECK-NOT: StorageLive
// CHECK: [[FIRST:_[0-9]+]] = copy (_1.0: &u32);
// CHECK-NOT: StorageDead
// CHECK: _0 = copy (*[[FIRST]]);
// CHECK-NEXT: return;
#[custom_mir(dialect = "runtime")]
pub fn chain(x: (&u32,)) -> u32 {
    mir! {
        let first: &u32;
        let second: &u32;
        {
            StorageLive(first);
            first = x.0;
            StorageLive(second);
            second = &*first;
            StorageDead(first);
            RET = *second;
            StorageDead(second);
            Return()
        }
    }
}
