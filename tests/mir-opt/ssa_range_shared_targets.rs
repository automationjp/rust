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
// CHECK: _0 = copy _1;
// CHECK: _0 = const 2_u8;
pub fn fallback(x: u8) -> u8 {
    match x {
        2 => x,
        7 => 42,
        _ => x,
    }
}

// CHECK-LABEL: fn distinct(
// CHECK-DAG: _0 = const 1_u8;
// CHECK-DAG: _0 = const 5_u8;
pub fn distinct(x: u8) -> u8 {
    match x {
        1 => x,
        5 => x,
        _ => 0,
    }
}
