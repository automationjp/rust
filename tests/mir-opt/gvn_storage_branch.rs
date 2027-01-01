//@ test-mir-pass: GVN
//@ compile-flags: -O -Zmir-opt-level=0 -Zmir-enable-passes=+GVN
#![feature(custom_mir, core_intrinsics)]
#![allow(internal_features)]

use std::intrinsics::mir::*;

// One path needs longer storage for a. Both paths keep valid storage for b.
// CHECK-LABEL: fn branch(
// CHECK-NOT: StorageLive(_3)
// CHECK: _3 = Add(copy _1, const 1_u32);
// CHECK: StorageLive(_4);
// CHECK: _4 = Add(copy _1, const 2_u32);
// CHECK: bb1:
// CHECK-NOT: StorageDead(_3)
// CHECK: _5 = copy _3;
// CHECK: _6 = copy _4;
// CHECK: StorageDead(_4);
// CHECK: bb2:
// CHECK: _7 = copy _3;
// CHECK: _8 = copy _4;
// CHECK-NOT: StorageDead(_3)
// CHECK: StorageDead(_4);
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn branch(x: u32, flag: bool) -> (u32, u32) {
    mir! {
        let a: u32;
        let b: u32;
        let c: u32;
        let d: u32;
        let e: u32;
        let f: u32;
        {
            StorageLive(a);
            a = x + 1;
            StorageLive(b);
            b = x + 2;
            match flag {
                false => expired,
                _ => live,
            }
        }
        expired = {
            StorageDead(a);
            c = x + 1;
            d = x + 2;
            RET = (c, d);
            StorageDead(b);
            Return()
        }
        live = {
            e = x + 1;
            f = x + 2;
            RET = (e, f);
            StorageDead(a);
            StorageDead(b);
            Return()
        }
    }
}
