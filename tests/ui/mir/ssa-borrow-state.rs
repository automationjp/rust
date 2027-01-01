//@ run-pass
//@ compile-flags: -O -Zmir-opt-level=3 -Zvalidate-mir

use std::cell::Cell;

#[inline(never)]
fn change(x: &mut u32) {
    *x += 1;
}

#[inline(never)]
fn change_shared(x: &Cell<u32>) {
    x.set(x.get() + 1);
}

#[inline(never)]
fn mutable(mut x: u32) -> (u32, u32) {
    let before = x;
    change(&mut x);
    (before, x)
}

#[inline(never)]
fn shared(x: u32) -> (u32, u32) {
    let slot = Cell::new(x);
    let before = slot.get();
    change_shared(&slot);
    (before, slot.get())
}

#[inline(never)]
fn raw(mut x: u32) -> (u32, u32) {
    let before = x;
    let ptr = &raw mut x;
    // SAFETY: ptr has exclusive access to the live local x during the write.
    unsafe { *ptr += 1 };
    (before, x)
}

fn main() {
    for n in 0..=1024 {
        let expected = (n, n + 1);
        assert_eq!(mutable(n), expected);
        assert_eq!(raw(n), expected);
        assert_eq!(shared(n), expected);
    }
}
