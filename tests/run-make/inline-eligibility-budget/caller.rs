extern crate budget;

pub fn tiny(x: u32) -> u32 {
    budget::at_limit(x)
}

pub fn large(x: u32) -> u32 {
    budget::over_limit(x)
}

pub fn many_blocks(x: u32) -> u32 {
    budget::branches(x)
}

pub fn call(x: u32) -> u32 {
    budget::non_leaf(x)
}

pub fn consecutive(x: u32) -> u32 {
    budget::straight(x)
}

pub fn at_cast_limit(x: u32) -> u8 {
    budget::checked(x & 255)
}

pub fn over_cast_limit(x: u32) -> u8 {
    budget::extra_step(x & 255)
}

pub fn passthrough(x: u32) -> u32 {
    budget::identity(x)
}

pub fn terminal() -> ! {
    budget::diverge()
}

pub fn prefix(x: u32) -> u32 {
    budget::prefix_call(x)
}
