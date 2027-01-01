//@ test-mir-pass: SsaRangePropagation

macro_rules! duplicate {
    ([$head:tt $($tail:tt)*] $($x:expr),*) => {
        duplicate!([$($tail)*] $($x,)* $($x),*)
    };
    ([] $($x:expr),*) => { [$($x),*] };
}

// 256 array inputs plus the discriminant must not wrap to a single use.
// CHECK-LABEL: fn many_reads(
// CHECK: switchInt(copy _1)
// CHECK-COUNT-256: = const 1_u8;
pub fn many_reads(x: u8) -> [u8; 512] {
    match x {
        1 => duplicate!([a b c d e f g h] x, 0),
        4 => [7; 512],
        _ => [0; 512],
    }
}
