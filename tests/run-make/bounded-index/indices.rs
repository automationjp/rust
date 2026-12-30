use std::hint::black_box;

pub fn remainder(xs: &[u8], i: usize) -> u8 {
    if xs.len() >= 10 { xs[i % 10] } else { 0 }
}

pub fn masked(xs: &[u8], i: usize) -> u8 {
    if xs.len() >= 16 { xs[13 & i] } else { 0 }
}

pub fn quotient(xs: &[u8], i: usize) -> u8 {
    if i < 40 && xs.len() >= 10 { xs[i / 4] } else { 0 }
}

pub fn shifted(xs: &[u8], i: usize) -> u8 {
    if i < 40 && xs.len() >= 10 { xs[i >> 2u8] } else { 0 }
}

pub fn shift_edge(xs: &[u8], i: usize) -> u8 {
    if i <= 40 && xs.len() >= 10 { xs[i >> 2u8] } else { 0 }
}

pub fn variable_shift(xs: &[u8], i: usize, n: u8) -> u8 {
    if i < 40 && xs.len() >= 10 { xs[i >> n] } else { 0 }
}

pub fn before_guard(xs: &[u8], i: usize) -> u8 {
    let index = i % 10;
    if xs.len() >= 10 { xs[index] } else { 0 }
}

pub fn short(xs: &[u8], i: usize) -> u8 {
    if xs.len() >= 9 { xs[i % 10] } else { 0 }
}

pub fn wide(xs: &[u8], i: usize) -> u8 {
    if i <= 40 && xs.len() >= 10 { xs[i / 4] } else { 0 }
}

pub fn divisor(xs: &[u8], i: usize, n: usize) -> u8 {
    if xs.len() >= 10 { xs[i % n] } else { 0 }
}

fn main() {
    let data = black_box([1u8, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]);
    match std::env::args().nth(1).as_deref() {
        Some("short") => {
            black_box(short(black_box(&data[..9]), 9));
        }
        Some("wide") => {
            black_box(wide(black_box(&data[..10]), 40));
        }
        Some("shift_edge") => {
            black_box(shift_edge(black_box(&data[..10]), 40));
        }
        Some("variable_shift") => {
            black_box(variable_shift(black_box(&data[..10]), 20, black_box(1)));
        }
        Some("zero") => {
            black_box(divisor(black_box(&data), 1, black_box(0)));
        }
        Some("dynamic") => {
            black_box(divisor(black_box(&data), 16, black_box(17)));
        }
        None => {
            for len in 0..=data.len() {
                let slice = black_box(&data[..len]);
                for i in (0..=255).chain([usize::MAX]) {
                    let expected = if len >= 10 { 1 + (i % 10) as u8 } else { 0 };
                    assert_eq!(remainder(slice, i), expected);
                    assert_eq!(before_guard(slice, i), expected);
                    assert_eq!(divisor(slice, i, 10), expected);
                    let expected = if len >= 16 { 1 + (i as u8 & 13) } else { 0 };
                    assert_eq!(masked(slice, i), expected);
                    let expected = if i < 40 && len >= 10 { 1 + (i >> 2) as u8 } else { 0 };
                    assert_eq!(quotient(slice, i), expected);
                    let expected = if i < 40 && len >= 10 { 1 + (i / 4) as u8 } else { 0 };
                    assert_eq!(shifted(slice, i), expected);
                    assert_eq!(variable_shift(slice, i, 2), expected);
                }
            }
        }
        _ => unreachable!(),
    }
}
