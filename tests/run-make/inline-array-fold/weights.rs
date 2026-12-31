pub fn weighted(x: u32) -> Option<u8> {
    if x > 65535 {
        return None;
    }
    let sum: u32 = [4096, 256, 16, 1]
        .into_iter()
        .zip([7, 5, 3, 1])
        .map(|(d, w)| (x / d % 16) * w)
        .sum();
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
    let sum: u32 = [4096, 256, 16, 1]
        .into_iter()
        .zip([7, 5, 3, 1])
        .map(|(d, w)| (x / d % 16) * w)
        .sum();
    Some((sum % 17) as u8)
}
