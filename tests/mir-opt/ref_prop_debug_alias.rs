//@ test-mir-pass: ReferencePropagation

// CHECK-LABEL: fn aliases(
// CHECK: debug a => _1;
// CHECK: debug b => _1;
// CHECK: copy (*_1);
pub fn aliases(x: &u32) -> u32 {
    let a = &*x;
    let b = &*a;
    *a + *b
}

// CHECK-LABEL: fn local(
// CHECK: debug a => [[PTR:_[0-9]+]];
// CHECK: [[PTR]] = &_1;
// CHECK: _0 = copy _1;
pub fn local(x: u32) -> u32 {
    let a = &x;
    *a
}
