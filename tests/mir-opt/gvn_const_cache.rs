//@ test-mir-pass: GVN

// CHECK-LABEL: fn unknown(
// CHECK: _2 = BitXor(copy _1, const 13_u32);
// CHECK: _0 = (copy _2, copy _2);
pub fn unknown(x: u32) -> (u32, u32) {
    (x ^ 13, x ^ 13)
}

// CHECK-LABEL: fn pair(
// CHECK: _0 = const 2_u16;
pub fn pair() -> u16 {
    let p = (17u16, 19u16);
    p.0 ^ p.1
}

// A tuple that cannot be materialized as a scalar pair can still expose
// constant fields and the original argument through projections.
// CHECK-LABEL: fn mixed(
// CHECK: _0 = const 17_u32;
pub fn mixed(x: u32) -> u32 {
    let p = (21u32, x, 4u32);
    p.0 ^ p.2
}

// CHECK-LABEL: fn projected(
// CHECK: _0 = copy _1;
pub fn projected(x: u64) -> u64 {
    let p = (x, 123u64, 42u64);
    p.0
}

// CHECK-LABEL: fn zst(
// CHECK: _0 = const ((), ());
pub fn zst() -> ((), ()) {
    ((), ())
}

// CHECK-LABEL: fn indexed(
// CHECK: _0 = const 11_u32;
pub fn indexed(x: u32) -> u32 {
    let a = [x, 11u32, 19u32];
    a[1]
}
