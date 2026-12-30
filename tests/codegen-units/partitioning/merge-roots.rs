//@ compile-flags: -Ccodegen-units=3 -Zmir-opt-level=0 -Zinline-mir=no
//@ incremental

#![crate_type = "rlib"]

pub mod a {
    #[inline(never)]
    //~ MONO_ITEM fn a::a @@ merge_roots-a--merge_roots-d--merge_roots-f[External]
    pub fn a(x: u32) -> u32 {
        x ^ 1
    }
}

pub mod b {
    #[inline(never)]
    //~ MONO_ITEM fn b::b @@ merge_roots-b--merge_roots-e[External]
    pub fn b(x: u32) -> u32 {
        x
    }
}

pub mod c {
    #[inline(never)]
    //~ MONO_ITEM fn c::c @@ merge_roots-c--merge_roots-g[External]
    pub fn c(x: u32) -> u32 {
        x | 2
    }
}

pub mod d {
    #[inline(never)]
    //~ MONO_ITEM fn d::d @@ merge_roots-a--merge_roots-d--merge_roots-f[External]
    pub fn d(x: u32) -> u32 {
        x
    }
}

pub mod e {
    #[inline(never)]
    //~ MONO_ITEM fn e::e @@ merge_roots-b--merge_roots-e[External]
    pub fn e(x: u32) -> u32 {
        x & 3
    }
}

pub mod f {
    #[inline(never)]
    //~ MONO_ITEM fn f::f @@ merge_roots-a--merge_roots-d--merge_roots-f[External]
    pub fn f(x: u32) -> u32 {
        x
    }
}

pub mod g {
    #[inline(never)]
    //~ MONO_ITEM fn g::g @@ merge_roots-c--merge_roots-g[External]
    pub fn g(x: u32) -> u32 {
        x
    }
}
