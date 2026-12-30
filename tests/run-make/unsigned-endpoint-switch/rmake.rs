use run_make_support::{rfs, run, rustc};

fn main() {
    rustc().input("cases.rs").opt().emit("mir,link").run();
    run("cases");
    let mir = rfs::read_to_string("cases.mir");
    let body = |name: &str| {
        mir.split_once(&format!("fn {name}(")).unwrap().1.split_once("\n}").unwrap().0
    };
    for (names, value) in [
        (["below_one", "positive", "at_zero", "flipped"], 0),
        (["near_max", "at_max", "below_max", "not_max"], 255),
    ] {
        for name in names {
            assert!(
                body(name).contains(&format!("switchInt(copy _1) -> [{value}:")),
                "{name} still branches through a boolean\n{mir}",
            );
        }
    }
    for name in ["signed", "interior"] {
        assert!(body(name).contains("Lt("), "{mir}");
    }
}
