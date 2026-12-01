//! README examples and the complete crate-root function index.

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_teos10::Error> {
    use ricemath_teos10::{ct_from_t, pt0_from_t, rho_t};
    let sa = 35.0_f64; // Absolute Salinity, g/kg
    let t = 10.0; // In-situ temperature, degrees C (ITS-90)
    let p = 1000.0; // Sea pressure, dbar
    let density = rho_t(sa, t, p)?; // kg/m^3
    let pt = pt0_from_t(sa, t, p)?; // Potential temperature at 0 dbar, degrees C
    let ct = ct_from_t(sa, t, p)?; // Conservative Temperature, degrees C
    assert!(density.is_finite() && pt.is_finite() && ct.is_finite());
    assert!(pt < t);
    Ok(())
}

#[test]
fn readme_rust_blocks_match_test_bodies() {
    // Given the README, when Rust blocks are extracted, then each has a runnable test body.
    let readme = include_str!("../README.md");
    let tests = include_str!("doc_examples.rs");
    let mut count = 0;
    for block in readme.split("```rust\n").skip(1) {
        let body = block.split("```").next().unwrap();
        let mut indented = String::new();
        for line in body.lines() {
            indented.push_str("    ");
            indented.push_str(line);
            indented.push('\n');
        }
        assert!(
            tests.contains(&indented),
            "README Rust block needs a matching test"
        );
        count += 1;
    }
    assert_eq!(count, 1);
}

#[test]
fn readme_indexes_every_root_function() {
    // Given root re-exports, when reading the index, then every function has its own row.
    let root = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
    let mut count = 0;
    for export in root.split("pub use ").skip(1) {
        let declaration = export.split(';').next().unwrap();
        if declaration.starts_with("error::") || declaration.starts_with("float::") {
            continue;
        }
        let (_, names) = declaration.split_once("::").unwrap();
        for name in names.split(|c: char| c == '{' || c == '}' || c == ',' || c.is_whitespace()) {
            if !name.is_empty() {
                assert!(
                    readme.contains(&format!("| `{name}` |")),
                    "missing index row: {name}"
                );
                count += 1;
            }
        }
    }
    assert_eq!(count, 38);
}
