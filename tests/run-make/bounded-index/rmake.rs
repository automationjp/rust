use run_make_support::{rfs, run, run_fail_with_args, rustc};

fn main() {
    rustc().input("indices.rs").opt().emit("mir,link").run();
    run("indices");
    let checked = [
        "short",
        "wide",
        "shift_edge",
        "variable_shift",
        "widened_edge",
        "signed_input",
        "truncated",
        "plus_edge",
        "underflow",
        "reverse_underflow",
        "byte_wrap",
        "signed_offset",
        "variable_offset",
        "byte_complement_edge",
        "divided_edge",
        "signed_remainder",
        "quotient_edge",
        "quotient_cross",
        "multiple_quotients",
        "word_edge",
        "truncating_byte",
        "truncating_top",
        "shared_edge",
        "shared_join",
        "shared_fallback",
    ];
    for case in checked.iter().copied().chain(["dynamic"]) {
        run_fail_with_args("indices", &[case]).assert_stderr_contains("index out of bounds");
    }
    for case in ["zero", "zero_remainder"] {
        run_fail_with_args("indices", &[case]).assert_stderr_contains("divisor of zero");
    }

    let mir = rfs::read_to_string("indices.mir");
    let body = |name: &str| {
        mir.split_once(&format!("fn {name}(")).unwrap().1.split_once("\n}").unwrap().0
    };
    for name in [
        "remainder",
        "masked",
        "quotient",
        "before_guard",
        "shifted",
        "widened",
        "widened_guard",
        "plus",
        "minus",
        "complement",
        "byte_complement",
        "divided_remainder",
        "shifted_remainder",
        "masked_remainder",
        "within_quotient",
        "quotient_offset",
        "last_quotient",
        "word_index",
        "narrowed_byte",
        "narrowed_top",
        "shared_index",
        "shared_offset",
        "shared_prior",
    ] {
        assert!(!body(name).contains("index out of bounds"), "{name}\n{mir}");
    }
    for name in checked.iter().copied().chain(["divisor"]) {
        assert!(body(name).contains("index out of bounds"), "{name}\n{mir}");
    }
    assert!(body("divisor").contains("divisor of zero"), "{mir}");
    assert!(body("dynamic_remainder").contains("divisor of zero"), "{mir}");
    for name in ["named_remainder", "disjoint_indices"] {
        assert!(body(name).contains("_0 = const true;"), "{name}\n{mir}");
    }
    assert!(body("moved_remainder").contains("_0 = const false;"), "{mir}");
    for name in ["remainder_edge", "overlapping_indices", "dynamic_remainder"] {
        assert!(body(name).contains(" = Lt("), "{name}\n{mir}");
    }
}
