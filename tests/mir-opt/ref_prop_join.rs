//@ test-mir-pass: ReferencePropagation

// CHECK-LABEL: fn both_arms(
// CHECK: switchInt(
// CHECK-DAG: = copy (_1.0: u32);
// CHECK-DAG: = copy (_1.1: u32);
pub fn both_arms(pair: (u32, u32), choose: bool) -> u32 {
    let x = &pair.0;
    let y = &pair.1;
    if choose { *x } else { *y }
}

// CHECK-LABEL: fn join(
// CHECK: switchInt(
// CHECK-DAG: [[PTR:_[0-9]+]] = &_1;
// CHECK-DAG: = &_2;
// CHECK: _0 = copy (*[[PTR]]);
pub fn join(x: u32, y: u32, choose: bool) -> u32 {
    let ptr = if choose { &x } else { &y };
    *ptr
}
