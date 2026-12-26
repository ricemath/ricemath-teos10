//! Time per row of a Rust loop and of one bulk call (dependency-free).
//!
//! Run: `cargo test --offline --release --bench bulk_calls -- --nocapture`.
//! Method: for each row count, five samples of the full column; the value is the median in
//! nanoseconds per row. Inputs and outputs go through `black_box`. The bulk call is
//! `ricemath_teos10::bulk::call_batch`. Each line printed starts with `bulk_bench`.

use core::hint::black_box;
use ricemath_teos10::bulk::{call_batch, function_id};
use ricemath_teos10::{rho, sa_from_sp};
use std::time::Instant;

fn median_ns(rows: u32, mut f: impl FnMut()) -> f64 {
    let mut samples = Vec::new();
    for _ in 0..5 {
        let start = Instant::now();
        f();
        samples.push(start.elapsed().as_secs_f64() * 1e9 / f64::from(rows));
    }
    samples.sort_by(f64::total_cmp);
    samples.get(2).copied().unwrap_or(f64::NAN)
}

fn column(rows: u32, base: f64, step: f64, cycle: u32) -> Vec<f64> {
    (0..rows)
        .map(|i| base + f64::from(i % cycle) * step)
        .collect()
}

/// Given the two functions and two row counts, when timed, then each time per row is finite.
#[test]
fn bulk_call_timings() {
    for rows in [1000_u32, 100_000] {
        let sa = column(rows, 30.0, 0.1, 100);
        let ct = column(rows, 0.5, 0.4, 50);
        let p = column(rows, 0.0, 100.0, 40);
        let n = rows as usize;
        let delta = vec![0.002; n];
        let mut out = vec![0.0; n];
        let mut status = vec![0_i32; n];
        let rho_id = function_id("rho").unwrap();
        let sa_id = function_id("sa_from_sp").unwrap();

        let loop_rho = median_ns(rows, || {
            for i in 0..n {
                out[i] = rho(black_box(sa[i]), black_box(ct[i]), black_box(p[i])).unwrap();
            }
            black_box(&out);
        });
        let bulk_rho = median_ns(rows, || {
            let mut o = [out.as_mut_slice()];
            call_batch(rho_id, &[&sa, &ct, &p], &mut o, &mut status).unwrap();
            black_box(&out);
        });
        let loop_sa = median_ns(rows, || {
            for i in 0..n {
                out[i] = sa_from_sp(black_box(sa[i]), black_box(delta[i])).unwrap();
            }
            black_box(&out);
        });
        let bulk_sa = median_ns(rows, || {
            let mut o = [out.as_mut_slice()];
            call_batch(sa_id, &[&sa, &delta], &mut o, &mut status).unwrap();
            black_box(&out);
        });
        for (name, l, b) in [
            ("rho", loop_rho, bulk_rho),
            ("sa_from_sp", loop_sa, bulk_sa),
        ] {
            println!("bulk_bench {name} {rows} rust_loop {l:.1} bulk {b:.1} ns/row");
            assert!(l.is_finite() && l > 0.0 && b.is_finite() && b > 0.0);
        }
    }
}
