//! Tests of `call_batch_stats` (Given / When / Then, in Rust): the statistics of a bulk call.
//!
//! The expected values come from a second pass over the stored results of `call_batch`.

use ricemath_teos10::bulk::{
    BulkError, BulkStatistics, Groups, Histogram, LimitCount, RunningSummary, call_batch,
    call_batch_stats, function_id,
};

const ROWS: usize = 1000;

/// Inputs of `rho`: every 97th row has a NaN salinity, so that it fails.
fn columns() -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let sa: Vec<f64> = (0..1000_u32)
        .map(|i| {
            if i % 97 == 5 {
                f64::NAN
            } else {
                30.0 + f64::from(i % 11) * 0.7
            }
        })
        .collect();
    let ct: Vec<f64> = (0..1000_u32).map(|i| -1.0 + f64::from(i % 29)).collect();
    let p: Vec<f64> = (0..1000_u32).map(|i| f64::from(i % 50) * 20.0).collect();
    (sa, ct, p)
}

fn stored(id: u32, c: &(Vec<f64>, Vec<f64>, Vec<f64>)) -> (Vec<f64>, Vec<i32>) {
    let mut out = vec![0.0; ROWS];
    let mut st = vec![0; ROWS];
    call_batch(id, &[&c.0, &c.1, &c.2], &mut [&mut out], &mut st).unwrap();
    (out, st)
}

/// The second pass: a summary built from the stored results.
fn second_pass(out: &[f64], st: &[i32], first: u64) -> RunningSummary {
    let mut s = RunningSummary::new();
    for (k, (v, c)) in out.iter().zip(st).enumerate() {
        if *c == 0 {
            s.push(first + k as u64, *v);
        } else {
            s.push_failed();
        }
    }
    s
}

fn slice3(c: &(Vec<f64>, Vec<f64>, Vec<f64>), a: usize, b: usize) -> [&[f64]; 3] {
    [&c.0[a..b], &c.1[a..b], &c.2[a..b]]
}

#[test]
fn given_failed_rows_when_summary_asked_then_equals_second_pass_and_counts_failed() {
    let id = function_id("rho").unwrap();
    let c = columns();
    let (out, st) = stored(id, &c);
    let expected = second_pass(&out, &st, 0);
    assert!(expected.failed() > 0);
    let mut s = RunningSummary::new();
    let mut stats = BulkStatistics {
        summary: Some(&mut s),
        ..Default::default()
    };
    call_batch_stats(id, &[&c.0, &c.1, &c.2], ROWS, None, None, 0, &mut stats).unwrap();
    assert_eq!(s, expected);
    assert_eq!(s.count() + s.failed(), ROWS as u64);
}

#[test]
fn given_stored_column_when_stats_asked_then_results_and_statuses_are_those_of_call_batch() {
    let id = function_id("rho").unwrap();
    let c = columns();
    let (out, st) = stored(id, &c);
    let mut out2 = vec![1.0; ROWS];
    let mut st2 = vec![9; ROWS];
    let mut s = RunningSummary::new();
    let mut stats = BulkStatistics {
        summary: Some(&mut s),
        ..Default::default()
    };
    call_batch_stats(
        id,
        &[&c.0, &c.1, &c.2],
        ROWS,
        Some(&mut out2),
        Some(&mut st2),
        0,
        &mut stats,
    )
    .unwrap();
    assert_eq!(st, st2);
    for (a, b) in out.iter().zip(&out2) {
        assert_eq!(a.to_bits(), b.to_bits());
    }
    assert_eq!(s, second_pass(&out, &st, 0));
}

#[test]
fn given_groups_when_call_runs_then_each_group_has_the_summary_of_its_rows() {
    let id = function_id("rho").unwrap();
    let c = columns();
    let (out, st) = stored(id, &c);
    let ids: Vec<u32> = (0..1000_u32).map(|i| i % 3).collect();
    let mut sums = [RunningSummary::new(); 3];
    let mut stats = BulkStatistics {
        groups: Some(Groups {
            ids: &ids,
            summaries: &mut sums,
        }),
        ..Default::default()
    };
    call_batch_stats(id, &[&c.0, &c.1, &c.2], ROWS, None, None, 0, &mut stats).unwrap();
    for (g, got) in sums.iter().enumerate() {
        let mut e = RunningSummary::new();
        for i in (0..ROWS).filter(|i| i % 3 == g) {
            if st[i] == 0 {
                e.push(i as u64, out[i]);
            } else {
                e.push_failed();
            }
        }
        assert_eq!(*got, e);
    }
}

#[test]
fn given_chunks_with_first_row_when_stats_continue_then_equal_one_call() {
    let id = function_id("rho").unwrap();
    let c = columns();
    let mut whole = RunningSummary::new();
    let mut stats = BulkStatistics {
        summary: Some(&mut whole),
        ..Default::default()
    };
    call_batch_stats(id, &[&c.0, &c.1, &c.2], ROWS, None, None, 0, &mut stats).unwrap();

    let mut chunked = RunningSummary::new();
    let mut lo = [LimitCount::new(1027.0)];
    let mut start = 0;
    for len in [1, 255, 256, 300, 188] {
        let cols = slice3(&c, start, start + len);
        let mut stats = BulkStatistics {
            summary: Some(&mut chunked),
            limits: &mut lo,
            ..Default::default()
        };
        call_batch_stats(id, &cols, len, None, None, start as u64, &mut stats).unwrap();
        start += len;
    }
    assert_eq!(start, ROWS);
    assert_eq!(chunked, whole);
    let (row, _) = chunked.max().unwrap();
    let (out, st) = stored(id, &c);
    let e = second_pass(&out, &st, 0);
    assert_eq!(chunked.max(), e.max());
    assert!(row < ROWS as u64);
}

#[test]
fn given_a_later_chunk_when_first_row_is_given_then_rows_are_rows_of_the_file() {
    let id = function_id("rho").unwrap();
    let c = columns();
    let mut s = RunningSummary::new();
    let mut stats = BulkStatistics {
        summary: Some(&mut s),
        ..Default::default()
    };
    call_batch_stats(id, &slice3(&c, 500, 1000), 500, None, None, 500, &mut stats).unwrap();
    let (r1, _) = s.max().unwrap();
    let (r2, _) = s.min().unwrap();
    assert!((500..1000).contains(&r1) && (500..1000).contains(&r2));
}

#[test]
fn given_four_threads_when_merged_then_equal_one_call() {
    let id = function_id("rho").unwrap();
    let c = columns();
    let (out, st) = stored(id, &c);
    let expected = second_pass(&out, &st, 0);
    let parts: Vec<RunningSummary> = std::thread::scope(|sc| {
        let hs: Vec<_> = (0..4)
            .map(|t| {
                let c = &c;
                sc.spawn(move || {
                    let (a, b) = (t * 250, t * 250 + 250);
                    let mut s = RunningSummary::new();
                    let mut stats = BulkStatistics {
                        summary: Some(&mut s),
                        ..Default::default()
                    };
                    call_batch_stats(id, &slice3(c, a, b), 250, None, None, a as u64, &mut stats)
                        .unwrap();
                    s
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut m = RunningSummary::new();
    for p in &parts {
        m.merge(p);
    }
    assert_eq!(m.count(), expected.count());
    assert_eq!(m.failed(), expected.failed());
    assert_eq!(m.min(), expected.min());
    assert_eq!(m.max(), expected.max());
    let (a, b) = (m.mean().unwrap(), expected.mean().unwrap());
    assert!((a - b).abs() <= 1e-12 * b.abs());
    let (a, b) = (m.std_dev().unwrap(), expected.std_dev().unwrap());
    assert!((a - b).abs() <= 1e-9 * b.abs());
}

#[test]
fn given_limits_and_histogram_when_call_runs_then_counts_equal_second_pass() {
    let id = function_id("rho").unwrap();
    let c = columns();
    let (out, st) = stored(id, &c);
    let ok: Vec<f64> = out
        .iter()
        .zip(&st)
        .filter(|(_, s)| **s == 0)
        .map(|(v, _)| *v)
        .collect();
    let mut bins = [0_u64; 8];
    let mut h = Histogram::new(1020.0, 1040.0, &mut bins).unwrap();
    let mut limits = [LimitCount::new(1025.0)];
    let mut stats = BulkStatistics {
        limits: &mut limits,
        histogram: Some(&mut h),
        ..Default::default()
    };
    call_batch_stats(id, &[&c.0, &c.1, &c.2], ROWS, None, None, 0, &mut stats).unwrap();
    let total: u64 = h.counts().iter().sum::<u64>() + h.below() + h.above();
    assert_eq!(total, ok.len() as u64);
    assert_eq!(h.below(), ok.iter().filter(|v| **v < 1020.0).count() as u64);
    assert_eq!(
        h.above(),
        ok.iter().filter(|v| **v >= 1040.0).count() as u64
    );
}

#[test]
fn given_all_rows_failed_or_zero_rows_when_call_runs_then_counts_right_and_no_value_invented() {
    let id = function_id("rho").unwrap();
    let bad = [f64::NAN; 5];
    let mut s = RunningSummary::new();
    let mut stats = BulkStatistics {
        summary: Some(&mut s),
        ..Default::default()
    };
    call_batch_stats(id, &[&bad, &[10.0], &[0.0]], 5, None, None, 0, &mut stats).unwrap();
    assert_eq!((s.count(), s.failed()), (0, 5));
    assert!(s.mean().is_none() && s.std_dev().is_none() && s.min().is_none() && s.max().is_none());

    let mut z = RunningSummary::new();
    let mut stats = BulkStatistics {
        summary: Some(&mut z),
        ..Default::default()
    };
    call_batch_stats(id, &[&[], &[], &[]], 0, None, None, 0, &mut stats).unwrap();
    assert_eq!((z.count(), z.failed()), (0, 0));
    assert!(z.mean().is_none() && z.max().is_none());
}

#[test]
fn given_a_bad_call_when_it_runs_then_error_and_nothing_recorded() {
    let id = function_id("rho").unwrap();
    let c = columns();
    let mut s = RunningSummary::new();
    let ids = [0_u32, 5];
    let mut sums = [RunningSummary::new(); 2];
    let mut stats = BulkStatistics {
        summary: Some(&mut s),
        groups: Some(Groups {
            ids: &ids,
            summaries: &mut sums,
        }),
        ..Default::default()
    };
    let r = call_batch_stats(id, &[&c.0, &c.1, &c.2], ROWS, None, None, 0, &mut stats);
    assert!(matches!(r, Err(BulkError::Statistics(_))));
    let mut stats = BulkStatistics {
        summary: Some(&mut s),
        ..Default::default()
    };
    let r = call_batch_stats(id, &[&c.0, &c.1], ROWS, None, None, 0, &mut stats);
    assert!(matches!(r, Err(BulkError::InputCount { .. })));
    assert_eq!(s.count() + s.failed(), 0);
}
