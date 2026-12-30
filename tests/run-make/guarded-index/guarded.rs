use std::hint::black_box;

pub fn guarded(xs: &[u8]) -> u8 {
    if xs.len() < 8 { 0 } else { xs[6] }
}

pub fn insufficient(xs: &[u8]) -> u8 {
    if xs.len() < 6 { 0 } else { xs[6] }
}

pub fn unrelated(xs: &[u8], ys: &[u8]) -> u8 {
    if xs.len() < 8 { 0 } else { ys[6] }
}

pub fn window(xs: &[u8], i: usize) -> u8 {
    if i >= 4 || xs.len() < 4 { 0 } else { xs[i] }
}

pub fn overlap(xs: &[u8], i: usize) -> u8 {
    if i >= 5 || xs.len() < 4 { 0 } else { xs[i] }
}

pub fn descending(xs: &[u8]) -> (u8, u8) {
    (xs[6], xs[3])
}

pub fn ascending(xs: &[u8]) -> (u8, u8) {
    (xs[3], xs[6])
}

pub fn optional_first(xs: &[u8], flag: bool) -> u8 {
    if flag {
        black_box(xs[6]);
    }
    xs[3]
}

fn main() {
    let bytes = black_box([13, 7, 23, 29, 17, 11, 19, 41, 37]);
    match std::env::args().nth(1).as_deref() {
        Some("short") => {
            black_box(insufficient(black_box(&bytes[..6])));
        }
        Some("other") => {
            black_box(unrelated(black_box(&bytes), black_box(&bytes[..6])));
        }
        Some("overlap") => {
            black_box(overlap(black_box(&bytes[..4]), black_box(4)));
        }
        Some("first") => {
            black_box(descending(black_box(&bytes[..4])));
        }
        Some("second") => {
            black_box(ascending(black_box(&bytes[..4])));
        }
        Some("skipped") => {
            black_box(optional_first(black_box(&bytes[..3]), black_box(false)));
        }
        None => {
            for n in 0..=bytes.len() {
                let xs = black_box(&bytes[..n]);
                let expected = if n >= 8 { 19 } else { 0 };
                assert_eq!(guarded(xs), expected);
                assert_eq!(unrelated(xs, &bytes), expected);
                if n >= 7 {
                    assert_eq!(descending(xs), (19, 29));
                    assert_eq!(ascending(xs), (29, 19));
                    assert_eq!(optional_first(xs, true), 29);
                }
                if n >= 4 {
                    assert_eq!(optional_first(xs, false), 29);
                }
                if n != 6 {
                    assert_eq!(insufficient(xs), if n >= 7 { 19 } else { 0 });
                }
                for i in (0..10).chain([usize::MAX]) {
                    let expected = if n >= 4 && i < 4 { bytes[i] } else { 0 };
                    assert_eq!(window(xs, black_box(i)), expected);
                    if (n, i) != (4, 4) {
                        let expected = if n >= 4 && i < 5 { bytes[i] } else { 0 };
                        assert_eq!(overlap(xs, black_box(i)), expected);
                    }
                }
            }
        }
        _ => unreachable!(),
    }
}
