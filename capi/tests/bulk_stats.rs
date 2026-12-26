//! C bulk call with statistics: NULL, bad sizes, merge, chunks, failed rows, empty input
//! (Given / When / Then, in Rust).

use ricemath_teos10::bulk::{call_batch, function_id};
use ricemath_teos10_capi::bulk::{RM_TEOS10_BULK_STATS_SIZE, rm_teos10_bulk_call};
use ricemath_teos10_capi::bulk_stats::{
    RmTeos10BulkStats, RmTeos10Limit, RmTeos10Summary, rm_teos10_bulk_call_stats,
    rm_teos10_bulk_stats_merge, rm_teos10_bulk_stats_size,
};

type TestResult = Result<(), Box<dyn core::error::Error>>;

/// A column with good and bad rows (the function fails for a negative salinity).
fn column(rows: usize) -> Vec<f64> {
    (0..rows)
        .map(|i| {
            if i % 7 == 3 {
                -1.0
            } else {
                30.0 + (i % 11) as f64 * 0.5
            }
        })
        .collect()
}

fn blank() -> RmTeos10BulkStats {
    RmTeos10BulkStats {
        size: rm_teos10_bulk_stats_size(),
        first_row: 0,
        summary: RmTeos10Summary::default(),
        limits: core::ptr::null_mut(),
        n_limits: 0,
        hist_low: 0.0,
        hist_high: 0.0,
        hist_counts: core::ptr::null_mut(),
        hist_bins: 0,
        hist_below: 0,
        hist_above: 0,
        group_ids: core::ptr::null(),
        n_group_ids: 0,
        groups: core::ptr::null_mut(),
        n_groups: 0,
    }
}

fn call(id: u32, col: &[f64], out: bool, st: *mut RmTeos10BulkStats) -> (i32, Vec<f64>, Vec<i32>) {
    let mut o = vec![9.0; col.len()];
    let mut s = vec![-1; col.len()];
    let ins = [col.as_ptr()];
    let outs = [o.as_mut_ptr()];
    // SAFETY: the pointers are valid for `col.len()` values; `st` is null or a live structure.
    let code = unsafe {
        if out {
            rm_teos10_bulk_call_stats(
                id,
                col.len(),
                ins.as_ptr(),
                1,
                outs.as_ptr(),
                1,
                s.as_mut_ptr(),
                st,
            )
        } else {
            rm_teos10_bulk_call_stats(
                id,
                col.len(),
                ins.as_ptr(),
                1,
                core::ptr::null(),
                0,
                core::ptr::null_mut(),
                st,
            )
        }
    };
    (code, o, s)
}

fn id() -> Result<u32, &'static str> {
    function_id("sr_from_sp").ok_or("id")
}

/// Second pass over the stored results, the Rust way.
fn second_pass(col: &[f64]) -> Result<(Vec<f64>, Vec<i32>), Box<dyn core::error::Error>> {
    let mut o = vec![0.0; col.len()];
    let mut s = vec![0; col.len()];
    call_batch(id()?, &[col], &mut [&mut o], &mut s)?;
    Ok((o, s))
}

#[test]
fn null_stats_equals_plain_call() -> TestResult {
    let col = column(40);
    let (code, o, s) = call(id()?, &col, true, core::ptr::null_mut());
    let mut o2 = vec![9.0; col.len()];
    let mut s2 = vec![-1; col.len()];
    let ins = [col.as_ptr()];
    let outs = [o2.as_mut_ptr()];
    // SAFETY: the pointers are valid for 40 values.
    let c2 = unsafe {
        rm_teos10_bulk_call(
            id()?,
            40,
            ins.as_ptr(),
            1,
            outs.as_ptr(),
            1,
            s2.as_mut_ptr(),
        )
    };
    assert_eq!((code, &s), (c2, &s2));
    assert!(o.iter().zip(&o2).all(|(a, b)| a.to_bits() == b.to_bits()));
    Ok(())
}

#[test]
fn stats_equal_second_pass_and_count_failed_rows() -> TestResult {
    let col = column(600);
    let mut st = blank();
    let (code, o, s) = call(id()?, &col, true, &mut st);
    assert_eq!(code, 0);
    let (o2, s2) = second_pass(&col)?;
    assert_eq!(
        (&s, o.iter().map(|x| x.to_bits()).collect::<Vec<_>>()),
        (&s2, o2.iter().map(|x| x.to_bits()).collect::<Vec<_>>())
    );
    let good: Vec<(usize, f64)> = o2
        .iter()
        .copied()
        .enumerate()
        .filter(|(i, _)| s2[*i] == 0)
        .collect();
    assert_eq!(st.summary.count as usize, good.len());
    assert_eq!(st.summary.failed as usize, col.len() - good.len());
    let mean = good.iter().map(|g| g.1).sum::<f64>() / good.len() as f64;
    assert!((st.summary.mean - mean).abs() < 1e-12);
    let big = good
        .iter()
        .fold(good[0], |a, b| if b.1 > a.1 { *b } else { a });
    assert_eq!((st.summary.max_row as usize, st.summary.max_value), big);
    assert_eq!(st.first_row, 600);
    Ok(())
}

#[test]
fn no_column_gives_same_statistics() -> TestResult {
    let col = column(300);
    let (mut a, mut b) = (blank(), blank());
    assert_eq!(call(id()?, &col, true, &mut a).0, 0);
    assert_eq!(call(id()?, &col, false, &mut b).0, 0);
    assert_eq!(a.summary, b.summary);
    Ok(())
}

#[test]
fn small_or_unknown_size_is_an_error_and_records_nothing() -> TestResult {
    let col = column(10);
    for size in [
        0,
        8,
        rm_teos10_bulk_stats_size() - 1,
        rm_teos10_bulk_stats_size() + 8,
    ] {
        let mut st = blank();
        st.size = size;
        let (code, o, _) = call(id()?, &col, true, &mut st);
        assert_eq!(code, RM_TEOS10_BULK_STATS_SIZE);
        assert!(o.iter().all(|v| *v == 9.0));
        assert_eq!(st.summary, RmTeos10Summary::default());
        let good = blank();
        // SAFETY: both point to live structures.
        let m = unsafe { rm_teos10_bulk_stats_merge(&mut st, &good) };
        assert_eq!(m, RM_TEOS10_BULK_STATS_SIZE);
        let mut dst = blank();
        // SAFETY: both point to live structures.
        let m = unsafe { rm_teos10_bulk_stats_merge(&mut dst, &st) };
        assert_eq!(m, RM_TEOS10_BULK_STATS_SIZE);
    }
    Ok(())
}

#[test]
fn chunks_with_first_row_and_merge_equal_one_call() -> TestResult {
    let col = column(500);
    let limits_init = [RmTeos10Limit {
        limit: 31.0,
        ..Default::default()
    }];
    let (mut whole_l, mut part_l) = (limits_init, limits_init);
    let mut whole_h = [0_u64; 4];
    let mut part_h = [0_u64; 4];
    let mut whole = blank();
    whole.limits = whole_l.as_mut_ptr();
    whole.n_limits = 1;
    (
        whole.hist_low,
        whole.hist_high,
        whole.hist_counts,
        whole.hist_bins,
    ) = (30.0, 35.0, whole_h.as_mut_ptr(), 4);
    assert_eq!(call(id()?, &col, false, &mut whole).0, 0);

    // The same rows in two chunks on one structure: the row numbers are those of the file.
    let mut chunked = blank();
    chunked.limits = part_l.as_mut_ptr();
    chunked.n_limits = 1;
    (
        chunked.hist_low,
        chunked.hist_high,
        chunked.hist_counts,
        chunked.hist_bins,
    ) = (30.0, 35.0, part_h.as_mut_ptr(), 4);
    assert_eq!(
        call(id()?, col.get(..123).ok_or("a")?, false, &mut chunked).0,
        0
    );
    assert_eq!(chunked.first_row, 123);
    assert_eq!(
        call(id()?, col.get(123..).ok_or("b")?, false, &mut chunked).0,
        0
    );
    assert_eq!(chunked.summary, whole.summary);
    assert_eq!(part_h, whole_h);
    assert_eq!(part_l[0], whole_l[0]);

    // Two structures filled apart, then merged.
    let mut l1 = limits_init;
    let mut l2 = limits_init;
    let (mut h1, mut h2) = ([0_u64; 4], [0_u64; 4]);
    let (mut a, mut b) = (blank(), blank());
    for (s, l, h) in [(&mut a, &mut l1, &mut h1), (&mut b, &mut l2, &mut h2)] {
        s.limits = l.as_mut_ptr();
        s.n_limits = 1;
        (s.hist_low, s.hist_high, s.hist_counts, s.hist_bins) = (30.0, 35.0, h.as_mut_ptr(), 4);
    }
    b.first_row = 200;
    assert_eq!(call(id()?, col.get(..200).ok_or("c")?, false, &mut a).0, 0);
    assert_eq!(call(id()?, col.get(200..).ok_or("d")?, false, &mut b).0, 0);
    // SAFETY: both point to live structures with valid arrays.
    assert_eq!(unsafe { rm_teos10_bulk_stats_merge(&mut a, &b) }, 0);
    assert_eq!(
        (a.summary.count, a.summary.failed),
        (whole.summary.count, whole.summary.failed)
    );
    assert_eq!(
        (a.summary.min_row, a.summary.min_value.to_bits()),
        (whole.summary.min_row, whole.summary.min_value.to_bits())
    );
    assert_eq!(
        (a.summary.max_row, a.summary.max_value.to_bits()),
        (whole.summary.max_row, whole.summary.max_value.to_bits())
    );
    assert!((a.summary.mean - whole.summary.mean).abs() < 1e-12);
    assert!((a.summary.m2 - whole.summary.m2).abs() < 1e-9);
    assert_eq!(h1, whole_h);
    assert_eq!(l1[0], whole_l[0]);
    // A merge with another limit does not match and changes nothing.
    let mut l3 = [RmTeos10Limit {
        limit: 32.0,
        ..Default::default()
    }];
    let mut c = blank();
    c.limits = l3.as_mut_ptr();
    c.n_limits = 1;
    // SAFETY: both point to live structures.
    assert_eq!(unsafe { rm_teos10_bulk_stats_merge(&mut a, &c) }, 11);
    Ok(())
}

#[test]
fn groups_and_bad_group_numbers() -> TestResult {
    let col = column(50);
    let ids: Vec<u32> = (0..50).map(|i| i % 3).collect();
    let mut groups = [RmTeos10Summary::default(); 3];
    let mut st = blank();
    st.group_ids = ids.as_ptr();
    st.n_group_ids = ids.len();
    st.groups = groups.as_mut_ptr();
    st.n_groups = 3;
    assert_eq!(call(id()?, &col, false, &mut st).0, 0);
    assert_eq!(groups.iter().map(|g| g.count + g.failed).sum::<u64>(), 50);
    assert_eq!(
        groups.iter().map(|g| g.failed).sum::<u64>(),
        st.summary.failed
    );
    let mut small = [RmTeos10Summary::default(); 2];
    let mut bad = blank();
    bad.group_ids = ids.as_ptr();
    bad.n_group_ids = ids.len();
    bad.groups = small.as_mut_ptr();
    bad.n_groups = 2;
    assert_eq!(call(id()?, &col, false, &mut bad).0, 12);
    assert_eq!(small[0], RmTeos10Summary::default());
    Ok(())
}

#[test]
fn all_rows_failed_and_zero_rows_invent_no_value() -> TestResult {
    let col = vec![-1.0; 20];
    let mut st = blank();
    assert_eq!(call(id()?, &col, false, &mut st).0, 0);
    assert_eq!((st.summary.count, st.summary.failed), (0, 20));
    assert_eq!(
        (
            st.summary.mean,
            st.summary.m2,
            st.summary.min_value,
            st.summary.max_value
        ),
        (0.0, 0.0, 0.0, 0.0)
    );
    let mut z = blank();
    assert_eq!(call(id()?, &[], false, &mut z).0, 0);
    assert_eq!(z.summary, RmTeos10Summary::default());
    Ok(())
}
