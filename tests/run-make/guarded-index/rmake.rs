use run_make_support::{rfs, run, run_fail_with_args, rustc};

fn main() {
    rustc().input("guarded.rs").opt().emit("mir,link").run();
    run("guarded");
    for case in ["short", "other", "overlap", "first", "second", "skipped"] {
        run_fail_with_args("guarded", &[case]).assert_stderr_contains("index out of bounds");
    }

    let mir = rfs::read_to_string("guarded.mir");
    let body = |name: &str| {
        mir.split_once(&format!("fn {name}(")).unwrap().1.split_once("\n}").unwrap().0
    };
    assert!(!body("guarded").contains("index out of bounds"), "{mir}");
    assert!(body("insufficient").contains("index out of bounds"), "{mir}");
    assert!(body("unrelated").contains("index out of bounds"), "{mir}");
    assert!(!body("window").contains("index out of bounds"), "{mir}");
    assert!(body("overlap").contains("index out of bounds"), "{mir}");
    let checks = |name: &str| body(name).matches("index out of bounds").count();
    assert_eq!(checks("descending"), 1, "{mir}");
    assert_eq!(checks("ascending"), 2, "{mir}");
    assert_eq!(checks("optional_first"), 2, "{mir}");
}
