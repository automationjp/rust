//@ compile-flags: -Clink-dead-code=yes -Zinline-mir=no -Zmir-opt-level=0
//@ incremental

#![crate_type = "rlib"]

pub mod a {
    #[inline(never)]
    //~ MONO_ITEM fn a::private @@ preserve_dead_private-a[External]
    fn private(x: u32) -> u32 {
        x ^ 1
    }

    #[inline(never)]
    //~ MONO_ITEM fn a::root @@ preserve_dead_private-a[External]
    pub fn root(x: u32) -> u32 {
        private(x)
    }
}

pub mod b {
    #[inline(never)]
    //~ MONO_ITEM fn b::other @@ preserve_dead_private-b[External]
    pub fn other(x: u32) -> u32 {
        x ^ 2
    }
}
