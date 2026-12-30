// The qualified helper is available to MIR inlining, but availability alone must not
// cause us to duplicate the panic path at callers with arbitrary inputs.
use run_make_support::{rfs, rustc};

fn main() {
    rustc().input("guard.rs").crate_type("rlib").opt().run();
    rustc()
        .input("caller.rs")
        .crate_type("lib")
        .extern_("guard", "libguard.rlib")
        .opt()
        .emit("mir")
        .run();
    let mir = rfs::read_to_string("caller.mir");
    let body = |name: &str| {
        mir.split_once(&format!("fn {name}(")).unwrap().1.split_once("\n}").unwrap().0
    };
    assert!(body("masked").contains("as u8 (IntToInt)"), "{mir}");
    assert!(body("unknown").contains("narrow("), "{mir}");
    assert!(body("wider").contains("narrow("), "{mir}");
    assert!(body("forbidden").contains("keep("), "{mir}");
}
