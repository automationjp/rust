pub fn at_limit(x: u32) -> u32 {
    (x ^ 1) & 7
}

pub fn over_limit(x: u32) -> u32 {
    ((x ^ 1) & 7) | 8
}

pub fn branches(x: u32) -> u32 {
    match x {
        0 => 7,
        1 => 13,
        2 => 23,
        _ => 29,
    }
}

#[inline(never)]
pub fn opaque(x: u32) -> u32 {
    x
}

pub fn non_leaf(x: u32) -> u32 {
    opaque(x)
}

pub fn straight(x: u32) -> u32 {
    ((((((x ^ 1) & 7) | 8) ^ 3) & 15) ^ 2) | 16
}

pub fn checked(x: u32) -> u8 {
    assert!(x <= 255);
    x as u8
}

pub fn extra_step(x: u32) -> u8 {
    assert!(x <= 255);
    (x as u8) ^ 1
}

pub fn identity(x: u32) -> u32 {
    x
}

#[inline(never)]
fn stop() -> ! {
    loop {
        std::hint::spin_loop();
    }
}

pub fn diverge() -> ! {
    stop()
}

pub fn prefix_call(x: u32) -> u32 {
    opaque(((x ^ 1) & 7) | 8)
}
