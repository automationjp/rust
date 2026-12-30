// The qualified helper is available to MIR inlining, but availability alone must not
// cause us to duplicate the panic path at callers with arbitrary inputs.
use run_make_support::{rfs, run, run_fail_with_args, rustc};

fn main() {
    rustc().input("guard.rs").crate_type("rlib").opt().run();
    rustc()
        .input("caller.rs")
        .crate_type("rlib")
        .extern_("guard", "libguard.rlib")
        .opt()
        .emit("mir,link")
        .run();
    rustc()
        .input("runtime.rs")
        .extern_("caller", "libcaller.rlib")
        .library_search_path(".")
        .opt()
        .run();
    run("runtime");
    run_fail_with_args("runtime", &["zero"]).assert_stderr_contains("divide by zero");
    for case in [
        "unbounded", "mask", "remainder", "or", "word", "signed", "divide", "shift", "signed_shift",
    ] {
        run_fail_with_args("runtime", &[case]).assert_stderr_contains("assertion failed: x <= 255");
    }
    run_fail_with_args("runtime", &["lower"]).assert_stderr_contains("assertion failed: x >= 255");
    let mir = rfs::read_to_string("caller.mir");
    let body = |name: &str| {
        mir.split_once(&format!("fn {name}(")).unwrap().1.split_once("\n}").unwrap().0
    };
    for name in [
        "divide",
        "shift",
        "shift_byte",
        "strict_mask",
        "reverse_mask",
        "reverse_remainder",
        "swapped",
        "remainder",
        "masked",
    ] {
        assert!(body(name).contains("as u8 (IntToInt)"), "{name}\n{mir}");
    }
    assert!(body("zero_divisor").contains("assert(!const true,"), "{mir}");
    for name in [
        "unknown",
        "wider",
        "wider_remainder",
        "or_mask",
        "from_word",
        "from_signed",
        "divided_wide",
        "shift_wide",
        "dynamic",
        "variable_shift",
        "signed_shift",
        "overshift",
        "negative_shift",
    ] {
        assert!(body(name).contains("narrow("), "{name}\n{mir}");
    }
    assert!(!body("from_byte").contains("narrow("), "{mir}");
    assert!(body("wrong_direction").contains("lower_bound("), "{mir}");
    assert!(body("lossy").contains("truncate("), "{mir}");
    assert!(body("widening").contains("widen("), "{mir}");
    assert!(body("forbidden").contains("keep("), "{mir}");
}
