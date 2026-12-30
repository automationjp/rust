//@ test-mir-pass: GVN

// CHECK-LABEL: fn roundtrip(
// CHECK: _0 = copy _1;
pub fn roundtrip(x: u8) -> u8 {
    x as u32 as u8
}

// CHECK-LABEL: fn widen(
// CHECK: _0 = copy _1 as u64 (IntToInt);
pub fn widen(x: u8) -> u64 {
    x as u16 as u64
}

// CHECK-LABEL: fn contract(
// CHECK: _0 = copy _1 as u8 (IntToInt);
pub fn contract(x: u64) -> u8 {
    x as u32 as u8
}

// CHECK-LABEL: fn peak(
// CHECK: _0 = copy _1 as u32 (IntToInt);
pub fn peak(x: u16) -> u32 {
    x as u128 as u32
}

// CHECK-LABEL: fn pointer(
// CHECK: _0 = copy _1;
pub fn pointer(x: u8) -> u8 {
    x as usize as u8
}

// CHECK-LABEL: fn valley(
// CHECK: _0 = move _2 as u16 (IntToInt);
pub fn valley(x: u32) -> u16 {
    x as u8 as u16
}

// CHECK-LABEL: fn signed(
// CHECK: _0 = move _2 as u32 (IntToInt);
pub fn signed(x: u8) -> u32 {
    x as i8 as u32
}

// CHECK-LABEL: fn multiple(
// CHECK: _0 = copy _1;
pub fn multiple(x: u16) -> u16 {
    x as u32 as u128 as u64 as u16
}

// CHECK-LABEL: fn fits_byte(
// CHECK: _0 = const true;
pub fn fits_byte(x: u8) -> bool {
    (x as u32) <= 255
}

// CHECK-LABEL: fn exceeds_byte(
// CHECK: _0 = const false;
pub fn exceeds_byte(x: u8) -> bool {
    256 <= (x as u64)
}

// CHECK-LABEL: fn exact_boundary(
// CHECK: _0 = Lt(
pub fn exact_boundary(x: u8) -> bool {
    (x as u16) < 255
}

// CHECK-LABEL: fn sign_extended(
// CHECK: _0 = Le(
pub fn sign_extended(x: i8) -> bool {
    (x as u32) <= 255
}
