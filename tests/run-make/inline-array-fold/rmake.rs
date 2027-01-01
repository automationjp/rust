//@ only-x86_64
// Inspect the caller's local copies. Do not execute code built for AVX-512.
use run_make_support::rustc;

fn main() {
    for (feature, level, threshold, vectorize, expected, lanes, guarded, decimal, direct) in [
        ("+avx512f", "3", 100, true, true, true, true, true, true),
        ("+avx2,-avx512f", "3", 100, true, false, true, true, false, true),
        ("-avx512f,-avx2", "3", 100, true, false, false, false, false, false),
        ("+avx512f", "2", 100, true, false, false, true, true, true),
        ("+avx512f", "2", 19, true, false, false, false, false, true),
        ("+avx512f", "2", 22, true, false, false, true, true, true),
        ("+avx512f", "2", 100, false, false, false, false, false, false),
        ("+avx512f", "1", 100, true, false, false, false, false, false),
        ("+avx512f", "3", 12, true, false, true, false, false, false),
        ("+avx2", "3", 11, true, false, false, false, false, false),
        ("+avx2", "3", 18, true, false, true, false, false, false),
        ("+avx2", "3", 19, true, false, true, false, false, true),
        ("+avx2", "3", 20, true, false, true, true, false, true),
        ("+avx2", "2", 100, true, false, false, false, false, false),
        ("+avx2", "3", 100, false, false, false, false, false, false),
        ("+avx512f", "3", 100, false, false, false, false, false, false),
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
        assert_eq!(local("sum_byte"), direct, "{items}");
        assert_eq!(local("product_byte"), decimal || (level == "2" && direct), "{items}");
        assert_eq!(local("long_byte"), expected, "{items}");
        assert_eq!(local("weighted"), guarded, "{items}");
        assert_eq!(local("typed"), guarded, "{items}");
        assert_eq!(local("explicit_return"), lanes, "{items}");
        assert!(!local("returned_call"), "{items}");
        assert!(!local("prepared_lane"), "{items}");
        assert_eq!(local("product"), guarded, "{items}");
        for name in [
            "guarded_decimal",
            "guarded_modulus",
            "guarded_five",
            "guarded_denominator",
            "five_digits",
        ] {
            assert_eq!(local(name), decimal, "{name}\n{items}");
        }
        assert_eq!(local("six_digits"), expected, "{items}");
        assert_eq!(local("guarded_operator"), expected, "{items}");
        assert_eq!(local("prepared"), expected, "{items}");
        assert_eq!(local("computed"), expected, "{items}");
        assert_eq!(local("borrowed"), expected, "{items}");
        for name in ["associated", "method"] {
            assert!(!local(name), "{name}\n{items}");
        }
        assert_eq!(local("lanes"), lanes, "{items}");
        assert_eq!(local("decimal"), lanes, "{items}");
        assert_eq!(local("reversed"), lanes, "{items}");
        assert!(!local("from_input"), "{items}");
        assert!(!local("zero_lane"), "{items}");
        for name in ["variable_divisor", "long_lanes", "forwarded_lanes"] {
            assert!(!local(name), "{name}\n{items}");
        }
        for name in ["large", "opaque", "chained", "mapped_chain", "forwarded"] {
            assert!(!local(name), "{name}\n{items}");
        }
    }
}
