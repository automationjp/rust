pub fn weighted(x: u32) -> Option<u8> {
    if x > 65535 {
        return None;
    }
    let sum: u32 =
        [4096, 256, 16, 1].into_iter().zip([7, 5, 3, 1]).map(|(d, w)| (x / d % 16) * w).sum();
    Some((sum % 17) as u8)
}

pub fn large(x: u32) -> Option<u8> {
    if x > 65535 {
        return None;
    }
    let sum: u32 = [256, 128, 64, 32, 16, 8, 4, 2, 1]
        .into_iter()
        .zip([1, 2, 3, 4, 5, 6, 7, 8, 9])
        .map(|(d, w)| (x / d % 16) * w)
        .sum();
    Some((sum % 17) as u8)
}

#[inline(never)]
pub fn opaque(x: u32) -> Option<u8> {
    if x > 65535 {
        return None;
    }
    let sum: u32 =
        [4096, 256, 16, 1].into_iter().zip([7, 5, 3, 1]).map(|(d, w)| (x / d % 16) * w).sum();
    Some((sum % 17) as u8)
}

pub fn product(x: u32) -> Option<u8> {
    if x > 65535 {
        return None;
    }
    let product: u32 =
        [4096, 256, 16, 1].into_iter().zip([7, 5, 3, 1]).map(|(d, w)| (x / d % 16) * w).product();
    Some((product % 17) as u8)
}

// Both folds use the same initial value as sum(), but each division depends
// on the result of the previous one.
pub fn chained(x: u32) -> Option<u8> {
    if x > 65535 {
        return None;
    }
    let value = [4096u32, 256, 16, 1]
        .into_iter()
        .zip([7u32, 5, 3, 1])
        .fold(0u32, |acc, (d, w)| (x + d) / (acc | w));
    Some((value % 17) as u8)
}

pub fn mapped_chain(x: u32) -> Option<u8> {
    if x > 65535 {
        return None;
    }
    let value = [4096u32, 256, 16, 1]
        .into_iter()
        .zip([7u32, 5, 3, 1])
        .map(|(d, w)| (x + d, w))
        .fold(0u32, |acc, (v, w)| v / (acc | w));
    Some((value % 17) as u8)
}

#[inline(never)]
fn digit(x: u32, d: u32, w: u32) -> u32 {
    x / d % 16 * w
}

pub fn forwarded(x: u32) -> Option<u8> {
    if x > 65535 {
        return None;
    }
    let sum: u32 = [4096, 256, 16, 1, 1024]
        .into_iter()
        .zip([7, 5, 3, 1, 6])
        .map(|(d, w)| digit(x, d, w))
        .sum();
    Some((sum % 17) as u8)
}

#[inline(never)]
fn add(x: u32, d: u32, w: u32) -> u32 {
    x + d + w
}

pub fn prepared(x: u32) -> Option<u8> {
    if x > 65535 {
        return None;
    }
    let sum: u32 =
        [4096, 256, 16, 1].into_iter().zip([7, 5, 3, 1]).map(|(d, w)| add(x / d % 16, d, w)).sum();
    Some((sum % 17) as u8)
}

pub fn lanes(x: u32) -> u32 {
    [0u32, 4, 8, 12].into_iter().zip([7, 5, 3, 1]).map(|(shift, w)| ((x >> shift) & 15) * w).sum()
}

pub fn variable_divisor(x: u32) -> u32 {
    [1u32, 10, 100, 1000].into_iter().zip([7, 5, 3, 1]).map(|(d, w)| (x / (d | (x & 1))) * w).sum()
}

pub fn long_lanes(x: u32) -> u32 {
    [0u32, 4, 8, 12, 16]
        .into_iter()
        .zip([7, 5, 3, 1, 8])
        .map(|(shift, w)| ((x >> shift) & 15) * w)
        .sum()
}

pub fn forwarded_lanes(x: u32) -> u32 {
    [1, 10, 100, 1000].into_iter().zip([7, 5, 3, 1]).map(|(d, w)| digit(x, d, w)).sum()
}

#[derive(Copy, Clone)]
struct Sample(u32);

impl Sample {
    #[inline(never)]
    fn digit(x: u32, d: u32, w: u32) -> u32 {
        x / d % 16 * w
    }

    #[inline(never)]
    fn borrowed(&self, d: u32, w: u32) -> u32 {
        self.0 / d % 16 * w
    }

    #[inline(never)]
    fn weighted(self, d: u32, w: u32) -> u32 {
        self.0 / d % 16 * w
    }
}

pub fn associated(x: u32) -> Option<u8> {
    if x > 65535 {
        return None;
    }
    let sum: u32 = [4096, 256, 16, 1, 1024]
        .into_iter()
        .zip([7, 5, 3, 1, 6])
        .map(|(d, w)| Sample::digit(x, d, w))
        .sum();
    Some((sum % 17) as u8)
}

pub fn method(x: u32) -> Option<u8> {
    if x > 65535 {
        return None;
    }
    let sample = Sample(x);
    let sum: u32 = [4096, 256, 16, 1, 1024]
        .into_iter()
        .zip([7, 5, 3, 1, 6])
        .map(|(d, w)| sample.weighted(d, w))
        .sum();
    Some((sum % 17) as u8)
}

pub fn computed(x: u32) -> Option<u8> {
    if x > 65535 {
        return None;
    }
    let sum: u32 = [4096, 256, 16, 1, 1024]
        .into_iter()
        .zip([7, 5, 3, 1, 6])
        .map(|(d, w)| Sample(x / d).weighted(1, w))
        .sum();
    Some((sum % 17) as u8)
}

pub fn borrowed(x: u32) -> Option<u8> {
    if x > 65535 {
        return None;
    }
    let sample = Sample(x);
    let sum: u32 = [4096, 256, 16, 1, 1024]
        .into_iter()
        .zip([7, 5, 3, 1, 6])
        .map(|(d, w)| sample.borrowed(d, w))
        .sum();
    Some((sum % 17) as u8)
}

pub fn decimal(x: u32) -> u32 {
    [1u32, 10, 100, 1000].into_iter().zip([7, 5, 3, 1]).map(|(d, w)| (x / d % 10) * w).sum()
}

pub fn from_input(x: u32) -> u32 {
    [1u32, 10, 100, 1000].into_iter().zip([7, 5, 3, 1]).map(|(n, w)| (n / x % 10) * w).sum()
}

pub fn zero_lane(x: u32) -> u32 {
    [0u32, 10, 100, 1000].into_iter().zip([7, 5, 3, 1]).map(|(d, w)| (x / d % 10) * w).sum()
}

pub fn reversed(x: u32) -> u32 {
    [7u32, 5, 3, 1].into_iter().zip([1, 10, 100, 1000]).map(|(w, d)| (x / d % 10) * w).sum()
}

pub fn guarded_decimal(x: u32) -> Option<u8> {
    if x > 65535 {
        return None;
    }
    let sum: u32 =
        [1000, 100, 10, 1].into_iter().zip([7, 5, 3, 1]).map(|(d, w)| (x / d % 10) * w).sum();
    Some((sum % 17) as u8)
}

pub fn guarded_modulus(x: u32) -> Option<u8> {
    if x > 65535 {
        return None;
    }
    let sum: u32 =
        [4096, 256, 16, 1].into_iter().zip([7, 5, 3, 1]).map(|(d, w)| (x / d % 10) * w).sum();
    Some((sum % 17) as u8)
}

pub fn guarded_five(x: u32) -> Option<u8> {
    if x > 65535 {
        return None;
    }
    let sum: u32 = [4096, 256, 16, 1, 1024]
        .into_iter()
        .zip([7, 5, 3, 1, 6])
        .map(|(d, w)| (x / d % 16) * w)
        .sum();
    Some((sum % 17) as u8)
}

pub fn guarded_denominator(x: u32) -> Option<u8> {
    if x > 65535 {
        return None;
    }
    let sum: u32 =
        [1000, 100, 10, 1].into_iter().zip([7, 5, 3, 1]).map(|(d, w)| (x / d % 16) * w).sum();
    Some((sum % 17) as u8)
}

impl std::ops::Shr<u32> for Sample {
    type Output = u32;

    #[inline(never)]
    fn shr(self, shift: u32) -> u32 {
        self.0 >> shift
    }
}

pub fn guarded_operator(x: u32) -> Option<u8> {
    if x > 65535 {
        return None;
    }
    let sample = Sample(x);
    let sum: u32 = [12u32, 8, 4, 0]
        .into_iter()
        .zip([7, 5, 3, 1])
        .map(|(shift, w)| ((sample >> shift) & 15) * w)
        .sum();
    Some((sum % 17) as u8)
}

pub fn five_digits(x: u32) -> Option<u8> {
    if x >= 100_000 {
        return None;
    }
    let value: u32 = [1u32, 10, 100, 1000, 10000]
        .into_iter()
        .zip([2, 3, 4, 5, 6])
        .map(|(d, w)| x / d % 10 * w)
        .sum();
    Some(((11 - value % 11) % 10) as u8)
}

pub fn six_digits(x: u32) -> Option<u8> {
    if x >= 1_000_000 {
        return None;
    }
    let value: u32 = [1u32, 10, 100, 1000, 10000, 100000]
        .into_iter()
        .zip([2, 3, 4, 5, 6, 7])
        .map(|(d, w)| x / d % 10 * w)
        .sum();
    Some(((11 - value % 11) % 10) as u8)
}

pub fn typed(x: u32) -> Option<u8> {
    if x > 65535 {
        return None;
    }
    let sum: u32 = [4096, 256, 16, 1]
        .into_iter()
        .zip([7, 5, 3, 1])
        .map(|(d, w)| -> u32 { (x / d % 16) * w })
        .sum();
    Some((sum % 17) as u8)
}

pub fn explicit_return(x: u32) -> u32 {
    [1u32, 10, 100, 1000]
        .into_iter()
        .zip([7, 5, 3, 1])
        .map(|(d, w)| {
            return (x / d % 10) * w;
        })
        .sum()
}

pub fn returned_call(x: u32) -> Option<u8> {
    if x > 65535 {
        return None;
    }
    let sum: u32 = [4096, 256, 16, 1, 1024]
        .into_iter()
        .zip([7, 5, 3, 1, 6])
        .map(|(d, w)| {
            return digit(x, d, w);
        })
        .sum();
    Some((sum % 17) as u8)
}

pub fn prepared_lane(x: u32) -> u32 {
    [1u32, 10, 100, 1000]
        .into_iter()
        .zip([7, 5, 3, 1])
        .map(|(d, w)| {
            let value = digit(x, d, w);
            value * w
        })
        .sum()
}

pub fn sum_byte(x: u32) -> Option<u8> {
    if x >= 100_000 {
        return None;
    }
    let sum: u32 = [10000u32, 1000, 100, 10, 1]
        .into_iter()
        .zip([6, 5, 4, 3, 2])
        .map(|(d, w)| (x / d % 10) * w)
        .sum();
    Some(sum as u8)
}

pub fn product_byte(x: u32) -> Option<u8> {
    if x >= 100_000 {
        return None;
    }
    let product: u32 = [10000u32, 1000, 100, 10, 1]
        .into_iter()
        .zip([6, 5, 4, 3, 2])
        .map(|(d, w)| (x / d % 10) * w)
        .product();
    Some(product as u8)
}

pub fn long_byte(x: u32) -> Option<u8> {
    if x >= 1_000_000 {
        return None;
    }
    let sum: u32 = [100000u32, 10000, 1000, 100, 10, 1]
        .into_iter()
        .zip([7, 6, 5, 4, 3, 2])
        .map(|(d, w)| (x / d % 10) * w)
        .sum();
    Some(sum as u8)
}
