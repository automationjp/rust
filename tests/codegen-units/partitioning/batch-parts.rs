//@ compile-flags: -Ccodegen-units=2 -Zmir-opt-level=0 -Zinline-mir=no

#![crate_type = "rlib"]

pub mod a {
    #[inline(never)]
    //~ MONO_ITEM fn a::one @@ batch_parts-cgu.1[External]
    pub fn one(x: u32) -> u32 {
        x ^ 1
    }
}

pub mod b {
    #[inline(never)]
    //~ MONO_ITEM fn b::two @@ batch_parts-cgu.0[External]
    pub fn two(x: u32) -> u32 {
        x ^ 2
    }
}

pub mod c {
    #[inline(never)]
    //~ MONO_ITEM fn c::three @@ batch_parts-cgu.0[External]
    pub fn three(x: u32) -> u32 {
        x ^ 3
    }
}

pub mod d {
    #[inline(never)]
    //~ MONO_ITEM fn d::four @@ batch_parts-cgu.1[External]
    pub fn four(x: u32) -> u32 {
        x ^ 4
    }
}
