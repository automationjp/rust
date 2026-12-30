//@ compile-flags: -Ccodegen-units=4 -Zinline-mir=no -Zmir-opt-level=0

#![crate_type = "rlib"]

pub mod a {
    #[inline(never)]
    //~ MONO_ITEM fn a::large @@ last_merge-cgu.0[External]
    pub fn large(x: u32) -> u32 {
        (x ^ 1) & 31
    }
}

pub mod b {
    #[inline(never)]
    //~ MONO_ITEM fn b::same @@ last_merge-cgu.2[External]
    pub fn same(x: u32) -> u32 {
        x ^ 2
    }
}

pub mod c {
    #[inline(never)]
    //~ MONO_ITEM fn c::small @@ last_merge-cgu.3[External]
    pub fn small(x: u32) -> u32 {
        x
    }
}

pub mod d {
    #[inline(never)]
    //~ MONO_ITEM fn d::next @@ last_merge-cgu.1[External]
    pub fn next(x: u32) -> u32 {
        x
    }
}

pub mod e {
    #[inline(never)]
    //~ MONO_ITEM fn e::tail @@ last_merge-cgu.1[External]
    pub fn tail(x: u32) -> u32 {
        x
    }
}
