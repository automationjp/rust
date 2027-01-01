//@ compile-flags: -Ccodegen-units=2 -Zmir-opt-level=0 -Zinline-mir=no

#![crate_type = "rlib"]

#[inline(always)]
//~ MONO_ITEM fn shared @@ merge_overlap-cgu.0[Internal] merge_overlap-cgu.1[Internal]
fn shared(x: usize) -> usize {
    x ^ 1
}

#[inline(always)]
//~ MONO_ITEM fn nested @@ merge_overlap-cgu.0[Internal] merge_overlap-cgu.1[Internal]
fn nested(x: usize) -> usize {
    shared(x) & 255
}

pub mod a {
    #[inline(never)]
    //~ MONO_ITEM fn a::first @@ merge_overlap-cgu.0[External]
    pub fn first(x: usize) -> usize {
        super::nested(x)
    }
}

pub mod b {
    #[inline(never)]
    //~ MONO_ITEM fn b::second @@ merge_overlap-cgu.0[External]
    pub fn second(x: usize) -> usize {
        super::shared(x)
    }
}

pub mod c {
    #[inline(never)]
    //~ MONO_ITEM fn c::third @@ merge_overlap-cgu.1[External]
    pub fn third(x: usize) -> usize {
        super::nested(x)
    }
}

pub mod d {
    #[inline(never)]
    //~ MONO_ITEM fn d::fourth @@ merge_overlap-cgu.0[External]
    pub fn fourth(x: usize) -> usize {
        super::shared(x)
    }
}

pub mod e {
    #[inline(never)]
    //~ MONO_ITEM fn e::fifth @@ merge_overlap-cgu.1[External]
    pub fn fifth(x: usize) -> usize {
        super::nested(x)
    }
}
