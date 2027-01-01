//@ test-mir-pass: SsaRangePropagation
//@ compile-flags: -Coverflow-checks=off

// CHECK-LABEL: fn bucket(
// CHECK: = Add(
// CHECK: [[SUM:_[0-9]+]] = const true;
// CHECK: switchInt({{(copy|move)}} [[SUM]])
pub fn bucket(x: u8, y: u8) -> bool {
    if ((x & 15) + (y & 7)) <= 22 { true } else { x == 11 }
}

// CHECK-LABEL: fn distance(
// CHECK: = Sub(
// CHECK: [[SUB:_[0-9]+]] = const true;
// CHECK: switchInt({{(copy|move)}} [[SUB]])
pub fn distance(x: u8, y: u8) -> bool {
    if (((x & 15) + 64) - (y & 7)) >= 57 { true } else { y == 12 }
}

// CHECK-LABEL: fn tile(
// CHECK: = Mul(
// CHECK: [[MUL:_[0-9]+]] = const true;
// CHECK: switchInt({{(copy|move)}} [[MUL]])
pub fn tile(x: u8, y: u8) -> bool {
    if ((x & 15) * (y & 15)) < 226 { true } else { x == 1 }
}

// CHECK-LABEL: fn carry(
// CHECK: = Add(
// CHECK: [[SUM:_[0-9]+]] = Ge(
// CHECK: switchInt({{(copy|move)}} [[SUM]])
pub fn carry(x: u8, y: u8) -> bool {
    if (((x & 15) + 240) + (y & 1)) >= 240 { true } else { x == 1 }
}

// CHECK-LABEL: fn borrow(
// CHECK: = Sub(
// CHECK: [[SUB:_[0-9]+]] = Le(
// CHECK: switchInt({{(copy|move)}} [[SUB]])
pub fn borrow(x: u8, y: u8) -> bool {
    if ((x & 15) - (y & 7)) <= 15 { true } else { x == 1 }
}

// CHECK-LABEL: fn overflow(
// CHECK: = Mul(
// CHECK: [[MUL:_[0-9]+]] = Lt(
// CHECK: switchInt({{(copy|move)}} [[MUL]])
pub fn overflow(x: u8, y: u8) -> bool {
    if ((x & 31) * (y & 15)) < 201 { true } else { x == 1 }
}

// CHECK-LABEL: fn grid(
// CHECK: [[OK:_[0-9]+]] = const true;
// CHECK: assert(move [[OK]],
pub fn grid(row: usize, col: usize, t: &[u32; 64]) -> u32 {
    t[((row & 7) << 3) + (col & 7)]
}

// CHECK-LABEL: fn short_grid(
// CHECK: [[CHECK:_[0-9]+]] = Lt({{.*}}, const 63_usize);
// CHECK: assert(move [[CHECK]],
pub fn short_grid(row: usize, col: usize, t: &[u32; 63]) -> u32 {
    t[((row & 7) << 3) + (col & 7)]
}
