//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/values.tsv` (f64) or
//! `values_f32.tsv` (f32). The rules of the routes O and X are written in the header of each
//! fixture file and in the doc of [`replay`]. The helper collects every failed check and
//! panics at the end with the text `failed rows` and the list. `tests/replay_guard.rs` proves
//! that the helper rejects wrong results.
//!
//! A function under test is given as a closure `|variant, args|`: `variant` is the text of the
//! column `variant` (`-`, or a derivative order such as `0,1,0`; a test file parses it itself)
//! and `args` holds the numeric arguments `a1` .. `a7` of the row (those that are not `-`) in
//! the order of the signature. Examples: `|_, a| pt_from_t(a[0], a[1], a[2], a[3])`,
//! `|v, a| { let o = order(v); gibbs(o[0], o[1], o[2], a[0], a[1], a[2]) }`.
//!
//! The module has one public function, so that no test file has unused items of it (the
//! lint `dead_code` is an error in the gate).
#![cfg(test)]

use std::fs;
use std::path::PathBuf;

use ricemath_teos10::{Error, Float};

/// One fixture file: the column names and the data rows (the header lines `#` are skipped).
struct Table {
    name: String,
    columns: Vec<String>,
    rows: Vec<Vec<String>>,
}

impl Table {
    /// Reads `tests/fixtures/values.tsv` (f64) or `values_f32.tsv` (f32).
    fn read<T: Float>() -> Self {
        let name = if T::MANTISSA_DIGITS == 53 {
            "values.tsv"
        } else {
            "values_f32.tsv"
        };
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
            .iter()
            .collect();
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<String> = lines
            .next()
            .unwrap_or_else(|| panic!("{name}: no column line"))
            .split('\t')
            .map(str::to_string)
            .collect();
        let rows: Vec<Vec<String>> = lines
            .map(|l| {
                let f: Vec<String> = l.split('\t').map(str::to_string).collect();
                assert_eq!(f.len(), columns.len(), "{name}: bad row {l:?}");
                f
            })
            .collect();
        Self {
            name: name.to_string(),
            columns,
            rows,
        }
    }

    /// The index of a column.
    fn col(&self, column: &str) -> usize {
        self.columns
            .iter()
            .position(|c| c == column)
            .unwrap_or_else(|| panic!("{}: no column {column}", self.name))
    }
}

/// A number field (shortest round-trip decimal text, `nan`, `inf`).
fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

/// An optional number field (`-` is none).
fn opt(field: &str) -> Option<f64> {
    (field != "-").then(|| num(field))
}

/// `err <= bound`, false for NaN: the form of every bound check of the helper.
fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error (`NoValue` or `InvalidInput`).
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The largest error of route O, in units of `eps * scale` of its row (the bound is `k`).
    pub(crate) worst: f64,
}

/// Replays every row of `function` through `f(variant, args)`.
///
/// - Column `error`: `NoValue` must give `Error::NoValue`; `InvalidInput:<name>` must give
///   `Error::InvalidInput` with that name.
/// - Route O, other rows: `|y - o| <= k * eps * scale` (`eps` of `T`).
/// - Route X: `|y - x| <= k * eps * scale + |x - o|` where the row has an `x` (the gsw value).
///
/// Panics with the list of failed rows, or when the function has no rows.
pub(crate) fn replay<T: Float, F: Fn(&str, &[T]) -> Result<T, Error>>(
    function: &str,
    f: F,
) -> Report {
    let t = Table::read::<T>();
    let (cf, cv, ce, co, cs, ck, cx) = (
        t.col("function"),
        t.col("variant"),
        t.col("error"),
        t.col("o"),
        t.col("scale"),
        t.col("k"),
        t.col("x"),
    );
    let arg_cols: Vec<usize> = (1..=7).map(|i| t.col(&format!("a{i}"))).collect();
    let eps = T::EPSILON.to_f64();
    let mut report = Report::default();
    let mut failures = Vec::new();
    for r in t.rows.iter().filter(|r| r[cf] == function) {
        report.rows += 1;
        let a: Vec<T> = arg_cols
            .iter()
            .filter_map(|&c| opt(&r[c]).map(T::from_f64))
            .collect();
        let at = format!(
            "{} {function} variant={} args={:?}",
            t.name,
            r[cv],
            a.iter().map(|v| v.to_f64()).collect::<Vec<_>>()
        );
        let got = f(&r[cv], &a);
        let error = r[ce].as_str();
        if error != "-" {
            report.error_rows += 1;
            let ok = match error.strip_prefix("InvalidInput:") {
                Some(want) => matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                None => matches!(got, Err(Error::NoValue { .. })),
            };
            if !ok {
                failures.push(format!("{at}: expected {error}, got {got:?}"));
            }
            continue;
        }
        let o = num(&r[co]);
        let y = match got {
            Ok(y) => y.to_f64(),
            Err(err) => {
                failures.push(format!("{at}: expected {o:e}, got the error {err:?}"));
                continue;
            }
        };
        let unit = eps * num(&r[cs]);
        let bound = num(&r[ck]) * unit;
        let err = (y - o).abs();
        if unit > 0.0 {
            report.worst = report.worst.max(err / unit);
        }
        if !within(err, bound) {
            failures.push(format!(
                "{at}: route O: got {y:e}, oracle {o:e}, error {err:e}, bound {bound:e}"
            ));
        }
        if let Some(x) = opt(&r[cx]) {
            report.x_rows += 1;
            if !within((y - x).abs(), bound + (x - o).abs()) {
                failures.push(format!("{at}: route X: got {y:e}, gsw {x:e}"));
            }
        }
    }
    assert!(report.rows > 0, "{}: no rows of {function}", t.name);
    assert!(
        failures.is_empty(),
        "{}: {} failed rows:\n{}",
        t.name,
        failures.len(),
        failures.join("\n")
    );
    eprintln!(
        "{} {function}: rows {} error_rows {} x_rows {} worst {:.3}",
        t.name, report.rows, report.error_rows, report.x_rows, report.worst
    );
    report
}
