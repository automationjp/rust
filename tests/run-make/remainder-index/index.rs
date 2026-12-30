use std::hint::black_box;

pub fn ring(xs: &[u32], i: usize) -> u32 {
    xs[i % xs.len()]
}

pub fn independent(xs: &[u32], i: usize, n: usize) -> u32 {
    xs[i % n]
}

fn main() {
    let values = [11, 17, 23, 41, 43, 61, 71];
    match std::env::args().nth(1).as_deref() {
        Some("empty") => {
            black_box(ring(black_box(&[]), 1));
        }
        Some("short") => {
            black_box(independent(black_box(&values[..2]), 2, 3));
        }
        None => {
            for len in 1..=values.len() {
                let xs = black_box(&values[..len]);
                for (i, &expected) in xs.iter().cycle().take(1024).enumerate() {
                    assert_eq!(ring(xs, black_box(i)), expected);
                }
                assert_eq!(ring(xs, black_box(usize::MAX)), xs[usize::MAX % len]);
            }
        }
        _ => unreachable!(),
    }
}
