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
                30.0 + f64::from(u8::try_from(i % 11).unwrap_or(0)) * 0.5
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

fn call(
    id: u32,
    col: &[f64],
    out: bool,
    st: Option<&mut RmTeos10BulkStats>,
) -> (i32, Vec<f64>, Vec<i32>) {
    let mut o = vec![9.0; col.len()];
    let mut s = vec![-1; col.len()];
    let ins = [col.as_ptr()];
    let outs = [o.as_mut_ptr()];
    let st = st.map_or(core::ptr::null_mut(), core::ptr::from_mut);
    let code = if out {
        // SAFETY: the pointers are valid for `col.len()` values; `st` is null or a live structure.
        unsafe {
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
        }
    } else {
        // SAFETY: as above; no result column is stored.
        unsafe {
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

fn merge(a: &mut RmTeos10BulkStats, b: &RmTeos10BulkStats) -> i32 {
    // SAFETY: both point to live structures with valid arrays and do not overlap.
    unsafe { rm_teos10_bulk_stats_merge(core::ptr::from_mut(a), core::ptr::from_ref(b)) }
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
    let (code, o, s) = call(id()?, &col, true, None);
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
    let (code, o, s) = call(id()?, &col, true, Some(&mut st));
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
    assert_eq!(usize::try_from(st.summary.count)?, good.len());
    assert_eq!(usize::try_from(st.summary.failed)?, col.len() - good.len());
    let mean = good.iter().map(|g| g.1).sum::<f64>() / f64::from(u32::try_from(good.len())?);
    assert!((st.summary.mean - mean).abs() < 1e-12);
    let big = good
        .iter()
        .fold(good[0], |a, b| if b.1 > a.1 { *b } else { a });
    assert_eq!(
        (usize::try_from(st.summary.max_row)?, st.summary.max_value),
        big
    );
    assert_eq!(st.first_row, 600);
    Ok(())
}

#[test]
fn no_column_gives_same_statistics() -> TestResult {
    let col = column(300);
    let (mut a, mut b) = (blank(), blank());
    assert_eq!(call(id()?, &col, true, Some(&mut a)).0, 0);
    assert_eq!(call(id()?, &col, false, Some(&mut b)).0, 0);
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
        let (code, o, _) = call(id()?, &col, true, Some(&mut st));
        assert_eq!(code, RM_TEOS10_BULK_STATS_SIZE);
        assert!(o.iter().all(|v| v.to_bits() == 9.0_f64.to_bits()));
        assert_eq!(st.summary, RmTeos10Summary::default());
        let good = blank();
        // SAFETY: both point to live structures.
        let m = merge(&mut st, &good);
        assert_eq!(m, RM_TEOS10_BULK_STATS_SIZE);
        let mut dst = blank();
        // SAFETY: both point to live structures.
        let m = merge(&mut dst, &st);
        assert_eq!(m, RM_TEOS10_BULK_STATS_SIZE);
    }
    Ok(())
}

/// Points `s` at one limit and a histogram of four bins.
fn setup(s: &mut RmTeos10BulkStats, l: &mut [RmTeos10Limit; 1], h: &mut [u64; 4]) {
    l[0] = RmTeos10Limit {
        limit: 31.0,
        ..Default::default()
    };
    s.limits = l.as_mut_ptr();
    s.n_limits = 1;
    (s.hist_low, s.hist_high, s.hist_counts, s.hist_bins) = (30.0, 35.0, h.as_mut_ptr(), 4);
}

#[test]
fn chunks_with_first_row_equal_one_call() -> TestResult {
    let col = column(500);
    let (mut wl, mut wh) = ([RmTeos10Limit::default()], [0_u64; 4]);
    let (mut cl, mut ch) = ([RmTeos10Limit::default()], [0_u64; 4]);
    let (mut whole, mut chunked) = (blank(), blank());
    setup(&mut whole, &mut wl, &mut wh);
    setup(&mut chunked, &mut cl, &mut ch);
    assert_eq!(call(id()?, &col, false, Some(&mut whole)).0, 0);
    let first = call(id()?, col.get(..123).ok_or("a")?, false, Some(&mut chunked));
    assert_eq!((first.0, chunked.first_row), (0, 123));
    let rest = call(id()?, col.get(123..).ok_or("b")?, false, Some(&mut chunked));
    assert_eq!(rest.0, 0);
    assert_eq!(chunked.summary, whole.summary);
    assert_eq!((ch, cl), (wh, wl));
    Ok(())
}

#[test]
fn merge_of_two_structures_equals_one_call() -> TestResult {
    let col = column(500);
    let (mut wl, mut wh) = ([RmTeos10Limit::default()], [0_u64; 4]);
    let (mut l1, mut h1) = ([RmTeos10Limit::default()], [0_u64; 4]);
    let (mut l2, mut h2) = ([RmTeos10Limit::default()], [0_u64; 4]);
    let (mut whole, mut a, mut b) = (blank(), blank(), blank());
    setup(&mut whole, &mut wl, &mut wh);
    setup(&mut a, &mut l1, &mut h1);
    setup(&mut b, &mut l2, &mut h2);
    b.first_row = 200;
    assert_eq!(call(id()?, &col, false, Some(&mut whole)).0, 0);
    assert_eq!(
        call(id()?, col.get(..200).ok_or("c")?, false, Some(&mut a)).0,
        0
    );
    assert_eq!(
        call(id()?, col.get(200..).ok_or("d")?, false, Some(&mut b)).0,
        0
    );
    assert_eq!(merge(&mut a, &b), 0);
    let (x, y) = (a.summary, whole.summary);
    assert_eq!((x.count, x.failed), (y.count, y.failed));
    assert_eq!(
        (x.min_row, x.min_value.to_bits()),
        (y.min_row, y.min_value.to_bits())
    );
    assert_eq!(
        (x.max_row, x.max_value.to_bits()),
        (y.max_row, y.max_value.to_bits())
    );
    assert!((x.mean - y.mean).abs() < 1e-12);
    assert!((x.m2 - y.m2).abs() < 1e-9);
    assert_eq!((h1, l1), (wh, wl));
    // Another limit does not match: code 11 and nothing changes.
    let mut l3 = [RmTeos10Limit {
        limit: 32.0,
        ..Default::default()
    }];
    let mut c = blank();
    c.limits = l3.as_mut_ptr();
    c.n_limits = 1;
    let before = a.summary;
    assert_eq!(merge(&mut a, &c), 11);
    assert_eq!(a.summary, before);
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
    assert_eq!(call(id()?, &col, false, Some(&mut st)).0, 0);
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
    assert_eq!(call(id()?, &col, false, Some(&mut bad)).0, 12);
    assert_eq!(small[0], RmTeos10Summary::default());
    Ok(())
}

#[test]
fn all_rows_failed_and_zero_rows_invent_no_value() -> TestResult {
    let col = vec![-1.0; 20];
    let mut st = blank();
    assert_eq!(call(id()?, &col, false, Some(&mut st)).0, 0);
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
    assert_eq!(call(id()?, &[], false, Some(&mut z)).0, 0);
    assert_eq!(z.summary, RmTeos10Summary::default());
    Ok(())
}
