//@ test-mir-pass: ReferencePropagation

#![feature(custom_mir, core_intrinsics)]
#![allow(internal_features)]

use std::intrinsics::mir::*;

// The type of a moved field, rather than its containing tuple, determines
// whether the initial walk must turn the move into a copy.
// CHECK-LABEL: fn arguments(
// CHECK: _0 = copy _2(copy (_1.0: &u32), move (_1.1: u32))
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn arguments(x: (&u32, u32), f: fn(&u32, u32) -> u32) -> u32 {
    mir! {
        {
            Call(RET = f(Move(x.0), Move(x.1)), ReturnTo(exit), UnwindContinue())
        }
        exit = { Return() }
    }
}

// Visit the entire right hand side even with a projected destination.
// CHECK-LABEL: fn aggregate(
// CHECK: {{.*}} = (copy (_1.0: &u32), move (_1.1: u32));
#[custom_mir(dialect = "runtime", phase = "post-cleanup")]
pub fn aggregate<'a>(x: (&'a u32, u32), out: &mut (&'a u32, u32)) {
    mir! {
        {
            *out = (Move(x.0), Move(x.1));
            Return()
        }
    }
}
