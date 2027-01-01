//@ test-mir-pass: GVN

// Reassigning the base before taking its address makes it non-SSA.
// CHECK-LABEL: fn reassigned(
// CHECK: _1 = copy _2;
// CHECK: = &raw const (_1.1: u32);
pub fn reassigned(mut x: (u32, u32), new: (u32, u32)) {
    std::hint::black_box(x);
    x = new;
    std::hint::black_box(&raw const x.1);
}

// Failure to number a base must not prevent GVN from simplifying a later
// borrow from the SSA argument.
// CHECK-LABEL: fn second_borrow(
// CHECK: _1 = copy _2;
// CHECK: = &(_1.0: u32);
// CHECK: _0 = copy (_2.1: u32);
pub fn second_borrow(mut x: (u32, u32), new: (u32, u32)) -> u32 {
    std::hint::black_box(x);
    x = new;
    std::hint::black_box(&x.0);
    let field = &new.1;
    *field
}
