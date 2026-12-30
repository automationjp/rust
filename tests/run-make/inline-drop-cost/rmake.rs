//@ needs-unwind

use run_make_support::{rfs, rustc};

fn main() {
    for panic in ["abort", "unwind"] {
        rustc()
            .input("inputs.rs")
            .crate_type("lib")
            .arg(format!("-Cpanic={panic}"))
            .arg("-Zmir-opt-level=0")
            .arg("-Zmir-enable-passes=+Inline")
            .arg("-Zinline-mir-hint-threshold=30")
            .arg("-Zinline-mir-threshold=30")
            .opt()
            .emit("mir")
            .run();
        let mir = rfs::read_to_string("inputs.mir");
        for (name, expected) in [
            ("trivial", true),
            ("first", panic == "abort"),
            ("second", panic == "abort"),
            ("both", false),
        ] {
            let body =
                mir.split_once(&format!("fn {name}(")).unwrap().1.split_once("\n}").unwrap().0;
            assert_eq!(body.contains("inlined pair::<"), expected, "{panic} {name}\n{mir}");
            assert_eq!(body.contains("= pair::<"), !expected, "{panic} {name}\n{mir}");
        }
    }
}
