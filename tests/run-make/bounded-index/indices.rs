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

pub fn widened(xs: &[u8], i: u8) -> u8 {
    if xs.len() >= 256 { xs[i as usize] } else { 0 }
}

pub fn widened_guard(xs: &[u8], i: u8) -> u8 {
    if i < 10 && xs.len() >= 10 { xs[i as usize] } else { 0 }
}

pub fn widened_edge(xs: &[u8], i: u8) -> u8 {
    if i <= 10 && xs.len() >= 10 { xs[i as usize] } else { 0 }
}

pub fn signed_input(xs: &[u8], i: i8) -> u8 {
    if xs.len() >= 256 { xs[i as usize] } else { 0 }
}

pub fn truncated(xs: &[u8], i: u128) -> u8 {
    if i >= (1u128 << 96) && xs.len() >= 10 { xs[i as usize] } else { 0 }
}

pub fn plus(xs: &[u8], i: usize) -> u8 {
    if i < 10 && xs.len() >= 12 { xs[i + 2] } else { 0 }
}

pub fn minus(xs: &[u8], i: usize) -> u8 {
    if i >= 2 && i < 12 && xs.len() >= 10 { xs[i - 2] } else { 0 }
}

pub fn complement(xs: &[u8], sum: usize) -> u8 {
    if xs.len() >= 12 { xs[11 - sum % 11] } else { 0 }
}

pub fn plus_edge(xs: &[u8], i: usize) -> u8 {
    if i <= 10 && xs.len() >= 12 { xs[2 + i] } else { 0 }
}

pub fn underflow(xs: &[u8], i: usize) -> u8 {
    if i < 12 && xs.len() >= 10 { xs[i.wrapping_sub(2)] } else { 0 }
}

pub fn reverse_underflow(xs: &[u8], i: usize) -> u8 {
    if xs.len() >= 11 { xs[10usize.wrapping_sub(i % 12)] } else { 0 }
}

pub fn byte_wrap(xs: &[u8], i: u8) -> u8 {
    if i >= 240 && xs.len() == 16 { xs[i.wrapping_add(10) as usize] } else { 0 }
}

pub fn signed_offset(xs: &[u8], i: i8) -> u8 {
    if i < 10 && xs.len() >= 12 { xs[(i + 2) as usize] } else { 0 }
}

pub fn variable_offset(xs: &[u8], i: usize, n: usize) -> u8 {
    if i < 10 && xs.len() >= 12 { xs[i + n] } else { 0 }
}

pub fn byte_complement(xs: &[u8], sum: u8) -> u8 {
    if xs.len() >= 12 { xs[(11 - sum % 11) as usize] } else { 0 }
}

pub fn divided_remainder(xs: &[u8], i: usize) -> u8 {
    if xs.len() >= 10 { xs[(i % 40) / 4] } else { 0 }
}

pub fn shifted_remainder(xs: &[u8], i: usize) -> u8 {
    if xs.len() >= 10 { xs[(i % 40) >> 2] } else { 0 }
}

pub fn masked_remainder(xs: &[u8], i: usize) -> u8 {
    if xs.len() >= 10 { xs[(i % 10) & 13] } else { 0 }
}

pub fn byte_complement_edge(xs: &[u8], sum: u8) -> u8 {
    if xs.len() >= 11 { xs[(11 - sum % 11) as usize] } else { 0 }
}

pub fn divided_edge(xs: &[u8], i: usize) -> u8 {
    if xs.len() >= 10 { xs[(i % 41) / 4] } else { 0 }
}

pub fn signed_remainder(xs: &[u8], i: i8) -> u8 {
    if xs.len() >= 11 { xs[(i % 11) as usize] } else { 0 }
}

pub fn within_quotient(xs: &[u8], i: usize) -> u8 {
    if i >= 10 && i < 18 && xs.len() >= 8 { xs[i % 10] } else { 0 }
}

pub fn quotient_offset(xs: &[u8], i: usize) -> u8 {
    if i >= 23 && i < 29 && xs.len() >= 6 { xs[i % 10 - 3] } else { 0 }
}

pub fn last_quotient(xs: &[u8], i: usize) -> u8 {
    if i >= usize::MAX - 5 && xs.len() >= 6 { xs[i % 8 - 2] } else { 0 }
}

pub fn quotient_edge(xs: &[u8], i: usize) -> u8 {
    if i >= 10 && i <= 18 && xs.len() >= 8 { xs[i % 10] } else { 0 }
}

pub fn quotient_cross(xs: &[u8], i: usize) -> u8 {
    if i >= 18 && i < 22 && xs.len() >= 8 { xs[i % 10] } else { 0 }
}

pub fn multiple_quotients(xs: &[u8], i: usize) -> u8 {
    if i >= 10 && i < 28 && xs.len() >= 8 { xs[i % 10] } else { 0 }
}

pub fn word_index(xs: &[u8], i: u64) -> u8 {
    if i < 10 && xs.len() >= 10 { xs[i as usize] } else { 0 }
}

pub fn narrowed_byte(xs: &[u8], i: u16) -> u8 {
    if i < 10 && xs.len() >= 10 { xs[i as u8 as usize] } else { 0 }
}

pub fn narrowed_top(xs: &[u8], i: u128) -> u8 {
    let base = usize::MAX - 5;
    if i >= base as u128 && i <= usize::MAX as u128 && xs.len() >= 6 {
        xs[i as usize - base]
    } else {
        0
    }
}

pub fn word_edge(xs: &[u8], i: u64) -> u8 {
    if i <= 10 && xs.len() >= 10 { xs[i as usize] } else { 0 }
}

pub fn truncating_byte(xs: &[u8], i: u16) -> u8 {
    if i <= 256 && xs.len() >= 10 { xs[i as u8 as usize] } else { 0 }
}

pub fn truncating_top(xs: &[u8], i: u128) -> u8 {
    let base = usize::MAX - 5;
    if i >= base as u128 && i <= usize::MAX as u128 + 1 && xs.len() >= 6 {
        xs[(i as usize).wrapping_sub(base)]
    } else {
        0
    }
}

pub fn named_remainder(i: usize) -> bool {
    let index = i % 10;
    index < 10
}

pub fn moved_remainder(i: usize) -> bool {
    10 <= i % 10
}

pub fn disjoint_indices(i: usize, j: usize) -> bool {
    i % 10 < j % 10 + 10
}

pub fn remainder_edge(i: usize) -> bool {
    i % 10 < 9
}

pub fn overlapping_indices(i: usize, j: usize) -> bool {
    i % 10 < j % 10 + 9
}

pub fn dynamic_remainder(i: usize, n: usize) -> bool {
    i % n < 10
}

pub fn shared_index(xs: &[u8], i: usize) -> u8 {
    if xs.len() < 8 {
        return 0;
    }
    match i {
        1 | 4 | 7 => xs[i],
        _ => 0,
    }
}

pub fn shared_offset(xs: &[u8], i: usize) -> u8 {
    if xs.len() < 5 {
        return 0;
    }
    match i {
        13 | 9 | 12 => xs[i - 9],
        _ => 0,
    }
}

pub fn shared_prior(xs: &[u8], i: usize) -> u8 {
    if i < 2 || xs.len() < 6 {
        return 0;
    }
    match i {
        1 | 4 | 7 => xs[i - 2],
        _ => 0,
    }
}

pub fn shared_edge(xs: &[u8], i: usize) -> u8 {
    if xs.len() < 8 {
        return 0;
    }
    match i {
        1 | 4 | 8 => xs[i],
        _ => 0,
    }
}

pub fn shared_join(xs: &[u8], i: usize, skip: bool) -> u8 {
    if !skip {
        match i {
            1 | 4 | 7 => (),
            _ => return 0,
        }
    }
    if xs.len() >= 8 { xs[i] } else { 0 }
}

pub fn shared_fallback(xs: &[u8], i: usize) -> u8 {
    match i {
        1 | 4 | 7 => (),
        3 => return 0,
        _ => (),
    }
    if xs.len() >= 8 { xs[i] } else { 0 }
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
    let bytes: [u8; 256] = black_box(std::array::from_fn(|i| i as u8));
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
        Some("widened_edge") => {
            black_box(widened_edge(black_box(&data[..10]), 10));
        }
        Some("signed_input") => {
            black_box(signed_input(black_box(&bytes), -1));
        }
        Some("truncated") => {
            black_box(truncated(black_box(&data[..10]), (1u128 << 96) + 10));
        }
        Some("plus_edge") => {
            black_box(plus_edge(black_box(&data[..12]), 10));
        }
        Some("underflow") => {
            black_box(underflow(black_box(&data[..10]), 1));
        }
        Some("reverse_underflow") => {
            black_box(reverse_underflow(black_box(&data[..11]), 11));
        }
        Some("byte_wrap") => {
            black_box(byte_wrap(black_box(&data), 240));
        }
        Some("signed_offset") => {
            black_box(signed_offset(black_box(&data[..12]), -3));
        }
        Some("variable_offset") => {
            black_box(variable_offset(black_box(&data[..12]), 9, 3));
        }
        Some("byte_complement_edge") => {
            black_box(byte_complement_edge(black_box(&data[..11]), 11));
        }
        Some("divided_edge") => {
            black_box(divided_edge(black_box(&data[..10]), 40));
        }
        Some("signed_remainder") => {
            black_box(signed_remainder(black_box(&data[..11]), -1));
        }
        Some("quotient_edge") => {
            black_box(quotient_edge(black_box(&data[..8]), 18));
        }
        Some("quotient_cross") => {
            black_box(quotient_cross(black_box(&data[..8]), 19));
        }
        Some("multiple_quotients") => {
            black_box(multiple_quotients(black_box(&data[..8]), 19));
        }
        Some("word_edge") => {
            black_box(word_edge(black_box(&data[..10]), 10));
        }
        Some("truncating_byte") => {
            black_box(truncating_byte(black_box(&data[..10]), 10));
        }
        Some("truncating_top") => {
            black_box(truncating_top(black_box(&data[..6]), usize::MAX as u128 + 1));
        }
        Some("shared_edge") => {
            black_box(shared_edge(black_box(&data[..8]), 8));
        }
        Some("shared_join") => {
            black_box(shared_join(black_box(&data[..8]), 8, black_box(true)));
        }
        Some("shared_fallback") => {
            black_box(shared_fallback(black_box(&data[..8]), 8));
        }
        Some("zero_remainder") => {
            black_box(dynamic_remainder(black_box(1), black_box(0)));
        }
        Some("zero") => {
            black_box(divisor(black_box(&data), 1, black_box(0)));
        }
        Some("dynamic") => {
            black_box(divisor(black_box(&data), 16, black_box(17)));
        }
        None => {
            for i in 246..=u8::MAX {
                assert_eq!(byte_wrap(&data, i), i - 245);
            }
            for i in 0..=u8::MAX {
                assert_eq!(widened(&bytes, i), i);
                assert_eq!(widened(&bytes[..255], i), 0);
                assert_eq!(truncated(&bytes, (1u128 << 96) + i as u128), i);
                let expected = if i < 10 { i + 1 } else { 0 };
                assert_eq!(widened_guard(&data[..10], i), expected);
                assert_eq!(widened_guard(&data[..9], i), 0);
            }
            for i in (0..=255).chain([usize::MAX]) {
                let i = black_box(i);
                assert!(named_remainder(i));
                assert!(!moved_remainder(i));
                assert_eq!(remainder_edge(i), i % 10 != 9);
                assert_eq!(dynamic_remainder(i, black_box(11)), i % 11 != 10);
                for j in 0..10 {
                    let j = black_box(j);
                    assert!(disjoint_indices(i, j));
                    assert_eq!(overlapping_indices(i, j), i % 10 != 9 || j != 0);
                }
            }
            for len in 0..=data.len() {
                let slice = black_box(&data[..len]);
                for delta in 0..=6 {
                    let expected = if len >= 6 && delta <= 5 { 6 - delta as u8 } else { 0 };
                    assert_eq!(last_quotient(slice, usize::MAX - delta), expected);
                    assert_eq!(narrowed_top(slice, (usize::MAX - delta) as u128), expected);
                }
                assert_eq!(narrowed_top(slice, usize::MAX as u128 + 1), 0);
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
                    let expected = if len >= 12 && i < 10 { i as u8 + 3 } else { 0 };
                    assert_eq!(plus(slice, i), expected);
                    let expected = if len >= 10 && (2..12).contains(&i) { i as u8 - 1 } else { 0 };
                    assert_eq!(minus(slice, i), expected);
                    let expected = if len >= 12 { 12 - (i % 11) as u8 } else { 0 };
                    assert_eq!(complement(slice, i), expected);
                    let expected = if len >= 12 { 12 - i as u8 % 11 } else { 0 };
                    assert_eq!(byte_complement(slice, i as u8), expected);
                    let expected = if len >= 10 { 1 + (i / 4 % 10) as u8 } else { 0 };
                    assert_eq!(divided_remainder(slice, i), expected);
                    assert_eq!(shifted_remainder(slice, i), expected);
                    let expected = if len >= 10 { 1 + ((i % 10) as u8 & !2) } else { 0 };
                    assert_eq!(masked_remainder(slice, i), expected);
                    let expected = if len >= 8 && (10..18).contains(&i) { i as u8 - 9 } else { 0 };
                    assert_eq!(within_quotient(slice, i), expected);
                    let expected = if len >= 6 && (23..29).contains(&i) { i as u8 - 22 } else { 0 };
                    assert_eq!(quotient_offset(slice, i), expected);
                    let expected = if len >= 10 && i < 10 { i as u8 + 1 } else { 0 };
                    assert_eq!(word_index(slice, i as u64), expected);
                    assert_eq!(narrowed_byte(slice, i as u16), expected);
                    let expected = match (len, i) {
                        (8.., 1 | 4 | 7) => i as u8 + 1,
                        _ => 0,
                    };
                    assert_eq!(shared_index(slice, i), expected);
                    assert_eq!(shared_join(slice, i, false), expected);
                    let expected = match (len, i) {
                        (5.., 9 | 12 | 13) => i as u8 - 8,
                        _ => 0,
                    };
                    assert_eq!(shared_offset(slice, i), expected);
                    let expected = match (len, i) {
                        (6.., 4 | 7) => i as u8 - 1,
                        _ => 0,
                    };
                    assert_eq!(shared_prior(slice, i), expected);
                }
            }
        }
        _ => unreachable!(),
    }
}
