//! Statistics of the bulk call in the module: the Rust core calculates them, the JavaScript
//! wrapper only copies the words. Each statistics result is a list of 64-bit words: a count is a
//! whole word, a real number is its bit pattern.
//!
//! Layout: the summary (8 words), then three words for each limit, then (with a histogram) low,
//! high, below, above and the bin counts, then eight words for each group. A summary is
//! `count, failed, mean, m2, min_row, min_value, max_row, max_value`.
use super::{BULK, Bulk, RM_TEOS10_WASM_BAD_CALL, bulk_entry, split_columns};
use core::cell::RefCell;
use ricemath_teos10::bulk::{
    self, BulkError, BulkStatistics, Groups, Histogram, LimitCount, RunningSummary,
};
use ricemath_teos10_capi::bulk_stats::RmTeos10Summary;

/// The code for a bad histogram or group list; the same number as the C library.
const STATS_BAD: i32 = 12;
/// The code for two results that do not have the same limits, edges or groups.
const STATS_MISMATCH: i32 = 11;
/// The words of one summary.
const SUMMARY: usize = 8;
/// The words before the limits in the argument list: first row, histogram low, histogram high.
const HEADER: usize = 3;

/// The argument words, the result words and the merge words of the last statistics call.
#[derive(Default)]
pub(super) struct Stats {
    args: Vec<u64>,
    out: Vec<u64>,
    merge: Vec<u64>,
}
std::thread_local! {
    pub(super) static STATS: RefCell<Stats> = RefCell::new(Stats::default());
}

/// Resizes the argument words (zeroed) and returns their address.
pub(super) fn args_ptr(count: u32) -> *mut u64 {
    STATS.with(|s| {
        let mut s = s.borrow_mut();
        s.args.clear();
        s.args.resize(count as usize, 0);
        s.args.as_mut_ptr()
    })
}
/// Resizes the merge words (zeroed) and returns their address.
pub(super) fn merge_ptr(count: u32) -> *mut u64 {
    STATS.with(|s| {
        let mut s = s.borrow_mut();
        s.merge.clear();
        s.merge.resize(count as usize, 0);
        s.merge.as_mut_ptr()
    })
}
/// The address of the result words.
pub(super) fn out_ptr() -> *const u64 {
    STATS.with(|s| s.borrow().out.as_ptr())
}
/// The number of result words.
pub(super) fn out_len() -> u32 {
    STATS.with(|s| u32::try_from(s.borrow().out.len()).unwrap_or(0))
}

/// The shape of a statistics result: limits, histogram bins and groups.
#[derive(Clone, Copy)]
struct Shape {
    limits: usize,
    bins: usize,
    groups: usize,
}
impl Shape {
    /// The number of words of a result.
    fn words(self) -> usize {
        let hist = if self.bins > 0 { 4 + self.bins } else { 0 };
        SUMMARY + 3 * self.limits + hist + SUMMARY * self.groups
    }
}

fn push_summary(out: &mut Vec<u64>, s: &RunningSummary) {
    let n = s.count();
    let m2 = s
        .variance()
        .map_or(0.0, |v| v * as_f64(n.saturating_sub(1)));
    let (min_row, min_value) = s.min().unwrap_or((0, 0.0));
    let (max_row, max_value) = s.max().unwrap_or((0, 0.0));
    out.extend([
        n,
        s.failed(),
        s.mean().unwrap_or(0.0).to_bits(),
        m2.to_bits(),
        min_row,
        min_value.to_bits(),
        max_row,
        max_value.to_bits(),
    ]);
}

/// A count as `f64`, in two exact halves.
fn as_f64(n: u64) -> f64 {
    let high = u32::try_from(n >> 32).unwrap_or(u32::MAX);
    let low = u32::try_from(n & 0xFFFF_FFFF).unwrap_or(0);
    f64::from(high) * 4_294_967_296.0 + f64::from(low)
}

fn decode(w: &[u64]) -> Option<RmTeos10Summary> {
    let &[
        count,
        failed,
        mean,
        m2,
        min_row,
        min_value,
        max_row,
        max_value,
    ] = w
    else {
        return None;
    };
    Some(RmTeos10Summary {
        count,
        failed,
        mean: f64::from_bits(mean),
        m2: f64::from_bits(m2),
        min_row,
        min_value: f64::from_bits(min_value),
        max_row,
        max_value: f64::from_bits(max_value),
    })
}
fn encode(s: &RmTeos10Summary, w: &mut [u64]) {
    let words = [
        s.count,
        s.failed,
        s.mean.to_bits(),
        s.m2.to_bits(),
        s.min_row,
        s.min_value.to_bits(),
        s.max_row,
        s.max_value.to_bits(),
    ];
    for (d, v) in w.iter_mut().zip(words) {
        *d = v;
    }
}
fn merge_summary(a: &mut [u64], b: &[u64]) {
    if let (Some(mut x), Some(y)) = (decode(a), decode(b)) {
        x.merge(&y);
        encode(&x, a);
    }
}

/// The request of one call: the numbers of the call and the shape of the statistics.
struct Request {
    id: u32,
    inputs: usize,
    rows: usize,
    constants: u32,
    store: bool,
    shape: Shape,
}

fn code_of(e: &BulkError) -> i32 {
    match e {
        BulkError::UnknownFunction => 7,
        BulkError::InputCount { .. } => 8,
        BulkError::OutputCount { .. } => 9,
        BulkError::Statistics(_) => STATS_BAD,
        _ => RM_TEOS10_WASM_BAD_CALL,
    }
}

/// Runs the bulk call with statistics. The argument words hold the first row, the histogram
/// edges (bit patterns), the limits and then the group number of each row.
pub(super) fn call(function: u32, rows: u32, constants: u32, store: u32, shape: [u32; 3]) -> i32 {
    let Some((id, inputs)) = bulk_entry(function) else {
        return 7;
    };
    let [limits, bins, groups] = shape.map(|n| n as usize);
    let request = Request {
        id,
        inputs,
        rows: rows as usize,
        constants,
        store: store == 1,
        shape: Shape {
            limits,
            bins,
            groups,
        },
    };
    BULK.with(|b| STATS.with(|s| run(&mut b.borrow_mut(), &mut s.borrow_mut(), &request)))
}

fn run(b: &mut Bulk, s: &mut Stats, r: &Request) -> i32 {
    let Shape {
        limits,
        bins,
        groups,
    } = r.shape;
    let Some(rest) = s.args.get(HEADER..) else {
        return RM_TEOS10_WASM_BAD_CALL;
    };
    if rest.len() < limits || (groups == 0 && rest.len() != limits) {
        return RM_TEOS10_WASM_BAD_CALL;
    }
    let (limit_words, id_words) = rest.split_at(limits);
    let first_row = s.args.first().copied().unwrap_or(0);
    let (low, high) = match s.args.get(1..3) {
        Some(&[l, h]) => (f64::from_bits(l), f64::from_bits(h)),
        _ => return RM_TEOS10_WASM_BAD_CALL,
    };
    let Some(columns) = split_columns(&b.input, r.inputs, r.rows, r.constants) else {
        return RM_TEOS10_WASM_BAD_CALL;
    };
    let mut limit_counts: Vec<LimitCount> = limit_words
        .iter()
        .map(|w| LimitCount::new(f64::from_bits(*w)))
        .collect();
    let ids: Vec<u32> = id_words
        .iter()
        .map(|w| u32::try_from(*w).unwrap_or(u32::MAX))
        .collect();
    let mut bin_counts = vec![0_u64; bins];
    let mut histogram = if bins > 0 {
        match Histogram::new(low, high, &mut bin_counts) {
            Ok(h) => Some(h),
            Err(_) => return STATS_BAD,
        }
    } else {
        None
    };
    let mut summary = RunningSummary::new();
    let mut sums = vec![RunningSummary::new(); groups];
    let mut stats = BulkStatistics {
        summary: Some(&mut summary),
        limits: &mut limit_counts,
        histogram: histogram.as_mut(),
        groups: (groups > 0).then_some(Groups {
            ids: &ids,
            summaries: &mut sums,
        }),
    };
    let stored = if r.store {
        b.out.clear();
        b.out.resize(r.rows, f64::NAN);
        b.status.clear();
        b.status.resize(r.rows, 0);
        Some((b.out.as_mut_slice(), b.status.as_mut_slice()))
    } else {
        None
    };
    let (column, codes) = stored.unzip();
    if let Err(e) =
        bulk::call_batch_stats(r.id, &columns, r.rows, column, codes, first_row, &mut stats)
    {
        return code_of(&e);
    }
    s.out.clear();
    push_summary(&mut s.out, &summary);
    for l in &limit_counts {
        s.out.extend([l.limit.to_bits(), l.below, l.at_or_above]);
    }
    if let Some(h) = &histogram {
        s.out
            .extend([low.to_bits(), high.to_bits(), h.below(), h.above()]);
        s.out.extend_from_slice(h.counts());
    }
    for g in &sums {
        push_summary(&mut s.out, g);
    }
    0
}

/// Adds the merge words `[b]` (the second half) to `[a]` (the first half) and puts the sum in the
/// result words. Returns 0, 11 when the limits, edges or groups differ, or 100.
pub(super) fn merge(shape: [u32; 3]) -> i32 {
    let [limits, bins, groups] = shape.map(|n| n as usize);
    let shape = Shape {
        limits,
        bins,
        groups,
    };
    STATS.with(|s| {
        let mut s = s.borrow_mut();
        let n = shape.words();
        if s.merge.len() != 2 * n {
            return RM_TEOS10_WASM_BAD_CALL;
        }
        let (a, b) = s.merge.split_at(n);
        let (mut sum, other) = (a.to_vec(), b.to_vec());
        let code = merge_words(&mut sum, &other, shape);
        if code == 0 {
            s.out = sum;
        }
        code
    })
}

fn merge_words(a: &mut [u64], b: &[u64], shape: Shape) -> i32 {
    let Shape {
        limits,
        bins,
        groups,
    } = shape;
    let (sa, ra) = a.split_at_mut(SUMMARY);
    let (sb, rb) = b.split_at(SUMMARY);
    let (la, ra) = ra.split_at_mut(3 * limits);
    let (lb, rb) = rb.split_at(3 * limits);
    let hist = if bins > 0 { 4 + bins } else { 0 };
    let (ha, ga) = ra.split_at_mut(hist);
    let (hb, gb) = rb.split_at(hist);
    let same_limits = la
        .chunks_exact(3)
        .zip(lb.chunks_exact(3))
        .all(|(x, y)| x.first() == y.first());
    let same_edges = ha.get(..2) == hb.get(..2);
    if !same_limits || !same_edges || ga.len() != gb.len() || groups * SUMMARY != ga.len() {
        return STATS_MISMATCH;
    }
    merge_summary(sa, sb);
    for (x, y) in la.chunks_exact_mut(3).zip(lb.chunks_exact(3)) {
        add_counts(x.get_mut(1..), y.get(1..));
    }
    add_counts(ha.get_mut(2..), hb.get(2..));
    for (x, y) in ga.chunks_exact_mut(SUMMARY).zip(gb.chunks_exact(SUMMARY)) {
        merge_summary(x, y);
    }
    0
}

fn add_counts(a: Option<&mut [u64]>, b: Option<&[u64]>) {
    for (x, y) in a.unwrap_or_default().iter_mut().zip(b.unwrap_or_default()) {
        *x = x.saturating_add(*y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Puts the input columns of `rr_from_sp`-like one-input function `sr_from_sp` in place.
    fn stage(values: &[f64]) -> u32 {
        BULK.with(|b| {
            let mut b = b.borrow_mut();
            b.input = values.to_vec();
        });
        u32::try_from(bulk_entry_id("sr_from_sp")).unwrap_or(u32::MAX)
    }
    fn bulk_entry_id(name: &str) -> usize {
        super::super::FUNCTION_NAMES
            .iter()
            .position(|n| n.to_str() == Ok(name))
            .unwrap_or(usize::MAX)
    }
    fn args(first_row: u64, low: f64, high: f64, limits: &[f64], ids: &[u64]) {
        let n = u32::try_from(3 + limits.len() + ids.len()).unwrap_or(0);
        let p = args_ptr(n);
        let mut words = vec![first_row, low.to_bits(), high.to_bits()];
        words.extend(limits.iter().map(|l| l.to_bits()));
        words.extend_from_slice(ids);
        STATS.with(|s| s.borrow_mut().args.copy_from_slice(&words));
        assert!(!p.is_null());
    }
    fn result() -> Vec<u64> {
        STATS.with(|s| s.borrow().out.clone())
    }

    // Given rows with one bad row, when the call asks for statistics, then the words equal the core result.
    #[test]
    fn words_equal_the_core_result() {
        let values = [35.0, 36.0, -1.0, 34.0, 35.5];
        let f = stage(&values);
        args(0, 34.0, 36.0, &[35.0], &[0, 1, 0, 1, 0]);
        assert_eq!(call(f, 5, 0, 0, [1, 4, 2]), 0);
        let got = result();
        let id = bulk::function_id("sr_from_sp").unwrap_or(0);
        let mut sum = RunningSummary::new();
        let mut lim = [LimitCount::new(35.0)];
        let mut counts = [0_u64; 4];
        let mut hist = Histogram::new(34.0, 36.0, &mut counts).unwrap();
        let mut sums = [RunningSummary::new(); 2];
        let mut stats = BulkStatistics {
            summary: Some(&mut sum),
            limits: &mut lim,
            histogram: Some(&mut hist),
            groups: Some(Groups {
                ids: &[0, 1, 0, 1, 0],
                summaries: &mut sums,
            }),
        };
        bulk::call_batch_stats(id, &[&values], 5, None, None, 0, &mut stats).unwrap();
        assert_eq!(got.first(), Some(&sum.count()));
        assert_eq!(got.get(1), Some(&1));
        assert_eq!(got.get(2), Some(&sum.mean().unwrap().to_bits()));
        assert_eq!(got.get(4).copied(), Some(sum.min().unwrap().0));
        assert_eq!(got.get(8), Some(&35.0_f64.to_bits()));
        assert_eq!(got.get(9), Some(&lim[0].below));
        assert_eq!(
            got.len(),
            Shape {
                limits: 1,
                bins: 4,
                groups: 2
            }
            .words()
        );
    }

    // Given two parts of a run, when the merge joins them, then the result equals the whole run.
    #[test]
    fn merge_equals_the_joined_run() {
        let values = [35.0, 36.0, -1.0, 34.0, 35.5, 33.0];
        let f = stage(&values);
        args(0, 30.0, 40.0, &[35.0], &[]);
        assert_eq!(call(f, 6, 0, 0, [1, 5, 0]), 0);
        let whole = result();
        let mut parts = Vec::new();
        for (first, part) in [(0_u64, &values[..2]), (2, &values[2..])] {
            let f = stage(part);
            args(first, 30.0, 40.0, &[35.0], &[]);
            assert_eq!(
                call(f, u32::try_from(part.len()).unwrap_or(0), 0, 0, [1, 5, 0]),
                0
            );
            parts.extend(result());
        }
        let n = whole.len();
        let p = merge_ptr(u32::try_from(2 * n).unwrap_or(0));
        STATS.with(|s| s.borrow_mut().merge.copy_from_slice(&parts));
        assert!(!p.is_null());
        assert_eq!(merge([1, 5, 0]), 0);
        let merged = result();
        let close = |a: u64, b: u64| (f64::from_bits(a) - f64::from_bits(b)).abs() < 1e-12;
        assert_eq!(merged.first(), whole.first());
        assert_eq!(merged.get(1), whole.get(1));
        assert!(close(merged[2], whole[2]) && close(merged[3], whole[3]));
        assert_eq!(merged.get(4..), whole.get(4..));
    }

    // Given limits that differ, when the merge runs, then it answers 11 and writes nothing.
    #[test]
    fn merge_refuses_other_limits() {
        let f = stage(&[35.0]);
        args(0, 0.0, 1.0, &[1.0], &[]);
        assert_eq!(call(f, 1, 0, 0, [1, 0, 0]), 0);
        let mut one = result();
        let mut two = one.clone();
        two[8] = 2.0_f64.to_bits();
        one.extend(two);
        let _ = merge_ptr(u32::try_from(one.len()).unwrap_or(0));
        STATS.with(|s| s.borrow_mut().merge.copy_from_slice(&one));
        assert_eq!(merge([1, 0, 0]), STATS_MISMATCH);
    }
}
