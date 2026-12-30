//@ compile-flags: -Zmir-opt-level=0 -Zmir-enable-passes=+GVN,+SsaRangePropagation
#![feature(core_intrinsics)]
#![allow(internal_features)]

// CHECK-LABEL: fn assumed(
// CHECK: assume(copy _1);
// CHECK: _0 = const true;
pub unsafe fn assumed(x: bool) -> bool {
    unsafe { std::intrinsics::assume(x) };
    x
}

// CHECK-LABEL: fn division(
// CHECK: assert(!copy _6,
// CHECK: _0 = (move _3, const false);
pub fn division(x: u32, y: u32) -> (u32, bool) {
    (x / y, y == 0)
}

// CHECK-LABEL: fn toggled(
// CHECK: switchInt(copy _1)
// CHECK: _0 = const true;
// CHECK: _0 = const false;
pub fn toggled(x: bool) -> bool {
    if x { x } else { false }
}

// CHECK-LABEL: fn straight_line(
// CHECK: _0 = (copy _1, copy _2);
pub fn straight_line(x: u32, y: u32) -> (u32, u32) {
    (x, y)
}

// CHECK-LABEL: fn pre_call(
// CHECK: copy _2() ->
// CHECK: _0 = copy _1;
pub fn pre_call(x: bool, f: fn()) -> bool {
    f();
    x
}
