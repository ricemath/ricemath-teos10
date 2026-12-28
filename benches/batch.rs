//! Dependency-free batch timings and checks of the published benchmark table.

use core::fmt::Write as _;
use core::hint::black_box;
use ricemath_teos10::batch::{batch_kernel, sa_from_sp_batch, sp_from_sr_batch, sr_from_sp_batch};
use ricemath_teos10::{Error, Float, sa_from_sp, sp_from_sr, sr_from_sp};
use std::time::Instant;

type Lane<T> = Result<T, Error>;

/// Given the benchmark document, its table covers every function, type and length.
#[test]
fn benchmark_table_covers_batches() {
    let doc = std::fs::read_to_string("docs/benchmarks.md").unwrap();
    assert!(doc.contains("| Function | Type | Elements | Scalar loop ns/element | SIMD batch before ns/element | SIMD batch after ns/element |"));
    let rows: Vec<_> = doc
        .lines()
        .filter(|line| line.starts_with("| `") && line.contains("_batch` |"))
        .collect();
    assert_eq!(rows.len(), 18);
    for name in ["sr_from_sp", "sp_from_sr", "sa_from_sp"] {
        for ty in ["f32", "f64"] {
            for len in ["64", "1000", "100000"] {
                let prefix = format!("| `{name}_batch` | {ty} | {len} |");
                let matches: Vec<_> = rows.iter().filter(|row| row.starts_with(&prefix)).collect();
                assert_eq!(matches.len(), 1, "{prefix}");
                let cells: Vec<_> = matches[0].split('|').map(str::trim).collect();
                assert_eq!(cells.len(), 8);
                for value in &cells[4..7] {
                    let value: f64 = value.parse().unwrap();
                    assert!(value.is_finite() && value > 0.0);
                }
            }
        }
    }
    assert!(doc.contains("cargo bench --offline --locked -j 2 --bench batch"));
    assert!(doc.contains("--features simd"));
    assert!(doc.contains("RM_TEOS10_FORCE_SCALAR=1"));
    assert!(doc.contains("Processor family:"));
    assert!(doc.contains("Compiler:"));
}

/// Given the README, it explains feature selection and the lane bit contract.
#[test]
fn readme_explains_simd() {
    let readme = std::fs::read_to_string("README.md").unwrap();
    assert!(readme.contains("features = [\"simd\"]"));
    assert!(readme.contains("same bits as the scalar function"));
    assert!(readme.contains("docs/benchmarks.md"));
}

/// Run only on request. Cargo's stable test harness supplies the benchmark entry point.
#[test]
#[ignore = "timings: run cargo bench --bench batch -- --test --ignored --nocapture"]
fn measure_batches() {
    println!("kernel: {}", batch_kernel());
    println!("{}", measure_type::<f32>("f32"));
    println!("{}", measure_type::<f64>("f64"));
}

/// Measure both paths on the same data; allocation and validation are outside the timer.
fn measure_type<T: Float>(ty: &str) -> String {
    let mut rows = String::new();
    for len in [64_u32, 1000, 100_000] {
        let input: Vec<_> = (0..len)
            .map(|i| T::from_f64(0.25 + f64::from(i % 160) * 0.25))
            .collect();
        let delta: Vec<_> = (0..len)
            .map(|i| T::from_f64(f64::from(i % 7) * 0.001))
            .collect();
        for name in ["sr_from_sp", "sp_from_sr", "sa_from_sp"] {
            let mut expected = vec![Ok(T::ZERO); input.len()];
            let mut out = expected.clone();
            scalar(name, &input, &delta, &mut expected);
            batch(name, &input, &delta, &mut out);
            for (got, want) in out.iter().zip(&expected) {
                assert_eq!(
                    got.map(|v| v.to_f64().to_bits()),
                    want.map(|v| v.to_f64().to_bits())
                );
            }
            let repeats = (2_000_000 / len).max(20);
            let scalar_ns = time(repeats, len, || scalar(name, &input, &delta, &mut out));
            let batch_ns = time(repeats, len, || batch(name, &input, &delta, &mut out));
            assert!(
                writeln!(
                    rows,
                    "{name}_batch | {ty} | {len} | {scalar_ns:.3} | {batch_ns:.3}"
                )
                .is_ok()
            );
        }
    }
    rows
}

/// Return the median of seven samples in nanoseconds per element, after warmup.
fn time(mut repeats: u32, len: u32, mut run: impl FnMut()) -> f64 {
    run();
    // A short calibration keeps samples large enough for the timer resolution.
    let start = Instant::now();
    for _ in 0..repeats {
        run();
    }
    if start.elapsed().as_millis() < 10 {
        repeats *= 10;
    }
    let mut samples = [0.0_f64; 7];
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..repeats {
            run();
        }
        *sample = start.elapsed().as_secs_f64() * 1e9 / f64::from(repeats) / f64::from(len);
    }
    samples.sort_by(f64::total_cmp);
    samples[3]
}

/// Keep inputs and the entire output visible to the optimizer in each timed call.
fn scalar<T: Float>(name: &str, input: &[T], delta: &[T], out: &mut [Lane<T>]) {
    let input = black_box(input);
    let delta = black_box(delta);
    for ((value, anomaly), result) in input.iter().zip(delta).zip(out.iter_mut()) {
        *result = match name {
            "sr_from_sp" => sr_from_sp(*value),
            "sp_from_sr" => sp_from_sr(*value),
            _ => sa_from_sp(*value, *anomaly),
        };
    }
    black_box(out);
}

/// Use public dispatch so that the reported kernel is the measured kernel.
fn batch<T: Float>(name: &str, input: &[T], delta: &[T], out: &mut [Lane<T>]) {
    let result = match name {
        "sr_from_sp" => sr_from_sp_batch(black_box(input), black_box(out)),
        "sp_from_sr" => sp_from_sr_batch(black_box(input), black_box(out)),
        _ => sa_from_sp_batch(black_box(input), black_box(delta), black_box(out)),
    };
    assert!(result.is_ok());
    black_box(out);
}
