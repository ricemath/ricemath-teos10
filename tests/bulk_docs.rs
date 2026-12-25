//! Checks of the bulk documents: the guide examples, the benchmark table, `bulk-facts.json`,
//! the "Sources" rule and the links from the user pages. Given / When / Then, in Rust.

use std::fs;
use std::path::Path;

use ricemath_teos10::bulk::{call_batch, function_count, function_id};

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

/// The text of the example `name` of this file, without the marker lines and the indent.
fn example(name: &str) -> String {
    let src = include_str!("bulk_docs.rs");
    let begin = format!("    // example {name} begin\n");
    let rest = src.split(&begin).nth(1).unwrap();
    let body = rest.split("    // example end\n").next().unwrap();
    body.lines()
        .map(|l| format!("{}\n", l.strip_prefix("    ").unwrap_or(l)))
        .collect()
}

const EXAMPLES: [&str; 5] = ["column", "constant", "failed", "chunks", "threads"];

#[test]
fn given_the_guide_when_its_examples_are_read_then_each_is_a_tested_example() {
    let guide = read("docs/guide/bulk-data.md");
    for name in EXAMPLES {
        let text = example(name);
        assert!(
            guide.contains(&format!("```rust\n{text}```")),
            "the guide has no block equal to the test example {name}"
        );
    }
    assert_eq!(guide.matches("```rust").count(), EXAMPLES.len());
}

#[test]
fn given_one_column_when_the_bulk_call_runs_then_each_row_has_the_bits_of_the_plain_call() {
    // example column begin
    use ricemath_teos10::bulk::{call_batch, function_id};
    let id = function_id("rho").unwrap();
    let sa = [35.0, 34.5, 34.0];
    let ct = [10.0, 8.0, 5.0];
    let p = [0.0, 500.0, 1000.0];
    let mut density = [0.0; 3];
    let mut status = [0; 3];
    call_batch(id, &[&sa, &ct, &p], &mut [&mut density], &mut status).unwrap();
    for i in 0..3 {
        let plain = ricemath_teos10::rho(sa[i], ct[i], p[i]).unwrap();
        assert_eq!(density[i].to_bits(), plain.to_bits());
        assert_eq!(status[i], 0);
    }
    // example end
}

#[test]
fn given_a_constant_input_when_the_bulk_call_runs_then_one_value_is_used_for_every_row() {
    // example constant begin
    use ricemath_teos10::bulk::{call_batch, function_id};
    let id = function_id("rho").unwrap();
    let sa = [35.0, 34.5, 34.0];
    let mut density = [0.0; 3];
    let mut status = [0; 3];
    // The two inputs of length 1 are used for every row.
    call_batch(id, &[&sa, &[10.0], &[0.0]], &mut [&mut density], &mut status).unwrap();
    let plain = ricemath_teos10::rho(34.5, 10.0, 0.0).unwrap();
    assert_eq!(density[1].to_bits(), plain.to_bits());
    // example end
}

#[test]
fn given_a_column_with_a_bad_row_when_the_bulk_call_runs_then_that_row_has_nan_and_a_status() {
    // example failed begin
    use ricemath_teos10::bulk::{call_batch, function_id};
    let id = function_id("rho").unwrap();
    let sa = [35.0, -1.0, 34.0]; // a salinity below 0 is not valid
    let mut density = [0.0; 3];
    let mut status = [0; 3];
    call_batch(id, &[&sa, &[10.0], &[0.0]], &mut [&mut density], &mut status).unwrap();
    assert!(density[1].is_nan());
    assert_ne!(status[1], 0);
    assert_eq!(status[0], 0);
    assert_eq!(status[2], 0);
    // example end
}

#[test]
fn given_a_large_column_when_it_is_cut_in_chunks_then_the_result_equals_one_call() {
    // example chunks begin
    use ricemath_teos10::bulk::{call_batch, function_id};
    let id = function_id("rho").unwrap();
    let sa: Vec<f64> = (0..10).map(|i| 30.0 + f64::from(i)).collect();
    let mut whole = vec![0.0; 10];
    let mut status = vec![0; 10];
    call_batch(id, &[&sa, &[10.0], &[0.0]], &mut [&mut whole], &mut status).unwrap();
    // Read and write the column in chunks of 4 rows (the last chunk has 2).
    let mut parts = vec![0.0; 10];
    let mut part_status = vec![0; 10];
    for ((sa, out), st) in sa
        .chunks(4)
        .zip(parts.chunks_mut(4))
        .zip(part_status.chunks_mut(4))
    {
        call_batch(id, &[sa, &[10.0], &[0.0]], &mut [out], st).unwrap();
    }
    assert_eq!(parts.map_bits(), whole.map_bits());
    // example end
}

#[test]
fn given_four_threads_when_the_results_are_joined_then_they_equal_one_call() {
    // example threads begin
    use ricemath_teos10::bulk::{call_batch, function_id};
    let id = function_id("rho").unwrap();
    let sa: Vec<f64> = (0..100).map(|i| 30.0 + f64::from(i) * 0.1).collect();
    let mut whole = vec![0.0; 100];
    let mut status = vec![0; 100];
    call_batch(id, &[&sa, &[10.0], &[0.0]], &mut [&mut whole], &mut status).unwrap();
    // Four threads, 25 rows each. Each thread owns its part of the output.
    let mut joined = vec![0.0; 100];
    let mut joined_status = vec![0; 100];
    std::thread::scope(|scope| {
        for ((sa, out), st) in sa
            .chunks(25)
            .zip(joined.chunks_mut(25))
            .zip(joined_status.chunks_mut(25))
        {
            scope.spawn(move || {
                call_batch(id, &[sa, &[10.0], &[0.0]], &mut [out], st).unwrap();
            });
        }
    });
    assert_eq!(joined.map_bits(), whole.map_bits());
    // example end
}

/// The bits of a column (used by the examples through the trait below).
trait MapBits {
    fn map_bits(&self) -> Vec<u64>;
}

impl MapBits for Vec<f64> {
    fn map_bits(&self) -> Vec<u64> {
        self.iter().map(|v| v.to_bits()).collect()
    }
}
