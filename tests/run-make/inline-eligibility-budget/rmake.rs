use run_make_support::{rfs, rustc};

fn main() {
    for threshold in [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 32] {
        rustc()
            .input("budget.rs")
            .crate_type("rlib")
            .arg(format!("-Zcross-crate-inline-threshold={threshold}"))
            .opt()
            .run();
        rustc()
            .input("caller.rs")
            .crate_type("lib")
            .extern_("budget", "libbudget.rlib")
            .opt()
            .emit("mir")
            .run();
        let mir = rfs::read_to_string("caller.mir");
        let body = |name: &str| {
            mir.split_once(&format!("fn {name}(")).unwrap().1.split_once("\n}").unwrap().0
        };

        assert_eq!(body("passthrough").contains("identity("), threshold < 2, "{threshold}\n{mir}");
        assert!(body("terminal").contains("diverge("), "{threshold}\n{mir}");
        assert!(body("prefix").contains("prefix_call("), "{threshold}\n{mir}");
        assert_eq!(body("tiny").contains("at_limit("), threshold < 3, "{threshold}\n{mir}");
        assert_eq!(body("large").contains("over_limit("), threshold < 4, "{threshold}\n{mir}");
        assert_eq!(body("many_blocks").contains("branches("), threshold < 10, "{threshold}\n{mir}");
        assert_eq!(body("consecutive").contains("straight("), threshold < 8, "{threshold}\n{mir}");
        let conversion = body("at_cast_limit");
        assert_eq!(conversion.contains("checked("), threshold < 5, "{threshold}\n{mir}");
        assert_eq!(conversion.contains("as u8 (IntToInt)"), threshold >= 5, "{threshold}\n{mir}");
        assert!(body("over_cast_limit").contains("extra_step("), "{threshold}\n{mir}");
        assert!(body("call").contains("non_leaf("), "{threshold}\n{mir}");
    }
}
