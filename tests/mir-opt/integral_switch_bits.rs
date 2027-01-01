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

// CHECK-LABEL: fn flags(
// CHECK: switchInt(move _2) -> [0: bb2, otherwise: bb1];
pub fn flags(x: bool) -> u8 {
    if x { 7 } else { 9 }
}

// CHECK-LABEL: fn wide_switch(
// CHECK: switchInt(copy _1) -> [0: bb3, 1: bb2, otherwise: bb1];
pub fn wide_switch(x: u8) -> u8 {
    match x {
        0 => 7,
        1 => 8,
        _ => 9,
    }
}

// CHECK-LABEL: fn two(
// CHECK: switchInt(copy _4) -> [2: bb1, otherwise: bb2];
// CHECK: switchInt(copy _6) -> [3: bb4, otherwise: bb3];
pub fn two(x: u8, y: u8) -> u8 {
    if x == 2 {
        7
    } else if y != 3 {
        9
    } else {
        21
    }
}

// CHECK-LABEL: fn signed_min(
// CHECK: switchInt(copy _3) -> [128: bb1, otherwise: bb2];
pub fn signed_min(x: i8) -> u8 {
    if x < -127 { 21 } else { 34 }
}

// CHECK-LABEL: fn signed_max(
// CHECK: switchInt(copy _3) -> [32767: bb2, otherwise: bb1];
pub fn signed_max(x: i16) -> u8 {
    if 32767 > x { 21 } else { 34 }
}

// CHECK-LABEL: fn signed_wide(
// CHECK: switchInt(copy _3) -> [170141183460469231731687303715884105728: bb2, otherwise: bb1];
pub fn signed_wide(x: i128) -> u8 {
    if x > -170141183460469231731687303715884105728 { 21 } else { 34 }
}

// CHECK-LABEL: fn last_scalar(
// CHECK: switchInt(copy _3) -> [1114111: bb1, otherwise: bb2];
pub fn last_scalar(x: char) -> u8 {
    if '\u{10fffe}' < x { 21 } else { 34 }
}

// CHECK-LABEL: fn first_scalar(
// CHECK: switchInt(copy _3) -> [0: bb2, otherwise: bb1];
pub fn first_scalar(x: char) -> u8 {
    if x >= '\u{1}' { 21 } else { 34 }
}

// CHECK-LABEL: fn signed_middle(
// CHECK: switchInt(move _2) -> [0: bb2, otherwise: bb1];
pub fn signed_middle(x: i8) -> u8 {
    if x < 1 { 21 } else { 34 }
}

// CHECK-LABEL: fn near_surrogate(
// CHECK: switchInt(move _2) -> [0: bb2, otherwise: bb1];
pub fn near_surrogate(x: char) -> u8 {
    if x < '\u{e000}' { 21 } else { 34 }
}
