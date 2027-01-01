//@ test-mir-pass: SsaRangePropagation
//@ compile-flags: -Coverflow-checks=off

// CHECK-LABEL: fn low_byte(
// CHECK: as u8 (IntToInt);
// CHECK: [[OK:_[0-9]+]] = const true;
// CHECK: assert(move [[OK]],
pub fn low_byte(x: u16, table: &[u32; 8]) -> u32 {
    table[(((x & 7) | 256) as u8) as usize]
}

// CHECK-LABEL: fn crosses_zero(
// CHECK: as u8 (IntToInt);
// CHECK: [[CHECKED:_[0-9]+]] = Lt(
// CHECK: assert(move [[CHECKED]],
pub fn crosses_zero(x: u16, table: &[u32; 8]) -> u32 {
    table[(((x & 7) + 254) as u8) as usize]
}

// CHECK-LABEL: fn whole_period(
// CHECK: as u8 (IntToInt);
// CHECK: [[TEST:_[0-9]+]] = Lt(
// CHECK: assert(move [[TEST]],
pub fn whole_period(x: u16, table: &[u32; 8]) -> u32 {
    table[(((x % 257) + 256) as u8) as usize]
}
