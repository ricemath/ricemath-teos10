//! Guardrails of the native Go propagation: standard library only, every scenario tested.

use std::fs;

#[test]
fn go_propagation_uses_the_standard_library_only() {
    let src = fs::read_to_string("go/uncertain.go").expect("go/uncertain.go");
    let imports: Vec<&str> = src
        .lines()
        .skip_while(|l| !l.starts_with("import ("))
        .skip(1)
        .take_while(|l| !l.starts_with(')'))
        .collect();
    assert!(imports.len() > 1, "no imports found");
    for l in imports {
        assert!(!l.contains('.'), "import with a dot: {l}");
    }
    let m = fs::read_to_string("go/go.mod").expect("go/go.mod");
    assert!(!m.contains("require"), "go.mod must have no requirement");
}

#[test]
fn go_propagation_test_file_names_every_scenario() {
    let t = fs::read_to_string("go/uncertain_test.go").expect("go/uncertain_test.go");
    for name in [
        "IndependentAndCorrelated",
        "InvalidStdDev",
        "RangeBoundaries",
        "CornersAndSimultaneousSeams",
        "JumpAvailability",
    ] {
        assert!(t.contains(name), "missing test {name}");
    }
}
