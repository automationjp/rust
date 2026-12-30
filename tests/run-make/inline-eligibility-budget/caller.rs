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
