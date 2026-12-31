//@ test-mir-pass: SsaRangePropagation

// CHECK-LABEL: fn shared(
// CHECK: switchInt(copy _1) -> [1: [[SHARED:bb[0-9]+]], 3: [[SHARED]], 7:
// CHECK: = const 7_u8;
// CHECK: [[SHARED]]: {
// CHECK: _0 = copy _1;
pub fn shared(x: u8) -> u8 {
    match x {
        1 | 3 => x,
        7 => x.wrapping_add(2),
        _ => 42,
    }
}

// CHECK-LABEL: fn fallback(
// CHECK: switchInt(copy _1) -> [2: [[TWO:bb[0-9]+]], 7: [[SEVEN:bb[0-9]+]],
// CHECK-SAME: otherwise: [[REST:bb[0-9]+]]];
// CHECK-DAG: [[TWO]]: {{\{[[:space:]]+}}_0 = const 2_u8;
// CHECK-DAG: [[SEVEN]]: {{\{[[:space:]]+}}_0 = const 42_u8;
// CHECK-DAG: [[REST]]: {{\{[[:space:]]+}}_0 = copy _1;
pub fn fallback(x: u8) -> u8 {
    match x {
        2 => x,
        7 => 42,
        _ => x,
    }
}

// CHECK-LABEL: fn distinct(
// CHECK: switchInt(copy _1) -> [1: [[ONE:bb[0-9]+]], 5: [[FIVE:bb[0-9]+]],
// CHECK-SAME: otherwise: [[ZERO:bb[0-9]+]]];
// CHECK-DAG: [[ONE]]: {{\{[[:space:]]+}}_0 = const 1_u8;
// CHECK-DAG: [[FIVE]]: {{\{[[:space:]]+}}_0 = const 5_u8;
// CHECK-DAG: [[ZERO]]: {{\{[[:space:]]+}}_0 = const 0_u8;
pub fn distinct(x: u8) -> u8 {
    match x {
        1 => x,
        5 => x,
        _ => 0,
    }
}
