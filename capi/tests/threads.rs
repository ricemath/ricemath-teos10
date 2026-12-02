//! Compare caller-owned results and error details across concurrent C calls.

use ricemath_teos10_capi::{self as capi, RmTeos10ErrorDetail};

type TestResult<T> = Result<T, Box<dyn core::error::Error>>;
type Outcome = (i32, Vec<u64>, RmTeos10ErrorDetail);

#[derive(Debug)]
struct Row<'a> {
    function: &'a str,
    orders: [u32; 3],
    args: [f64; 7],
}

fn detail() -> RmTeos10ErrorDetail {
    RmTeos10ErrorDetail {
        code: 85,
        set: 85,
        expected: 85,
        found: 85,
        index: 85,
        expected_value: 85.0,
        found_value: 85.0,
        field: [85; 32],
        reason: [85; 128],
    }
}

fn rows() -> TestResult<Vec<Row<'static>>> {
    let mut lines = include_str!("../../tests/fixtures/values.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'));
    let columns: Vec<_> = lines.next().ok_or("missing columns")?.split('\t').collect();
    let col = |name: &str| {
        columns
            .iter()
            .position(|&c| c == name)
            .ok_or("missing column")
    };
    let (function, variant, error) = (col("function")?, col("variant")?, col("error")?);
    let arg_cols: Vec<_> = (1..=7)
        .map(|i| col(&format!("a{i}")))
        .collect::<Result<_, _>>()?;
    let mut selected = Vec::new();
    let mut counts = [
        ("gibbs", 0, false),
        ("rho_t", 0, false),
        ("pt_from_ct", 0, false),
        ("n_squared", 0, false),
    ];
    for line in lines {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), columns.len());
        let field = |c| fields.get(c).copied().ok_or("missing field");
        let name = field(function)?;
        let Some(count) = counts.iter_mut().find(|count| count.0 == name) else {
            continue;
        };
        count.1 += 1;
        count.2 |= if name == "gibbs" {
            field(error)? == "InvalidInput:order"
        } else {
            field(error)?.starts_with("InvalidInput:")
        };
        let mut row = Row {
            function: name,
            orders: [0; 3],
            args: [0.0; 7],
        };
        for (out, value) in row.args.iter_mut().zip(&arg_cols) {
            let value = field(*value)?;
            if value != "-" {
                *out = value.parse()?;
            }
        }
        if field(variant)? != "-" {
            for (out, value) in row.orders.iter_mut().zip(field(variant)?.split(',')) {
                *out = value.parse()?;
            }
        }
        selected.push(row);
    }
    for ((name, count, has_error), expected) in counts.into_iter().zip([1180, 130, 29, 32]) {
        assert_eq!(count, expected, "{name}");
        assert!(has_error, "missing error coverage: {name}");
    }
    Ok(selected)
}

fn call(row: &Row<'_>) -> Outcome {
    let [a, b, c, d, e, f, g] = row.args;
    let [ns, nt, np] = row.orders;
    let mut out = -12345.5_f64;
    let mut detail = detail();
    let code = match row.function {
        // SAFETY: each call has disjoint, aligned, caller-owned writable outputs.
        "gibbs" => unsafe {
            capi::rm_teos10_gibbs(ns, nt, np, a, b, c, &raw mut out, &raw mut detail)
        },
        // SAFETY: each call has disjoint, aligned, caller-owned writable outputs.
        "rho_t" => unsafe { capi::rm_teos10_rho_t(a, b, c, &raw mut out, &raw mut detail) },
        // SAFETY: each call has disjoint, aligned, caller-owned writable outputs.
        "pt_from_ct" => unsafe { capi::rm_teos10_pt_from_ct(a, b, &raw mut out, &raw mut detail) },
        // SAFETY: each call has disjoint, aligned, caller-owned writable outputs.
        _ => unsafe {
            capi::rm_teos10_n_squared(a, b, c, d, e, f, g, &raw mut out, &raw mut detail)
        },
    };
    (code, vec![out.to_bits()], detail)
}

fn profile() -> Outcome {
    let (sa, ct, p) = ([34.0, 34.1, 34.2], [15.0, 13.5, 12.0], [0.0, 250.0, 500.0]);
    let (mut n2, mut mid) = ([0.0_f64; 2], [0.0_f64; 2]);
    let mut detail = detail();
    // SAFETY: three readable inputs per array, two disjoint writable outputs per array.
    let code = unsafe {
        capi::rm_teos10_n_squared_profile(
            sa.as_ptr(),
            ct.as_ptr(),
            p.as_ptr(),
            sa.len(),
            9.81,
            n2.as_mut_ptr(),
            mid.as_mut_ptr(),
            &raw mut detail,
        )
    };
    (
        code,
        n2.into_iter().chain(mid).map(f64::to_bits).collect(),
        detail,
    )
}

#[test]
fn four_threads_match_single_thread() -> TestResult<()> {
    let rows = rows()?;
    let baseline: Vec<_> = rows.iter().map(call).collect();
    let profile_baseline = profile();
    std::thread::scope(|scope| {
        for thread in 0..4 {
            let (rows, baseline, profile_baseline) = (&rows, &baseline, &profile_baseline);
            scope.spawn(move || {
                let start = thread * rows.len() / 4;
                for round in 0..3 {
                    for (row, expected) in rows
                        .iter()
                        .zip(baseline)
                        .cycle()
                        .skip(start)
                        .take(rows.len())
                    {
                        assert_eq!(
                            &call(row),
                            expected,
                            "thread {thread}, round {round}, {row:?}"
                        );
                    }
                    assert_eq!(
                        &profile(),
                        profile_baseline,
                        "thread {thread}, round {round}"
                    );
                }
            });
        }
    });
    Ok(())
}
