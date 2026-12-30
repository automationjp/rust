//@ test-mir-pass: GVN

// CHECK-LABEL: fn passthrough(
// CHECK: _0 = copy _1;
pub fn passthrough(x: u32) -> u32 {
    x
}

// CHECK-LABEL: fn no_reuse(
// CHECK: _0 = const 7_i32;
pub fn no_reuse() -> i32 {
    7
}

// CHECK-LABEL: fn in_scope(
// CHECK: StorageLive(_3);
// CHECK: _3 = BitXor(
// CHECK: _0 = (copy _3, copy _3);
// CHECK: StorageDead(_3);
pub fn in_scope(x: u32, y: u32) -> (u32, u32) {
    let a = x ^ y;
    (a, x ^ y)
}

// CHECK-LABEL: fn out_of_scope(
// CHECK-NOT: StorageLive(_4);
// CHECK: _4 = BitXor(
// CHECK-NOT: StorageDead(_4);
// CHECK: _0 = (copy _4, copy _4);
// CHECK: return;
pub fn out_of_scope(x: u32, y: u32) -> (u32, u32) {
    let a = {
        let z = x ^ y;
        z
    };
    (a, x ^ y)
}
