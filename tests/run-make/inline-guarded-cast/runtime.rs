extern crate caller;

use std::hint::black_box;

fn main() {
    if let Some(case) = std::env::args().nth(1) {
        let x = black_box(256);
        match case.as_str() {
            "unbounded" => caller::unknown(x),
            "mask" => caller::wider(x),
            "remainder" => caller::wider_remainder(x),
            "or" => caller::or_mask(x),
            "word" => caller::from_word(x as u16),
            "signed" => caller::from_signed(black_box(-1)),
            "divide" => caller::divided_wide(black_box(u32::MAX)),
            "shift" => caller::shift_wide(black_box(u32::MAX)),
            "signed_shift" => caller::signed_shift(black_box(-1)),
            "zero" => caller::zero_divisor(x),
            "lower" => caller::wrong_direction(x),
            _ => unreachable!(),
        };
        // Returning normally must fail the run-fail check.
        return;
    }

    for x in (0..=65535_u32).chain([u32::MAX - 1, u32::MAX]) {
        let input = black_box(x);
        let expected = x.to_le_bytes()[0];
        let high = black_box(input.rotate_left(24));
        assert_eq!(caller::divide(high), expected);
        assert_eq!(caller::shift(high), expected);
        assert_eq!(caller::shift_byte(high), expected);
        assert_eq!(caller::masked(input), expected);
        assert_eq!(caller::swapped(input), expected);
        assert_eq!(caller::remainder(input), expected);
        assert_eq!(caller::strict_mask(input), expected);
        assert_eq!(caller::reverse_mask(input), expected);
        assert_eq!(caller::reverse_remainder(input), expected);
        assert_eq!(caller::from_byte(black_box(expected)), expected);
        assert_eq!(caller::forbidden(input), expected);
    }
    assert_eq!(caller::unknown(black_box(255)), 255);
    assert_eq!(caller::wrong_direction(black_box(255)), 255);
    assert_eq!(caller::lossy(black_box(511)), 255);
    assert_eq!(caller::widening(black_box(511)), 255);
}
