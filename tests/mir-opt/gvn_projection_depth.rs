//@ test-mir-pass: GVN
//@ compile-flags: -O -Zmir-opt-level=0 -Zmir-enable-passes=+GVN
#![feature(custom_mir, core_intrinsics)]
#![allow(internal_features)]

use std::intrinsics::mir::*;

// CHECK-LABEL: fn through_ref(
// CHECK: _0 = copy ((*_1).1: u16);
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn through_ref(x: &(u8, u16)) -> u16 {
    mir! {
        let alias: &(u8, u16);
        {
            alias = x;
            RET = (*alias).1;
            Return()
        }
    }
}

// CHECK-LABEL: fn nested_fields(
// CHECK: _0 = copy ((_1.1: (u16, u8)).0: u16);
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn nested_fields(x: (u8, (u16, u8))) -> u16 {
    mir! {
        let alias: (u8, (u16, u8));
        {
            alias = x;
            RET = alias.1.0;
            Return()
        }
    }
}

// CHECK-LABEL: fn deep(
// CHECK: _0 = copy ((((*_1).1: ((u8, u16), u32)).0: (u8, u16)).1: u16);
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn deep(x: &(u32, ((u8, u16), u32))) -> u16 {
    mir! {
        let alias: &(u32, ((u8, u16), u32));
        {
            alias = x;
            RET = (*alias).1.0.1;
            Return()
        }
    }
}
