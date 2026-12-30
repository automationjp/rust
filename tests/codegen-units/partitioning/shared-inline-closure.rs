//@ compile-flags: -Zinline-mir=no -Zmir-opt-level=0
//@ incremental

#![crate_type = "rlib"]

#[inline(always)]
//~ MONO_ITEM fn leaf @@ shared_inline_closure-left[Internal] shared_inline_closure-right[Internal]
fn leaf(x: u32) -> u32 {
    x ^ 1
}

#[inline(always)]
//~ MONO_ITEM fn shared @@ shared_inline_closure-left[Internal] shared_inline_closure-right[Internal]
fn shared(x: u32) -> u32 {
    leaf(x)
}

pub mod left {
    #[inline(never)]
    //~ MONO_ITEM fn left::alpha @@ shared_inline_closure-left[External]
    pub fn alpha(x: u32) -> u32 {
        super::shared(x)
    }

    #[inline(never)]
    //~ MONO_ITEM fn left::beta @@ shared_inline_closure-left[External]
    pub fn beta(x: u32) -> u32 {
        super::shared(x) ^ super::leaf(x)
    }
}

pub mod right {
    #[inline(never)]
    //~ MONO_ITEM fn right::gamma @@ shared_inline_closure-right[External]
    pub fn gamma(x: u32) -> u32 {
        super::shared(x)
    }
}
