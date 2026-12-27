//! The bulk call of the C library with statistics, and the merge of two statistics structures.
//!
//! The statistics describe the results of the formula, not the uncertainty of the inputs. A
//! failed row (status not 0, or a result that is not finite) is counted and left out of every
//! other statistic. The structure starts with its own size, so that it can grow later: a call
//! or a merge reads the size first and reads nothing past it.

use crate::bulk::{
    RM_TEOS10_BULK_STATS_BAD, RM_TEOS10_BULK_STATS_MISMATCH, RM_TEOS10_BULK_STATS_SIZE,
};
use core::cmp::Ordering;
use ricemath_teos10::bulk::{self, BulkError};

/// The rows that one pass holds on the stack when no column is stored.
const CHUNK: usize = 256;
/// The most input columns of a function of the table.
const MAX_INPUTS: usize = 7;

/// A summary of values: count, failed rows, mean, sum of squares, smallest and largest value.
///
/// An all-zero summary is empty. The smallest and the largest value are valid when `count` is
/// more than 0.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RmTeos10Summary {
    /// The rows with a finite value.
    pub count: u64,
    /// The failed rows.
    pub failed: u64,
    /// The mean (0 when `count` is 0).
    pub mean: f64,
    /// The sum of the squares of the differences from the mean.
    pub m2: f64,
    /// The row number of the smallest value.
    pub min_row: u64,
    /// The smallest value.
    pub min_value: f64,
    /// The row number of the largest value.
    pub max_row: u64,
    /// The largest value.
    pub max_value: f64,
}

/// The rows on each side of a limit.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RmTeos10Limit {
    /// The limit; set it before the call.
    pub limit: f64,
    /// The rows with a value below the limit.
    pub below: u64,
    /// The rows with a value at the limit or above it.
    pub at_or_above: u64,
}

/// The statistics of a bulk call. The first field is the size of the structure.
#[repr(C)]
#[derive(Debug)]
pub struct RmTeos10BulkStats {
    /// The size of this structure in bytes: set it to `rm_teos10_bulk_stats_size()`.
    pub size: usize,
    /// The row number of row 0 of this call in the whole file.
    pub first_row: u64,
    /// The summary of all rows.
    pub summary: RmTeos10Summary,
    /// The limits, or null when `n_limits` is 0.
    pub limits: *mut RmTeos10Limit,
    /// The number of limits.
    pub n_limits: usize,
    /// The low edge of the histogram (included).
    pub hist_low: f64,
    /// The high edge of the histogram (excluded).
    pub hist_high: f64,
    /// The counts of the bins, or null for no histogram.
    pub hist_counts: *mut u64,
    /// The number of bins.
    pub hist_bins: usize,
    /// The rows below `hist_low`.
    pub hist_below: u64,
    /// The rows at `hist_high` or above.
    pub hist_above: u64,
    /// The group number of each row of the whole file, or null for no groups.
    pub group_ids: *const u32,
    /// The number of entries of `group_ids`.
    pub n_group_ids: usize,
    /// One summary for each group, or null for no groups.
    pub groups: *mut RmTeos10Summary,
    /// The number of groups.
    pub n_groups: usize,
}

impl RmTeos10Summary {
    fn push(&mut self, row: u64, value: f64) {
        self.count = self.count.saturating_add(1);
        let d = value - self.mean;
        self.mean += d / count_f64(self.count);
        self.m2 += d * (value - self.mean);
        if self.count == 1 || value < self.min_value {
            self.min_row = row;
            self.min_value = value;
        }
        if self.count == 1 || value > self.max_value {
            self.max_row = row;
            self.max_value = value;
        }
    }

    /// Adds the summary `other` to this one (the merge of two parts of a split run).
    pub fn merge(&mut self, other: &Self) {
        self.failed = self.failed.saturating_add(other.failed);
        if other.count == 0 {
            return;
        }
        if self.count == 0 {
            let failed = self.failed;
            *self = *other;
            self.failed = failed;
            return;
        }
        let n = self.count.saturating_add(other.count);
        let (na, nb, nt) = (count_f64(self.count), count_f64(other.count), count_f64(n));
        let d = other.mean - self.mean;
        self.mean += d * (nb / nt);
        self.m2 += other.m2 + d * d * (na * nb / nt);
        if takes(
            other.min_value,
            self.min_value,
            other.min_row < self.min_row,
            Ordering::Less,
        ) {
            self.min_row = other.min_row;
            self.min_value = other.min_value;
        }
        if takes(
            other.max_value,
            self.max_value,
            other.max_row < self.max_row,
            Ordering::Greater,
        ) {
            self.max_row = other.max_row;
            self.max_value = other.max_value;
        }
        self.count = n;
    }
}

/// True when the value `a` beats `b` in the direction `want`, or ties with an earlier row.
fn takes(a: f64, b: f64, earlier: bool, want: Ordering) -> bool {
    match a.partial_cmp(&b) {
        Some(o) if o == want => true,
        Some(Ordering::Equal) => earlier,
        _ => false,
    }
}

/// A count as `f64`, rounded to nearest, in two exact halves.
fn count_f64(n: u64) -> f64 {
    let high = u32::try_from(n >> 32).unwrap_or(u32::MAX);
    let low = u32::try_from(n & 0xFFFF_FFFF).unwrap_or(0);
    f64::from(high) * 4_294_967_296.0 + f64::from(low)
}

/// The size in bytes of [`RmTeos10BulkStats`]: the value for its `size` field.
#[unsafe(no_mangle)]
pub extern "C" fn rm_teos10_bulk_stats_size() -> usize {
    size_of::<RmTeos10BulkStats>()
}

/// Reads the size field of `p` and checks it. Nothing past the size field is read before.
///
/// # Safety
/// `p` is null or points to at least `size_of::<usize>()` readable bytes.
unsafe fn checked<'a>(p: *mut RmTeos10BulkStats) -> Result<&'a mut RmTeos10BulkStats, i32> {
    if p.is_null() {
        return Err(crate::RM_TEOS10_NULL_POINTER);
    }
    // SAFETY: the first field is a `usize` and `p` is non-null and aligned by the contract.
    let size = unsafe { p.cast::<usize>().read() };
    if size != size_of::<RmTeos10BulkStats>() {
        return Err(RM_TEOS10_BULK_STATS_SIZE);
    }
    // SAFETY: the size field says that the whole structure is there.
    Ok(unsafe { &mut *p })
}

/// Makes a slice from a pointer and a count; null is an empty slice.
///
/// # Safety
/// A non-null `p` is valid for `n` values.
unsafe fn slice_of<'a, T>(p: *const T, n: usize) -> Result<&'a [T], i32> {
    if n == 0 {
        return Ok(&[]);
    }
    if p.is_null() {
        return Err(crate::RM_TEOS10_NULL_POINTER);
    }
    // SAFETY: `p` is non-null and valid for `n` values by the contract.
    Ok(unsafe { core::slice::from_raw_parts(p, n) })
}

/// The mutable form of [`slice_of`].
///
/// # Safety
/// A non-null `p` is valid for `n` writes.
unsafe fn slice_mut<'a, T>(p: *mut T, n: usize) -> Result<&'a mut [T], i32> {
    if n == 0 {
        return Ok(&mut []);
    }
    if p.is_null() {
        return Err(crate::RM_TEOS10_NULL_POINTER);
    }
    // SAFETY: `p` is non-null and valid for `n` writes by the contract.
    Ok(unsafe { core::slice::from_raw_parts_mut(p, n) })
}

/// The edge `i` of the histogram.
fn edge(s: &RmTeos10BulkStats, i: usize) -> f64 {
    let (i, bins) = (
        u64::try_from(i).unwrap_or(u64::MAX),
        u64::try_from(s.hist_bins).unwrap_or(u64::MAX),
    );
    s.hist_low + (s.hist_high - s.hist_low) * count_f64(i) / count_f64(bins)
}

/// The parts of the structure as slices.
struct Parts<'a> {
    limits: &'a mut [RmTeos10Limit],
    counts: &'a mut [u64],
    ids: &'a [u32],
    groups: &'a mut [RmTeos10Summary],
}

/// # Safety
/// The pointers of `s` are valid for their counts.
unsafe fn parts<'a>(s: &RmTeos10BulkStats) -> Result<Parts<'a>, i32> {
    let bins = if s.hist_counts.is_null() {
        0
    } else {
        s.hist_bins
    };
    // SAFETY: the pointers of `s` are valid for their counts by the contract.
    let limits = unsafe { slice_mut(s.limits, s.n_limits) }?;
    // SAFETY: as above.
    let counts = unsafe { slice_mut(s.hist_counts, bins) }?;
    // SAFETY: as above.
    let ids = unsafe { slice_of(s.group_ids, s.n_group_ids) }?;
    // SAFETY: as above.
    let groups = unsafe { slice_mut(s.groups, s.n_groups) }?;
    Ok(Parts {
        limits,
        counts,
        ids,
        groups,
    })
}

/// Checks the histogram edges and the group numbers.
fn check_parts(s: &RmTeos10BulkStats, p: &Parts<'_>, rows: usize) -> Result<(), i32> {
    let ok_hist = s.hist_counts.is_null()
        || (s.hist_low.is_finite()
            && s.hist_high.is_finite()
            && (s.hist_high - s.hist_low).is_finite()
            && s.hist_low < s.hist_high
            && s.hist_bins > 0);
    if !ok_hist {
        return Err(RM_TEOS10_BULK_STATS_BAD);
    }
    if !s.groups.is_null() || !s.group_ids.is_null() {
        let end = u64::try_from(rows)
            .ok()
            .and_then(|r| s.first_row.checked_add(r));
        let have = u64::try_from(p.ids.len()).unwrap_or(u64::MAX);
        if end.is_none_or(|e| e > have) || p.ids.iter().any(|g| (*g as usize) >= p.groups.len()) {
            return Err(RM_TEOS10_BULK_STATS_BAD);
        }
    }
    Ok(())
}

/// The code of an error of the plain call.
fn code_of(e: &BulkError) -> i32 {
    match e {
        BulkError::UnknownFunction => crate::bulk::RM_TEOS10_BULK_UNKNOWN_FUNCTION,
        BulkError::InputCount { .. } => crate::bulk::RM_TEOS10_BULK_INPUT_COUNT,
        BulkError::OutputCount { .. } => crate::bulk::RM_TEOS10_BULK_OUTPUT_COUNT,
        _ => crate::RM_TEOS10_UNKNOWN_ERROR,
    }
}

/// Reads one input pointer of the table.
///
/// # Safety
/// `inputs` holds `k + 1` pointers, each valid for `rows` values.
unsafe fn read_column<'a>(
    inputs: *const *const f64,
    k: usize,
    rows: usize,
) -> Result<&'a [f64], i32> {
    // SAFETY: `inputs` holds more than `k` pointers by the contract.
    let at = inputs.wrapping_add(k);
    // SAFETY: `at` points to one of the pointers of `inputs`.
    let p = unsafe { at.read() };
    if p.is_null() {
        return Err(crate::RM_TEOS10_NULL_POINTER);
    }
    // SAFETY: `p` is non-null and valid for `rows` values by the contract.
    unsafe { slice_of(p, rows) }
}

/// The checked arguments of one call.
struct Call<'a> {
    function: u32,
    rows: usize,
    columns: [&'a [f64]; MAX_INPUTS],
    n_inputs: usize,
    out: Option<(&'a mut [f64], &'a mut [i32])>,
}

/// Adds one row to every part that is present.
fn record_row(s: &mut RmTeos10BulkStats, p: &mut Parts<'_>, row: u64, value: Option<f64>) {
    let gid = p
        .ids
        .get(usize::try_from(row).unwrap_or(usize::MAX))
        .copied();
    let group = gid.and_then(|g| p.groups.get_mut(g as usize));
    let Some(v) = value else {
        if let Some(g) = group {
            g.failed = g.failed.saturating_add(1);
        }
        s.summary.failed = s.summary.failed.saturating_add(1);
        return;
    };
    if let Some(g) = group {
        g.push(row, v);
    }
    s.summary.push(row, v);
    for l in p.limits.iter_mut() {
        if v < l.limit {
            l.below = l.below.saturating_add(1);
        } else {
            l.at_or_above = l.at_or_above.saturating_add(1);
        }
    }
    if !p.counts.is_empty() {
        record_hist(s, p.counts, v);
    }
}

/// Runs the rows in chunks and records them.
fn run_rows(c: &mut Call<'_>, s: &mut RmTeos10BulkStats, p: &mut Parts<'_>) -> Result<(), i32> {
    let (mut out_buf, mut st_buf) = ([0.0_f64; CHUNK], [0_i32; CHUNK]);
    let mut start = 0_usize;
    while start < c.rows {
        let n = (c.rows - start).min(CHUNK);
        let mut cols: [&[f64]; MAX_INPUTS] = [&[]; MAX_INPUTS];
        for (slot, col) in cols.iter_mut().zip(c.columns.iter()) {
            *slot = col.get(start..start + n).unwrap_or(&[]);
        }
        let cols = cols.get(..c.n_inputs).unwrap_or(&[]);
        let (o, st): (&mut [f64], &mut [i32]) = match c.out.as_mut() {
            Some((o, st)) => (
                o.get_mut(start..start + n).unwrap_or(&mut []),
                st.get_mut(start..start + n).unwrap_or(&mut []),
            ),
            None => (
                out_buf.get_mut(..n).unwrap_or(&mut []),
                st_buf.get_mut(..n).unwrap_or(&mut []),
            ),
        };
        bulk::call_batch(c.function, cols, &mut [&mut *o], &mut *st).map_err(|e| code_of(&e))?;
        for (k, (v, code)) in o.iter().zip(st.iter()).enumerate() {
            let value = if *code == 0 && v.is_finite() {
                Some(*v)
            } else {
                None
            };
            record_row(s, p, s.first_row + (start + k) as u64, value);
        }
        start += n;
    }
    Ok(())
}

/// Checks the table arguments and reads the columns and the optional result column.
///
/// # Safety
/// The pointers are valid for their counts.
unsafe fn read_call<'a>(
    function: u32,
    rows: usize,
    inputs: *const *const f64,
    n_inputs: usize,
    outputs: *const *mut f64,
    n_outputs: usize,
    status: *mut i32,
) -> Result<Call<'a>, i32> {
    let info = bulk::function_info(function).ok_or(crate::bulk::RM_TEOS10_BULK_UNKNOWN_FUNCTION)?;
    if n_inputs != info.inputs.len() || n_inputs > MAX_INPUTS {
        return Err(crate::bulk::RM_TEOS10_BULK_INPUT_COUNT);
    }
    if n_outputs > 1 || (n_outputs == 1 && info.outputs.len() != 1) {
        return Err(crate::bulk::RM_TEOS10_BULK_OUTPUT_COUNT);
    }
    let mut columns: [&[f64]; MAX_INPUTS] = [&[]; MAX_INPUTS];
    let mut out = None;
    if rows > 0 {
        if inputs.is_null() {
            return Err(crate::RM_TEOS10_NULL_POINTER);
        }
        for (k, slot) in columns.iter_mut().take(n_inputs).enumerate() {
            // SAFETY: `inputs` holds `n_inputs` pointers by the contract.
            *slot = unsafe { read_column(inputs, k, rows) }?;
        }
        if n_outputs == 1 && !outputs.is_null() {
            // SAFETY: `outputs` holds one pointer.
            let o = unsafe { outputs.read() };
            if o.is_null() || status.is_null() {
                return Err(crate::RM_TEOS10_NULL_POINTER);
            }
            // SAFETY: `o` and `status` are valid for `rows` writes by the contract.
            let o = unsafe { slice_mut(o, rows) }?;
            // SAFETY: as above.
            let st = unsafe { slice_mut(status, rows) }?;
            out = Some((o, st));
        }
    }
    Ok(Call {
        function,
        rows,
        columns,
        n_inputs,
        out,
    })
}

/// Runs function `function` for `rows` rows in `f64` and adds the rows to `acc`.
///
/// `outputs` (one pointer to `rows` values) and `status` may be null when only statistics are
/// wanted; then no result is stored. A null `acc` makes this the plain call
/// `rm_teos10_bulk_call`, with equal result bits. With `acc`, `acc->first_row` is the row
/// number of row 0, so a file in chunks keeps the row numbers; the same `acc` continues over
/// the chunks and nothing is reset. The return value is 0 or an error code: 4, 7, 8, 9, 10
/// (size of `acc` unknown), 12 (bad histogram or group numbers). The call is checked first:
/// then nothing is written and nothing is recorded.
///
/// # Safety
/// Each pointer is valid for its count and aligned; `acc` is null or points to a structure
/// whose first field is its size; the outputs do not overlap another argument.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_teos10_bulk_call_stats(
    function: u32,
    rows: usize,
    inputs: *const *const f64,
    n_inputs: usize,
    outputs: *const *mut f64,
    n_outputs: usize,
    status: *mut i32,
    acc: *mut RmTeos10BulkStats,
) -> i32 {
    if acc.is_null() {
        // SAFETY: the contract of this function is that of `rm_teos10_bulk_call`.
        return unsafe {
            crate::bulk::rm_teos10_bulk_call(
                function, rows, inputs, n_inputs, outputs, n_outputs, status,
            )
        };
    }
    // SAFETY: `acc` is non-null; the size is read first.
    let s = match unsafe { checked(acc) } {
        Ok(s) => s,
        Err(e) => return e,
    };
    // SAFETY: the pointers are valid for their counts by the contract.
    let mut call =
        match unsafe { read_call(function, rows, inputs, n_inputs, outputs, n_outputs, status) } {
            Ok(c) => c,
            Err(e) => return e,
        };
    // SAFETY: the pointers of `s` are valid for their counts by the contract.
    let mut p = match unsafe { parts(s) } {
        Ok(p) => p,
        Err(e) => return e,
    };
    if let Err(e) = check_parts(s, &p, rows) {
        return e;
    }
    if let Err(e) = run_rows(&mut call, s, &mut p) {
        return e;
    }
    s.first_row = s.first_row.saturating_add(rows as u64);
    crate::RM_TEOS10_OK
}

fn record_hist(s: &mut RmTeos10BulkStats, counts: &mut [u64], v: f64) {
    if v < s.hist_low {
        s.hist_below = s.hist_below.saturating_add(1);
        return;
    }
    if v >= s.hist_high {
        s.hist_above = s.hist_above.saturating_add(1);
        return;
    }
    let (mut lo, mut hi) = (0_usize, counts.len().saturating_sub(1));
    while lo < hi {
        let mid = lo + (hi - lo).div_ceil(2);
        if edge(s, mid) <= v {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    if let Some(c) = counts.get_mut(lo) {
        *c = c.saturating_add(1);
    }
}

/// Adds the statistics of `other` to `dst` (the merge of two parts of a split run).
///
/// Both structures must have a known size, the same limits (equal bits), the same histogram
/// edges and bins, and the same number of groups. Returns 0, 4 for a null pointer, 10 when a
/// size is unknown or too small, 11 when the parts do not match. Nothing changes on an error.
/// `first_row` of `dst` is not changed.
///
/// # Safety
/// Both pointers point to structures whose first field is their size; the arrays that they
/// point to are valid for their counts; the two structures do not overlap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_teos10_bulk_stats_merge(
    dst: *mut RmTeos10BulkStats,
    other: *const RmTeos10BulkStats,
) -> i32 {
    // SAFETY: the sizes are read first.
    let a = match unsafe { checked(dst) } {
        Ok(a) => a,
        Err(e) => return e,
    };
    // SAFETY: the size is read first.
    let b = match unsafe { checked(other.cast_mut()) } {
        Ok(b) => b,
        Err(e) => return e,
    };
    // SAFETY: the pointers are valid for their counts by the contract.
    let (pa, pb) = match (unsafe { parts(a) }, unsafe { parts(b) }) {
        (Ok(pa), Ok(pb)) => (pa, pb),
        (Err(e), _) | (_, Err(e)) => return e,
    };
    let hist_a = !a.hist_counts.is_null();
    let same_hist = hist_a != b.hist_counts.is_null()
        && (!hist_a
            || (a.hist_low.to_bits() == b.hist_low.to_bits()
                && a.hist_high.to_bits() == b.hist_high.to_bits()
                && pa.counts.len() == pb.counts.len()));
    let same_limits = pa.limits.len() == pb.limits.len()
        && pa
            .limits
            .iter()
            .zip(pb.limits.iter())
            .all(|(x, y)| x.limit.to_bits() == y.limit.to_bits());
    if !same_hist || !same_limits || pa.groups.len() != pb.groups.len() {
        return RM_TEOS10_BULK_STATS_MISMATCH;
    }
    a.summary.merge(&b.summary);
    for (x, y) in pa.limits.iter_mut().zip(pb.limits.iter()) {
        x.below = x.below.saturating_add(y.below);
        x.at_or_above = x.at_or_above.saturating_add(y.at_or_above);
    }
    for (x, y) in pa.counts.iter_mut().zip(pb.counts.iter()) {
        *x = x.saturating_add(*y);
    }
    a.hist_below = a.hist_below.saturating_add(b.hist_below);
    a.hist_above = a.hist_above.saturating_add(b.hist_above);
    for (x, y) in pa.groups.iter_mut().zip(pb.groups.iter()) {
        x.merge(y);
    }
    crate::RM_TEOS10_OK
}

/// Adds the summary `other` to the summary `dst`.
///
/// # Safety
/// Both pointers point to valid summaries that do not overlap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_teos10_bulk_summary_merge(
    dst: *mut RmTeos10Summary,
    other: *const RmTeos10Summary,
) -> i32 {
    // SAFETY: both are null or valid by the contract.
    match (unsafe { dst.as_mut() }, unsafe { other.as_ref() }) {
        (Some(a), Some(b)) => {
            a.merge(b);
            crate::RM_TEOS10_OK
        }
        _ => crate::RM_TEOS10_NULL_POINTER,
    }
}
