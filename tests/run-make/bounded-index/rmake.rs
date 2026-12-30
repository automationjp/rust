use run_make_support::{rfs, run, run_fail_with_args, rustc};

fn main() {
    rustc().input("indices.rs").opt().emit("mir,link").run();
    run("indices");
    for case in ["short", "wide", "dynamic", "shift_edge", "variable_shift"] {
        run_fail_with_args("indices", &[case]).assert_stderr_contains("index out of bounds");
    }
    run_fail_with_args("indices", &["zero"]).assert_stderr_contains("divisor of zero");

    let mir = rfs::read_to_string("indices.mir");
    let body = |name: &str| {
        mir.split_once(&format!("fn {name}(")).unwrap().1.split_once("\n}").unwrap().0
    };
    for name in ["remainder", "masked", "quotient", "before_guard", "shifted"] {
        assert!(!body(name).contains("index out of bounds"), "{name}\n{mir}");
    }
    for name in ["short", "wide", "divisor", "shift_edge", "variable_shift"] {
        assert!(body(name).contains("index out of bounds"), "{name}\n{mir}");
    }
    assert!(body("divisor").contains("divisor of zero"), "{mir}");
}
