//@ test-mir-pass: SsaRangePropagation

// Copy-class analysis discounts the assignment to y. This pass can
// replace its source, so the second direct use must still count.
// CHECK-LABEL: fn copy_in_arm(
// CHECK: switchInt(copy _1) -> [1: [[HIT:bb[0-9]+]], 4:
// CHECK: [[HIT]]: {
// CHECK: [[COPIED:_[0-9]+]] = const 1_u8;
// CHECK: = copy [[COPIED]];
pub fn copy_in_arm(x: u8) -> u8 {
    match x {
        1 => {
            let y = x;
            y ^ 2
        }
        4 => 7,
        _ => 0,
    }
}

// CHECK-LABEL: fn shared(
// CHECK: switchInt(copy _1) -> [1: [[GROUP:bb[0-9]+]], 3: [[GROUP]],
// CHECK: [[GROUP]]: {
// CHECK: = copy _1;
pub fn shared(x: u8) -> u8 {
    match x {
        1 | 3 => {
            let y = x;
            y ^ 2
        }
        7 => 9,
        _ => 42,
    }
}

// CHECK-LABEL: fn projection(
// CHECK: switchInt(copy (_1.0: u8))
// CHECK-DAG: _0 = copy (_1.1: u8);
// CHECK-DAG: _0 = const 1_u8;
pub fn projection(x: (u8, u8)) -> u8 {
    match x.0 {
        1 => x.0,
        2 => x.1,
        _ => 0,
    }
}

// CHECK-LABEL: fn single(
// CHECK: switchInt(move
// CHECK-DAG: _0 = copy _2;
// CHECK-DAG: _0 = const 0_u8;
pub fn single(x: bool, y: u8) -> u8 {
    if x { y } else { 0 }
}
