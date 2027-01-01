//@ test-mir-pass: GVN
//@ compile-flags: -O -Zmir-opt-level=0 -Zmir-enable-passes=+GVN
#![feature(custom_mir, core_intrinsics)]
#![allow(internal_features)]

use std::intrinsics::mir::*;

// The first block moves a field of an aggregate that GVN will reuse in
// another block. A projection is still a move that must become a copy.
// CHECK-LABEL: fn projected(
// CHECK: _2 = copy _1;
// CHECK: _3 = copy (_1.0: u32);
// CHECK: bb1:
// CHECK: _0 = (copy _3, copy _1);
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn projected(x: (u32, u32)) -> (u32, (u32, u32)) {
    mir! {
        let pair: (u32, u32);
        let field: u32;
        {
            pair = x;
            field = Move(x.0);
            Goto(next)
        }
        next = {
            RET = (field, pair);
            Return()
        }
    }
}

// A marker-only block can be visited before GVN discovers an expired use.
// CHECK-LABEL: fn expired(
// CHECK-NOT: StorageLive(_2)
// CHECK: _2 = Add(copy _1, const 1_u32);
// CHECK: bb1:
// CHECK-NOT: StorageDead(_2)
// CHECK: bb2:
// CHECK: _0 = copy _2;
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn expired(x: u32) -> u32 {
    mir! {
        let first: u32;
        {
            StorageLive(first);
            first = x + 1;
            Goto(end_storage)
        }
        end_storage = {
            StorageDead(first);
            Goto(next)
        }
        next = {
            RET = x + 1;
            Return()
        }
    }
}
