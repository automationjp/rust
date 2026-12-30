use run_make_support::{rfs, run, run_fail_with_args, rustc};

fn main() {
    rustc().input("index.rs").opt().emit("mir,link").run();
    run("index");
    run_fail_with_args("index", &["empty"]).assert_stderr_contains("divisor of zero");
    run_fail_with_args("index", &["short"]).assert_stderr_contains("index out of bounds");

    let mir = rfs::read_to_string("index.mir");
    let body = |name: &str| {
        mir.split_once(&format!("fn {name}(")).unwrap().1.split_once("\n}").unwrap().0
    };
    assert!(body("ring").contains("divisor of zero"), "{mir}");
    assert!(!body("ring").contains("index out of bounds"), "{mir}");
    assert!(body("independent").contains("index out of bounds"), "{mir}");
}
