//@ test-mir-pass: SimplifyComparisonIntegral

// CHECK-LABEL: fn negative(
// CHECK: switchInt(copy _3) -> [254: bb1, otherwise: bb2];
pub fn negative(x: i8) -> u8 {
    if x == -2 { 21 } else { 34 }
}

// CHECK-LABEL: fn letter(
// CHECK: switchInt(copy _3) -> [12354: bb2, otherwise: bb1];
pub fn letter(x: char) -> u8 {
    if 'あ' != x { 21 } else { 34 }
}

// CHECK-LABEL: fn wide(
// CHECK: switchInt(copy _3) -> [170141183460469231731687303715884105729: bb1, otherwise: bb2];
pub fn wide(x: u128) -> u8 {
    if x == 0x80000000000000000000000000000001 { 21 } else { 34 }
}

// CHECK-LABEL: fn inverted(
// CHECK: switchInt(copy _3) -> [4294967295: bb1, otherwise: bb2];
pub fn inverted(x: i32) -> u8 {
    if !(x == -1) { 21 } else { 34 }
}

// CHECK-LABEL: fn dynamic(
// CHECK: switchInt(move _3) -> [0: bb2, otherwise: bb1];
pub fn dynamic(x: usize, y: usize) -> u8 {
    if x != y { 21 } else { 34 }
}
