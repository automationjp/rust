//@ test-mir-pass: ReferencePropagation

// Arguments have no storage markers.
// CHECK-LABEL: fn parameter(
// CHECK: _0 = copy _1;
pub fn parameter(x: u32) -> u32 {
    let r = &x;
    *r
}

// A temporary with storage markers still needs a liveness check.
// CHECK-LABEL: fn local(
// CHECK: StorageLive([[Y:_[0-9]+]]);
// CHECK: [[Y]] = BitXor(
// CHECK: _0 = copy [[Y]];
// CHECK: StorageDead([[Y]]);
pub fn local(x: u32) -> u32 {
    let y = x ^ 7;
    let r = &y;
    *r
}

// The reference can point to either local. Keep the dereference.
// CHECK-LABEL: fn choose(
// CHECK: _0 = copy (*{{_[0-9]+}});
pub fn choose(x: u32, flag: bool) -> u32 {
    let y;
    let r = if flag {
        y = x ^ 3;
        &y
    } else {
        &x
    };
    *r
}
