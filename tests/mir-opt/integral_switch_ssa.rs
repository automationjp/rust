//@ test-mir-pass: SimplifyComparisonIntegral

// A call result has a single definition, so switch directly on that value.
// CHECK-LABEL: fn returned(
// CHECK: [[VALUE:_[0-9]+]] = move {{_[0-9]+}}() ->
// CHECK: = Eq(copy [[VALUE]], const 3_u8);
// CHECK: switchInt(copy [[VALUE]]) -> [3:
pub fn returned(f: fn() -> u8) -> u8 {
    if f() == 3 { 7 } else { 11 }
}

// Both predecessors assign the compared local. Keep the boolean branch.
// CHECK-LABEL: fn joined(
// CHECK: [[INPUT:_[0-9]+]] = copy _2;
// CHECK: [[INPUT]] = copy _3;
// CHECK: [[COND:_[0-9]+]] = Eq(move [[INPUT]], const 3_u8);
// CHECK: switchInt(move [[COND]]) -> [0:
pub fn joined(flag: bool, a: u8, b: u8) -> u8 {
    if (if flag { a } else { b }) == 3 { 7 } else { 11 }
}
