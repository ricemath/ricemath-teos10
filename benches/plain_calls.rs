//! Time per call of the three most used scalar functions (dependency-free).
//!
//! Run: `cargo test --offline --release --bench plain_calls -- --nocapture`.
//! Method: each sample calls the function 200000 times over cycling inputs; the value is the
//! median of seven samples in nanoseconds per call. Inputs and outputs go through `black_box`.

use core::hint::black_box;
use ricemath_teos10::{ct_from_t, rho, sa_from_sp};
use std::time::Instant;

fn median_ns(mut f: impl FnMut(usize) -> f64) -> f64 {
    const CALLS: usize = 200_000;
    let mut samples = Vec::new();
    for _ in 0..7 {
        let start = Instant::now();
        let mut acc = 0.0;
        for i in 0..CALLS {
            acc += f(i);
        }
        black_box(acc);
        samples.push(start.elapsed().as_secs_f64() * 1e9 / CALLS as f64);
    }
    samples.sort_by(f64::total_cmp);
    samples[3]
}

/// Given the three functions, when timed, then each time per call is finite and positive.
#[test]
fn plain_call_timings() {
    let sa = |i: usize| 30.0 + (i % 100) as f64 * 0.1;
    let t = |i: usize| 0.5 + (i % 50) as f64 * 0.4;
    let p = |i: usize| (i % 40) as f64 * 100.0;
    let rows = [
        (
            "rho",
            median_ns(|i| rho(black_box(sa(i)), black_box(t(i)), black_box(p(i))).unwrap()),
        ),
        (
            "ct_from_t",
            median_ns(|i| ct_from_t(black_box(sa(i)), black_box(t(i)), black_box(p(i))).unwrap()),
        ),
        (
            "sa_from_sp",
            median_ns(|i| sa_from_sp(black_box(sa(i)), black_box(0.002)).unwrap()),
        ),
    ];
    for (name, ns) in rows {
        println!("plain_call {name} f64 {ns:.1} ns/call");
        assert!(ns.is_finite() && ns > 0.0);
    }
}
