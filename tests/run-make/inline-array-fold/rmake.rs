//@ only-x86_64
// Inspect the caller's local copies. Do not execute code built for AVX-512.
use run_make_support::rustc;

fn main() {
    for (feature, level, threshold, vectorize, expected) in [
        ("+avx512f", "3", 100, true, true),
        ("-avx512f", "3", 100, true, false),
        ("+avx512f", "2", 100, true, false),
        ("+avx512f", "3", 12, true, false),
        ("+avx512f", "3", 100, false, false),
    ] {
        let mut lib = rustc();
        lib.input("weights.rs")
            .crate_type("rlib")
            .edition("2021")
            .opt_level(level)
            .arg(format!("-Ctarget-feature={feature}"))
            .arg(format!("-Zcross-crate-inline-threshold={threshold}"));
        if !vectorize {
            lib.arg("-Cno-vectorize-loops");
        }
        lib.run();
        let items = rustc()
            .input("caller.rs")
            .crate_type("lib")
            .edition("2021")
            .opt()
            .arg(format!("-Ctarget-feature={feature}"))
            .arg("-Zprint-mono-items")
            .arg("-Zinline-mir=no")
            .extern_("weights", "libweights.rlib")
            .emit("llvm-ir")
            .run()
            .stdout_utf8();
        let local = |name: &str| items.contains(&format!("MONO_ITEM fn weights::{name} @@"));
        assert_eq!(local("weighted"), expected, "{items}");
        assert_eq!(local("product"), expected, "{items}");
        assert_eq!(local("prepared"), expected, "{items}");
        for name in ["large", "opaque", "chained", "mapped_chain", "forwarded"] {
            assert!(!local(name), "{name}\n{items}");
        }
    }
}
