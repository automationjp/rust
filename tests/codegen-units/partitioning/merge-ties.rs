//@ compile-flags: -Ccodegen-units=3 -Zmir-opt-level=0 -Zinline-mir=no
//@ incremental

#![crate_type = "rlib"]

#[inline(always)]
//~ MONO_ITEM fn shared @@ merge_ties-a--merge_ties-f--merge_ties-g[Internal] merge_ties-b--merge_ties-e--merge_ties-h[Internal] merge_ties-c--merge_ties-d[Internal]
fn shared(x: u32) -> u32 {
    x ^ 5
}

pub mod a {
    #[inline(never)]
    //~ MONO_ITEM fn a::a @@ merge_ties-a--merge_ties-f--merge_ties-g[External]
    pub fn a(x: u32) -> u32 {
        super::shared(x)
    }
}

pub mod b {
    #[inline(never)]
    //~ MONO_ITEM fn b::b @@ merge_ties-b--merge_ties-e--merge_ties-h[External]
    pub fn b(x: u32) -> u32 {
        super::shared(x)
    }
}

pub mod c {
    #[inline(never)]
    //~ MONO_ITEM fn c::c @@ merge_ties-c--merge_ties-d[External]
    pub fn c(x: u32) -> u32 {
        super::shared(x)
    }
}

pub mod d {
    #[inline(never)]
    //~ MONO_ITEM fn d::d @@ merge_ties-c--merge_ties-d[External]
    pub fn d(x: u32) -> u32 {
        super::shared(x)
    }
}

pub mod e {
    #[inline(never)]
    //~ MONO_ITEM fn e::e @@ merge_ties-b--merge_ties-e--merge_ties-h[External]
    pub fn e(x: u32) -> u32 {
        super::shared(x)
    }
}

pub mod f {
    #[inline(never)]
    //~ MONO_ITEM fn f::f @@ merge_ties-a--merge_ties-f--merge_ties-g[External]
    pub fn f(x: u32) -> u32 {
        x
    }
}

pub mod g {
    #[inline(never)]
    //~ MONO_ITEM fn g::g @@ merge_ties-a--merge_ties-f--merge_ties-g[External]
    pub fn g(x: u32) -> u32 {
        x
    }
}

pub mod h {
    #[inline(never)]
    //~ MONO_ITEM fn h::h @@ merge_ties-b--merge_ties-e--merge_ties-h[External]
    pub fn h(x: u32) -> u32 {
        x
    }
}
