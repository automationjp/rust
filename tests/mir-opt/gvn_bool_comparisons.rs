//@ test-mir-pass: GVN

// CHECK-LABEL: fn eq_true(
// CHECK: _0 = copy _1;
pub fn eq_true(x: bool) -> bool {
    x == true
}

// CHECK-LABEL: fn ne_false(
// CHECK: _0 = copy _1;
pub fn ne_false(x: bool) -> bool {
    false != x
}

// CHECK-LABEL: fn predicate(
// CHECK: [[PRED:_[0-9]+]] = Eq(
// CHECK: _0 = copy [[PRED]];
pub fn predicate(x: usize) -> bool {
    (x == 0) != false
}

// CHECK-LABEL: fn keep_call(
// CHECK: [[RESULT:_[0-9]+]] = copy _1() ->
// CHECK: _0 = copy [[RESULT]];
pub fn keep_call(f: fn() -> bool) -> bool {
    true == f()
}

// CHECK-LABEL: fn keep_check(
// CHECK: assert({{.*}}by zero
// CHECK: [[PRED:_[0-9]+]] = Lt(
// CHECK: _0 = copy [[PRED]];
pub fn keep_check(x: u8, d: u8) -> bool {
    (x / d < 2) == true
}

// CHECK-LABEL: fn eq_false(
// CHECK: _0 = Eq(
pub fn eq_false(x: bool) -> bool {
    x == false
}

// CHECK-LABEL: fn ne_true(
// CHECK: _0 = Ne(
pub fn ne_true(x: bool) -> bool {
    true != x
}

// CHECK-LABEL: fn integer(
// CHECK: _0 = Ne(
pub fn integer(x: u8) -> bool {
    x != 0
}

// CHECK-LABEL: fn dynamic(
// CHECK: _0 = Eq(
pub fn dynamic(x: bool, y: bool) -> bool {
    x == y
}
