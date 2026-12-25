//! Coverage of the Ada uncertainty forms: each C function with a `_u` or `_propagate` form has a
//! same-name overload in ada/ that takes `Measured` inputs, or is in the short reasoned list below.
//! Feature (Given/When/Then): `tests/features/ada_uncertain_coverage.feature`.

use std::collections::BTreeSet;
use std::fs;

/// Functions that cannot have an Ada form. Each entry: C name, reason. "Not written yet" is no reason.
/// Empty today: every function of the headers has an Ada form (`Gibbs` and `Gibbs_Ice` included).
const EXCLUDED: &[(&str, &str)] = &[];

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

/// Split Ada text at each `;` outside parentheses (a parameter list has its own `;`).
fn split_decls(code: &str) -> Vec<String> {
    let (mut depth, mut cur, mut out) = (0_i32, String::new(), Vec::new());
    for c in code.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        if c == ';' && depth == 0 {
            out.push(core::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    out.push(cur);
    out
}

/// Lower-case names of the Ada functions whose declaration mentions `Measured`.
fn ada_forms(dir: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for e in fs::read_dir(dir).expect(dir) {
        let p = e.expect("entry").path();
        if p.extension().is_none_or(|x| x != "ads") {
            continue;
        }
        let text = fs::read_to_string(&p).expect("ads file");
        let code: String = text
            .lines()
            .filter(|l| !l.trim_start().starts_with("--"))
            .collect::<Vec<_>>()
            .join("\n");
        for decl in split_decls(&code) {
            let toks: Vec<&str> = decl.split_whitespace().collect();
            if let Some(i) = toks.iter().position(|t| t.eq_ignore_ascii_case("function")) {
                if let Some(name) = toks.get(i + 1) {
                    if decl.contains("Measured") {
                        out.insert(name.to_lowercase());
                    }
                }
            }
        }
    }
    out
}

/// C names (with the form kind) whose Ada form is missing.
fn missing(
    ada: &BTreeSet<String>,
    measured: &BTreeSet<String>,
    prop: &BTreeSet<String>,
) -> Vec<String> {
    let excluded: BTreeSet<&str> = EXCLUDED.iter().map(|e| e.0).collect();
    let mut out: Vec<String> = measured
        .iter()
        .chain(prop.iter())
        .filter(|n| !excluded.contains(n.as_str()) && !ada.contains(n.as_str()))
        .cloned()
        .collect();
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
fn every_c_uncertainty_form_has_an_ada_form() {
    let (m, p) = headers();
    assert!(
        m.len() > 20 && p.len() > 20,
        "header parse found too few functions"
    );
    let gaps = missing(&ada_forms("ada/src"), &m, &p);
    assert!(gaps.is_empty(), "missing Ada forms: {gaps:?}");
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
    // Works on a temporary copy of the Ada sources: the repo files are not touched.
    let tmp = std::env::temp_dir().join(format!("ada_cov_{}", std::process::id()));
    fs::create_dir_all(&tmp).expect("tmp dir");
    for e in fs::read_dir("ada/src").expect("ada/src") {
        let p = e.expect("entry").path();
        if p.extension().is_some_and(|x| x == "ads") {
            let t = fs::read_to_string(&p).expect("ads");
            let name = p.file_name().expect("name");
            fs::write(tmp.join(name), t).expect("copy");
        }
    }
    let (m, p) = headers();
    let target = m
        .iter()
        .find(|n| !EXCLUDED.iter().any(|e| e.0 == n.as_str()))
        .expect("one function")
        .clone();
    for e in fs::read_dir(&tmp).expect("tmp") {
        let f = e.expect("entry").path();
        let t = fs::read_to_string(&f).expect("ads");
        let broken: Vec<String> = split_decls(&t)
            .iter()
            .map(|d| {
                if d.contains("Measured")
                    && d.to_lowercase()
                        .split_whitespace()
                        .zip(d.to_lowercase().split_whitespace().skip(1))
                        .any(|(a, b)| a == "function" && b == target)
                {
                    d.replace("Measured", "Removed")
                } else {
                    d.clone()
                }
            })
            .collect();
        fs::write(&f, broken.join(";")).expect("write");
    }
    let gaps = missing(&ada_forms(tmp.to_str().expect("utf8")), &m, &p);
    let _ = fs::remove_dir_all(&tmp);
    assert!(gaps.contains(&target), "{gaps:?}");
}
