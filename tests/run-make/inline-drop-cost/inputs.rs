#[inline]
pub fn pair<T, U>(_a: T, _b: U) {}

pub struct Guard(pub u8);

impl Drop for Guard {
    #[inline(never)]
    fn drop(&mut self) {
        std::hint::black_box(self.0);
    }
}

pub fn trivial(x: u32, y: u32) {
    pair(x, y)
}

pub fn first(x: Guard, y: u32) {
    pair(x, y)
}

pub fn second(x: u32, y: Guard) {
    pair(x, y)
}

pub fn both(x: Guard, y: Guard) {
    pair(x, y)
}
