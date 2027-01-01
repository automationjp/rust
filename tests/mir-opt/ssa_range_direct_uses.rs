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

// Call returns must still count as definitions without an assignment-order list.
// CHECK-LABEL: fn call_result(
// CHECK: [[X:_[0-9]+]] = move {{_[0-9]+}}() -> [return:
// CHECK: switchInt(copy [[X]]) -> [1: [[RETURNED:bb[0-9]+]], 4:
// CHECK: [[RETURNED]]: {
// CHECK: _0 = const 1_u8;
pub fn call_result(f: fn() -> u8) -> u8 {
    let x = f();
    match x {
        1 => x,
        4 => 11,
        _ => 9,
    }
}

// A store to an argument invalidates the range established by the switch.
// CHECK-LABEL: fn reassigned(
// CHECK: switchInt(copy _1) -> [1: [[WRITE:bb[0-9]+]], 4:
// CHECK: [[WRITE]]: {
// CHECK: _1 = move
// CHECK: _0 = copy _1;
pub fn reassigned(mut x: u8, y: u8) -> u8 {
    match x {
        1 => {
            x = y;
            x
        }
        4 => 11,
        _ => 9,
    }
}

// A non-singleton range can settle a comparison. The switch then supplies
// the first singleton, which must still replace the operand in its arm.
// CHECK-LABEL: fn narrowed_then_constant(
// CHECK: = BitAnd(
// CHECK: = const true;
// CHECK: switchInt(copy _1) -> [3: [[THREE:bb[0-9]+]], 4:
// CHECK: [[THREE]]: {
// CHECK: = const 3_u8;
pub fn narrowed_then_constant(x: u8) -> (bool, u8) {
    let in_bounds = (x & 7) < 8;
    let value = match x {
        3 => x,
        4 => 11,
        _ => 9,
    };
    (in_bounds, value)
}

// The three facts about x exceed the inline capacity. Check that all are
// retained and none applies to the fallback.
// CHECK-LABEL: fn independent_arms(
// CHECK: switchInt(copy _1) -> [1: [[ONE:bb[0-9]+]], 4: [[FOUR:bb[0-9]+]],
// CHECK-SAME: 7: [[SEVEN:bb[0-9]+]], otherwise: [[REST:bb[0-9]+]]]
// CHECK: [[REST]]: {
// CHECK: _0 = copy _1;
// CHECK: [[SEVEN]]: {
// CHECK: = const 7_u8;
// CHECK: [[FOUR]]: {
// CHECK: = const 4_u8;
// CHECK: [[ONE]]: {
// CHECK: _0 = const 1_u8;
pub fn independent_arms(x: u8) -> u8 {
    match x {
        1 => x,
        4 => x ^ 2,
        7 => x ^ 3,
        _ => x,
    }
}
