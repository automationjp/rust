//@ compile-flags: -Ccodegen-units=3 -Zmir-opt-level=0 -Zinline-mir=no
//@ incremental

#![crate_type = "rlib"]

pub mod a {
    #[inline(never)]
    //~ MONO_ITEM fn a::one @@ mixed_parts-a[External]
    pub fn one(x: u32) -> u32 {
        ((x ^ 1) | 6) & 15
    }
}

pub mod b {
    #[inline(never)]
    //~ MONO_ITEM fn b::two @@ mixed_parts-b--mixed_parts-e[External]
    pub fn two() {}
}

pub mod c {
    #[inline(never)]
    //~ MONO_ITEM fn c::three @@ mixed_parts-c--mixed_parts-d[External]
    pub fn three() {}
}

pub mod d {
    #[inline(never)]
    //~ MONO_ITEM fn d::four @@ mixed_parts-c--mixed_parts-d[External]
    pub fn four() {}
}

pub mod e {
    #[inline(never)]
    //~ MONO_ITEM fn e::five @@ mixed_parts-b--mixed_parts-e[External]
    pub fn five() {}
}
