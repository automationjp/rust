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
    for name in ["swapped", "remainder", "masked"] {
        assert!(body(name).contains("as u8 (IntToInt)"), "{name}\n{mir}");
    }
    for name in ["unknown", "wider", "wider_remainder", "or_mask"] {
        assert!(body(name).contains("narrow("), "{name}\n{mir}");
    }
    assert!(body("lossy").contains("truncate("), "{mir}");
    assert!(body("widening").contains("widen("), "{mir}");
    assert!(body("forbidden").contains("keep("), "{mir}");
}
