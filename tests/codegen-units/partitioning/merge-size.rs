//@ compile-flags: -Ccodegen-units=2 -Zmir-opt-level=0 -Zinline-mir=no

#![crate_type = "rlib"]

#[inline(always)]
//~ MONO_ITEM fn local @@ merge_size-cgu.0[Internal] merge_size-cgu.1[Internal]
fn local(x: u32) -> u32 {
    x ^ 1
}

pub mod a {
    #[inline(never)]
    //~ MONO_ITEM fn a::big @@ merge_size-cgu.0[External]
    pub fn big(x: u32) -> u32 {
        ((x ^ 2) & 31) | 4
    }
}

pub mod b {
    #[inline(never)]
    //~ MONO_ITEM fn b::first @@ merge_size-cgu.0[External]
    pub fn first(x: u32) -> u32 {
        super::local(x)
    }
}

pub mod c {
    #[inline(never)]
    //~ MONO_ITEM fn c::second @@ merge_size-cgu.1[External]
    pub fn second(x: u32) -> u32 {
        super::local(x)
    }
}

pub mod d {
    #[inline(never)]
    //~ MONO_ITEM fn d::other @@ merge_size-cgu.1[External]
    pub fn other(x: u32) -> u32 {
        super::local(x)
    }
}

pub mod e {
    #[inline(never)]
    //~ MONO_ITEM fn e::last @@ merge_size-cgu.1[External]
    pub fn last(x: u32) -> u32 {
        x
    }
}
