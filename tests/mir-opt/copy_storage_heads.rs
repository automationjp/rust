//@ test-mir-pass: CopyProp

#![feature(custom_mir, core_intrinsics)]
#![allow(internal_features)]

extern crate core;
use core::intrinsics::mir::*;

// CHECK-LABEL: fn expired(
// CHECK-NOT: Storage
// CHECK: [[HEAD:_[0-9]+]] = Add(copy _1, const 1_u32);
// CHECK-NEXT: _0 = Add(copy [[HEAD]], const 2_u32);
// CHECK-NEXT: return;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn expired(x: u32) -> u32 {
    mir! {
        let head: u32;
        let alias: u32;
        {
            StorageLive(head);
            head = x + 1;
            alias = head;
            StorageDead(head);
            RET = alias + 2;
            Return()
        }
    }
}

// CHECK-LABEL: fn no_head_marker(
// CHECK-NOT: Storage
// CHECK: _0 = Add(copy _1, const 2_u32);
// CHECK-NEXT: return;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn no_head_marker(x: u32) -> u32 {
    mir! {
        let alias: u32;
        {
            StorageLive(alias);
            alias = x;
            RET = alias + 2;
            StorageDead(alias);
            Return()
        }
    }
}

// CHECK-LABEL: fn retained(
// CHECK: StorageLive([[H:_[0-9]+]]);
// CHECK-NEXT: [[H]] = Add(copy _1, const 1_u32);
// CHECK-NEXT: _0 = Add(copy [[H]], const 2_u32);
// CHECK-NEXT: StorageDead([[H]]);
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn retained(x: u32) -> u32 {
    mir! {
        let head: u32;
        let alias: u32;
        {
            StorageLive(head);
            head = x + 1;
            alias = head;
            RET = alias + 2;
            StorageDead(head);
            Return()
        }
    }
}
