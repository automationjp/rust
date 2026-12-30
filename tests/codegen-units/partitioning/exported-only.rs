//@ compile-flags: -Zinline-mir=no -Zmir-opt-level=0
//@ incremental

#![crate_type = "rlib"]

#[inline(always)]
//~ MONO_ITEM fn local @@ exported_only-a[Internal] exported_only-b[Internal]
fn local(x: u32) -> u32 {
    x ^ 1
}

pub mod a {
    #[inline(never)]
    //~ MONO_ITEM fn a::root @@ exported_only-a[External]
    pub fn root(x: u32) -> u32 {
        super::local(x)
    }
}

pub mod b {
    #[inline(never)]
    //~ MONO_ITEM fn b::other @@ exported_only-b[External]
    pub fn other(x: u32) -> u32 {
        super::local(x) ^ 2
    }
}
