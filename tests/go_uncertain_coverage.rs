//! Coverage of the Go uncertainty forms: each C function with a `_u` or `_propagate` form has a
//! `U` and a `Propagate` form in go/, or is in the short reasoned list below.
//! Feature (Given/When/Then): `tests/features/go_uncertain_coverage.feature`.

use std::collections::BTreeSet;
use std::fs;

/// Functions that cannot have a Go form. Each entry: C name, reason. "Not written yet" is no reason.
const EXCLUDED: &[(&str, &str)] = &[];

fn camel(snake: &str) -> String {
    snake
        .split('_')
        .map(|w| {
            let mut c = w.chars();
            c.next().map_or(String::new(), |f| {
                f.to_uppercase().collect::<String>() + c.as_str()
            })
        })
        .collect()
}

/// Names X of `rm_teos10_X<suffix>(` in a header; the `_f32` form counts with its f64 form.
fn header_names(path: &str, suffix: &str) -> BTreeSet<String> {
    let text = fs::read_to_string(path).expect(path);
    let key = format!("{suffix}(");
    text.lines()
        .filter_map(|l| l.split("int32_t rm_teos10_").nth(1))
        .filter_map(|r| r.split(&key).next().filter(|_| r.contains(&key)))
        .map(|n| n.strip_suffix("_f32").unwrap_or(n).to_string())
        .collect()
}

fn go_source() -> String {
    let mut all = String::new();
    for e in fs::read_dir("go").expect("go/") {
        let p = e.expect("entry").path();
        let name = p
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        if p.extension().is_some_and(|x| x == "go") && !name.ends_with("_test.go") {
            all.push_str(&fs::read_to_string(&p).expect("go file"));
        }
    }
    all
}

/// Names of the C functions whose Go form is missing, as `c_name: GoName`.
fn missing(go: &str, measured: &BTreeSet<String>, prop: &BTreeSet<String>) -> Vec<String> {
    let excluded: BTreeSet<&str> = EXCLUDED.iter().map(|e| e.0).collect();
    let mut out = Vec::new();
    for n in measured.iter().chain(prop.iter()) {
        if excluded.contains(n.as_str()) {
            continue;
        }
        let g = camel(n);
        if measured.contains(n) && !go.contains(&format!("func {g}U[")) {
            out.push(format!("{n}: {g}U"));
        }
        if prop.contains(n) && !go.contains(&format!("func {g}Propagate[")) {
            out.push(format!("{n}: {g}Propagate"));
        }
    }
    out.sort();
    out.dedup();
    out
}

fn headers() -> (BTreeSet<String>, BTreeSet<String>) {
    (
        header_names("capi/include/ricemath_teos10_measured.h", "_u"),
        header_names("capi/include/ricemath_teos10_propagate.h", "_propagate"),
    )
}

#[test]
fn every_c_uncertainty_form_has_a_go_form() {
    let (m, p) = headers();
    assert!(
        m.len() > 20 && p.len() > 20,
        "header parse found too few functions"
    );
    let gaps = missing(&go_source(), &m, &p);
    assert!(gaps.is_empty(), "missing Go forms: {gaps:?}");
}

#[test]
fn exclusion_reasons_are_real() {
    for (name, reason) in EXCLUDED {
        let r = reason.to_lowercase();
        assert!(
            reason.len() > 15 && !r.contains("not written") && !r.contains("todo"),
            "{name}"
        );
    }
}

#[test]
fn removing_one_form_fails_and_names_the_function() {
    let (m, p) = headers();
    let go = go_source();
    let first = m.iter().next().expect("one function");
    let g = camel(first);
    let broken = go.replace(&format!("func {g}U["), "func removedU[");
    let gaps = missing(&broken, &m, &p);
    assert!(
        gaps.iter().any(|x| x.contains(&format!("{g}U"))),
        "{gaps:?}"
    );
    let broken = go.replace(&format!("func {g}Propagate["), "func removedP[");
    if p.contains(first) {
        let gaps = missing(&broken, &m, &p);
        assert!(
            gaps.iter().any(|x| x.contains(&format!("{g}Propagate"))),
            "{gaps:?}"
        );
    }
}
