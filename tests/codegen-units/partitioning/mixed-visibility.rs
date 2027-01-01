//@ compile-flags: -Zinline-mir=no -Zmir-opt-level=0
//@ incremental

#![crate_type = "rlib"]

pub mod home {
    #[inline(never)]
    //~ MONO_ITEM fn home::private @@ mixed_visibility-home[Internal]
    fn private(x: u32) -> u32 {
        x ^ 1
    }

    #[inline(always)]
    //~ MONO_ITEM fn home::local @@ mixed_visibility-home[Internal]
    fn local(x: u32) -> u32 {
        x ^ 2
    }

    #[inline(never)]
    //~ MONO_ITEM fn home::shared @@ mixed_visibility-home[External]
    pub(crate) fn shared(x: u32) -> u32 {
        x ^ 3
    }

    #[inline(never)]
    //~ MONO_ITEM fn home::exported @@ mixed_visibility-home[External]
    pub fn exported(x: u32) -> u32 {
        private(x) ^ local(x) ^ shared(x)
    }
}

pub mod other {
    #[inline(never)]
    //~ MONO_ITEM fn other::caller @@ mixed_visibility-other[External]
    pub fn caller(x: u32) -> u32 {
        super::home::shared(x)
    }
}
