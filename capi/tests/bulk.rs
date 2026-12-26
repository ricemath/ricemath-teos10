//! Bulk C call: bits equal to the plain Rust call on the reference rows, bad rows, four threads,
//! and the errors of the call itself (Given / When / Then, in Rust).

use ricemath_teos10::bulk::{call_batch, function_count, function_id, function_info};
use ricemath_teos10_capi::bulk::{
    RM_TEOS10_BULK_INPUT_COUNT, RM_TEOS10_BULK_UNKNOWN_FUNCTION, rm_teos10_bulk_call,
    rm_teos10_bulk_function_id,
};
use std::sync::Arc;

type TestResult = Result<(), Box<dyn core::error::Error>>;
type Part = (Vec<f64>, Vec<i32>, i32);

const POOL: [f64; 10] = [
    35.0, 34.0, 0.0, 30.5, 10.0, 2.0, 1000.0, -1.0, 1025.0, 4000.0,
];
const ROWS: usize = 23;

/// The reference rows of the repository tests (`tests/bulk.rs`): one pool, shifted by column.
fn column(k: usize) -> Vec<f64> {
    (0..ROWS)
        .map(|i| {
            POOL.get((i * (k + 1) + 3 * k) % POOL.len())
                .copied()
                .unwrap_or(f64::NAN)
        })
        .collect()
}

/// Calls the C entry point for rows `from..to` of the columns.
fn c_call(id: u32, cols: &[Vec<f64>], from: usize, to: usize) -> Result<Part, &'static str> {
    let mut ptrs = Vec::new();
    for c in cols {
        ptrs.push(c.get(from..to).ok_or("rows")?.as_ptr());
    }
    let mut out = vec![1.0; to - from];
    let mut st = vec![-1; to - from];
    let out_ptr = [out.as_mut_ptr()];
    // SAFETY: every pointer is valid for `to - from` values and the arrays do not overlap.
    let code = unsafe {
        rm_teos10_bulk_call(
            id,
            to - from,
            ptrs.as_ptr(),
            ptrs.len(),
            out_ptr.as_ptr(),
            1,
            st.as_mut_ptr(),
        )
    };
    Ok((out, st, code))
}

fn rust_call(
    id: u32,
    cols: &[Vec<f64>],
) -> Result<(Vec<f64>, Vec<i32>), Box<dyn core::error::Error>> {
    let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
    let mut out = vec![1.0; ROWS];
    let mut st = vec![-1; ROWS];
    call_batch(id, &refs, &mut [&mut out], &mut st)?;
    Ok((out, st))
}

fn columns_of(id: u32) -> Result<Vec<Vec<f64>>, &'static str> {
    let n = function_info(id).ok_or("id")?.inputs.len();
    Ok((0..n).map(column).collect())
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

#[test]
fn given_every_function_when_bulk_in_c_then_bits_equal_the_rust_call() -> TestResult {
    let mut nan_rows = 0;
    for id in 0..function_count() {
        let cols = columns_of(id)?;
        let (out, st, code) = c_call(id, &cols, 0, ROWS)?;
        let (want, want_st) = rust_call(id, &cols)?;
        assert_eq!(code, 0);
        assert_eq!(bits(&out), bits(&want), "function {id}");
        assert_eq!(st, want_st, "function {id}");
        nan_rows += out.iter().filter(|v| v.is_nan()).count();
    }
    assert!(nan_rows > 0, "the reference rows hold bad rows");
    Ok(())
}

#[test]
fn given_a_column_with_one_bad_row_when_c_bulk_runs_then_that_row_is_nan_and_status_set()
-> TestResult {
    let id = function_id("rho").ok_or("rho")?;
    let sa = [35.0, -1.0, 34.0];
    let cols = vec![sa.to_vec(), vec![10.0; 3], vec![100.0; 3]];
    let (out, st, code) = c_call(id, &cols, 0, 3)?;
    assert_eq!(code, 0);
    assert!(out.get(1).is_some_and(|v| v.is_nan()));
    assert_ne!(st.get(1).copied(), Some(0));
    for i in [0, 2] {
        let want = ricemath_teos10::rho(sa.get(i).copied().ok_or("i")?, 10.0, 100.0)?;
        assert_eq!(out.get(i).map(|v| v.to_bits()), Some(want.to_bits()));
        assert_eq!(st.get(i).copied(), Some(0));
    }
    Ok(())
}

#[test]
fn given_rows_cut_in_four_parts_on_four_threads_when_joined_then_equal_one_call() -> TestResult {
    for name in ["rho", "ct_from_t", "n_squared", "t_freezing"] {
        let id = function_id(name).ok_or("name")?;
        let cols = Arc::new(columns_of(id)?);
        let (whole, whole_st, _) = c_call(id, &cols, 0, ROWS)?;
        let cuts = [0, 6, 12, 18, ROWS];
        let handles: Vec<_> = cuts
            .windows(2)
            .map(|w| {
                let cols = Arc::clone(&cols);
                let (from, to) = (
                    w.first().copied().unwrap_or(0),
                    w.last().copied().unwrap_or(0),
                );
                std::thread::spawn(move || c_call(id, &cols, from, to))
            })
            .collect();
        let (mut out, mut st) = (Vec::new(), Vec::new());
        for h in handles {
            let (o, s, code) = h.join().map_err(|_| "thread")??;
            assert_eq!(code, 0);
            out.extend(o);
            st.extend(s);
        }
        assert_eq!(bits(&out), bits(&whole), "{name}");
        assert_eq!(st, whole_st, "{name}");
    }
    Ok(())
}

#[test]
fn given_a_bad_name_or_call_when_c_runs_then_the_error_comes_before_any_write() -> TestResult {
    // SAFETY: the literal is NUL-terminated.
    let missing = unsafe { rm_teos10_bulk_function_id(c"no_such_function".as_ptr()) };
    // SAFETY: a null name is allowed.
    let null = unsafe { rm_teos10_bulk_function_id(core::ptr::null()) };
    assert_eq!((missing, null), (-1, -1));
    let cols = vec![vec![35.0; 3]; 3];
    let (out, st, code) = c_call(u32::MAX, &cols, 0, 3)?;
    assert_eq!(code, RM_TEOS10_BULK_UNKNOWN_FUNCTION);
    assert_eq!((out, st), (vec![1.0; 3], vec![-1; 3]));
    let id = function_id("rho").ok_or("rho")?;
    let two = cols.get(..2).ok_or("cols")?;
    let (out, st, code) = c_call(id, two, 0, 3)?;
    assert_eq!(code, RM_TEOS10_BULK_INPUT_COUNT);
    assert_eq!((out, st), (vec![1.0; 3], vec![-1; 3]));
    Ok(())
}
