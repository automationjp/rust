//@ compile-flags: -Ccodegen-units=1 -Zmir-opt-level=0 -Zinline-mir=no
//@ incremental

#![crate_type = "rlib"]

pub mod a {
    #[inline(never)]
    //~ MONO_ITEM fn a::one @@ inc_parts-a--inc_parts-b--inc_parts-c[External]
    pub fn one() {}
}

pub mod b {
    #[inline(never)]
    //~ MONO_ITEM fn b::two @@ inc_parts-a--inc_parts-b--inc_parts-c[External]
    pub fn two() {}
}

pub mod c {
    #[inline(never)]
    //~ MONO_ITEM fn c::three @@ inc_parts-a--inc_parts-b--inc_parts-c[External]
    pub fn three() {}
}
