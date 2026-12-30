// Only the producer's mode varies. The consumer always runs its MIR inliner.
use run_make_support::{rfs, rustc};

fn main() {
    for opt in [0, 3] {
        for inline in ["no", "yes"] {
            rustc()
                .input("sig.rs")
                .crate_type("rlib")
                .arg(format!("-Copt-level={opt}"))
                .arg(format!("-Zinline-mir={inline}"))
                .run();
            rustc()
                .input("caller.rs")
                .crate_type("lib")
                .extern_("sig", "libsig.rlib")
                .opt()
                .emit("mir")
                .run();
            let mir = rfs::read_to_string("caller.mir");
            let body = |name: &str| {
                mir.split_once(&format!("fn {name}(")).unwrap().1.split_once("\n}").unwrap().0
            };
            let skipped = opt == 0 && inline == "no";
            assert_eq!(body("inferred").contains("wide("), skipped, "{opt} {inline}\n{mir}");
            assert!(body("prohibited").contains("never("), "{opt} {inline}\n{mir}");
            assert!(!body("hinted").contains("hint("), "{opt} {inline}\n{mir}");
        }
    }
}
