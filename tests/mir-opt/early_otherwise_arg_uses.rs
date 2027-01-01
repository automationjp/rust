//@ test-mir-pass: EarlyOtherwiseBranch

#![feature(custom_mir, core_intrinsics)]
#![allow(internal_features, unused_assignments)]

use std::intrinsics::mir::*;

// A write to the argument's field disqualifies its base.
// CHECK-LABEL: fn field_write(
// CHECK-NOT: Ne(
// CHECK: switchInt(copy _1)
// CHECK-NOT: Ne(
// CHECK: switchInt(copy (_2.0: u64))
// CHECK-NOT: Ne(
#[custom_mir(dialect = "runtime")]
pub fn field_write(q: u64, x: (u64, u64)) -> u64 {
    mir! {
        { x.0 = 2; Goto(parent) }
        parent = { match q { 1 => one, 2 => two, _ => fallback } }
        one = { match x.0 { 1 => ret1, _ => fallback } }
        two = { match x.0 { 2 => ret2, _ => fallback } }
        ret1 = { RET = 100; Return() }
        ret2 = { RET = 200; Return() }
        fallback = { RET = 999; Return() }
    }
}

// A temporary is outside the argument bitset. Its lifetime and writes
// must not disqualify the last argument.
// CHECK-LABEL: fn temp_write(
// CHECK: Ne(copy _1, copy _2)
#[custom_mir(dialect = "runtime")]
pub fn temp_write(q: u64, x: u64) -> u64 {
    mir! {
        let temp: u64;
        { StorageLive(temp); temp = 3; Goto(parent) }
        parent = { match q { 1 => one, 2 => two, _ => fallback } }
        one = { match x { 1 => ret1, _ => fallback } }
        two = { match x { 2 => ret2, _ => fallback } }
        ret1 = { RET = 100; StorageDead(temp); Return() }
        ret2 = { RET = 200; StorageDead(temp); Return() }
        fallback = { RET = Move(temp); StorageDead(temp); Return() }
    }
}
