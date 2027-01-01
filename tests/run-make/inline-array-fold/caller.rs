extern crate weights;

pub fn count(xs: &[u32]) -> u64 {
    xs.iter().map(|&x| u64::from(weights::weighted(x).unwrap_or(17))).sum()
}

pub fn controls(x: u32) -> (Option<u8>, Option<u8>) {
    (weights::large(x), weights::opaque(x))
}

pub fn reductions(x: u32) -> (Option<u8>, Option<u8>, Option<u8>) {
    (weights::product(x), weights::chained(x), weights::mapped_chain(x))
}

pub fn mappers(x: u32) -> (Option<u8>, Option<u8>) {
    (weights::forwarded(x), weights::prepared(x))
}

pub fn lanes(x: u32) -> (u32, u32, u32, u32) {
    (
        weights::lanes(x),
        weights::variable_divisor(x),
        weights::long_lanes(x),
        weights::forwarded_lanes(x),
    )
}

pub fn methods(x: u32) -> (Option<u8>, Option<u8>, Option<u8>, Option<u8>) {
    (weights::associated(x), weights::method(x), weights::computed(x), weights::borrowed(x))
}

pub fn divisors(x: u32) -> (u32, u32, u32, u32) {
    (weights::decimal(x), weights::from_input(x), weights::zero_lane(x), weights::reversed(x))
}

pub fn guarded_controls(x: u32) -> (Option<u8>, Option<u8>, Option<u8>, Option<u8>) {
    (
        weights::guarded_decimal(x),
        weights::guarded_modulus(x),
        weights::guarded_five(x),
        weights::guarded_denominator(x),
    )
}

pub fn overloaded(x: u32) -> Option<u8> {
    weights::guarded_operator(x)
}

pub fn digits(x: u32) -> (Option<u8>, Option<u8>) {
    (weights::five_digits(x), weights::six_digits(x))
}

pub fn closure_blocks(x: u32) -> (Option<u8>, u32, Option<u8>, u32) {
    (
        weights::typed(x),
        weights::explicit_return(x),
        weights::returned_call(x),
        weights::prepared_lane(x),
    )
}

pub fn byte_results(x: u32) -> (Option<u8>, Option<u8>, Option<u8>) {
    (weights::sum_byte(x), weights::product_byte(x), weights::long_byte(x))
}
