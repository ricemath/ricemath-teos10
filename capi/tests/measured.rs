//! Checks the C `_u` and `_f32_u` exports: agreement with the propagation form, atomic errors,
//! NULL pointers, notes, concurrency and header coverage.

use ricemath_teos10_capi::measured::{RmMeasured, RmMeasuredOut};
use ricemath_teos10_capi::propagate as p;
use ricemath_teos10_capi::{RM_TEOS10_INVALID_STD_DEV, RM_TEOS10_NULL_POINTER, measured as m};

const HEADER: &str = include_str!("../include/ricemath_teos10_measured.h");
const PROPAGATE: &str = include_str!("../include/ricemath_teos10_propagate.h");

fn mf(value: f64, std_dev: f64) -> RmMeasured<f64> {
    RmMeasured { value, std_dev }
}

fn blank<T: Copy>(v: T) -> RmMeasuredOut<T> {
    RmMeasuredOut {
        value: v,
        std_dev: v,
        note: -77,
    }
}

#[test]
fn rho_t_u_matches_propagate_and_all_exact_gives_zero() {
    let (v, u) = ([35.0, 10.0, 100.0], [0.01, 0.02, 1.0]);
    let mut out = [blank(-77.0_f64)];
    // SAFETY: valid arguments; `detail` may be null.
    let s = unsafe {
        m::rm_teos10_rho_t_u(
            mf(v[0], u[0]),
            mf(v[1], u[1]),
            mf(v[2], u[2]),
            out.as_mut_ptr(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(s, 0);
    let (mut a, mut b, mut n) = (0.0_f64, 0.0_f64, 0_i32);
    // SAFETY: valid arguments; no correlation and no gradient.
    let s2 = unsafe {
        p::rm_teos10_rho_t_propagate(
            v.as_ptr(),
            u.as_ptr(),
            core::ptr::null(),
            &raw mut a,
            &raw mut b,
            &raw mut n,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(s2, 0);
    assert_eq!(out[0].value.to_bits(), a.to_bits());
    assert_eq!(out[0].std_dev.to_bits(), b.to_bits());
    assert_eq!(out[0].note, n);
    // SAFETY: valid arguments.
    let s3 = unsafe {
        m::rm_teos10_rho_t_u(
            mf(v[0], 0.0),
            mf(v[1], 0.0),
            mf(v[2], 0.0),
            out.as_mut_ptr(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(s3, 0);
    assert_eq!(out[0].std_dev, 0.0);
}

#[test]
fn f32_form_runs_and_two_outputs_are_written() {
    let mut out = [blank(-77.0_f32); 2];
    let x = |value: f32, std_dev: f32| RmMeasured { value, std_dev };
    // SAFETY: valid arguments.
    let s = unsafe {
        m::rm_teos10_ct_first_derivatives_f32_u(
            x(35.0, 0.01),
            x(10.0, 0.01),
            out.as_mut_ptr(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(s, 0);
    assert!(out.iter().all(|o| o.value.is_finite() && o.std_dev >= 0.0));
}

#[test]
fn errors_leave_the_output_unchanged() {
    let mut out = [blank(-77.0_f64)];
    // SAFETY: valid arguments.
    let s = unsafe {
        m::rm_teos10_rho_t_u(
            mf(35.0, -1.0),
            mf(10.0, 0.0),
            mf(0.0, 0.0),
            out.as_mut_ptr(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(s & 255, RM_TEOS10_INVALID_STD_DEV);
    assert_eq!(out[0].value, -77.0);
    assert_eq!(out[0].note, -77);
    // SAFETY: a null `out` is the case under test.
    let s = unsafe {
        m::rm_teos10_rho_t_u(
            mf(35.0, 0.0),
            mf(10.0, 0.0),
            mf(0.0, 0.0),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(s & 255, RM_TEOS10_NULL_POINTER);
    // SAFETY: valid arguments; a nominal input out of range.
    let s = unsafe {
        m::rm_teos10_rho_t_u(
            mf(-5.0, 0.0),
            mf(10.0, 0.0),
            mf(0.0, 0.0),
            out.as_mut_ptr(),
            core::ptr::null_mut(),
        )
    };
    assert_ne!(s, 0);
    assert_eq!(out[0].note, -77);
}

#[test]
fn concurrent_callers_agree_with_serial_results() {
    let run = || {
        let mut out = [blank(0.0_f64)];
        // SAFETY: valid arguments.
        let s = unsafe {
            m::rm_teos10_rho_t_u(
                mf(35.0, 0.01),
                mf(10.0, 0.01),
                mf(100.0, 1.0),
                out.as_mut_ptr(),
                core::ptr::null_mut(),
            )
        };
        (
            s,
            out[0].value.to_bits(),
            out[0].std_dev.to_bits(),
            out[0].note,
        )
    };
    let serial = run();
    std::thread::scope(|sc| {
        let hs: Vec<_> = (0..4)
            .map(|_| sc.spawn(|| (0..200).all(|_| run() == serial)))
            .collect();
        for h in hs {
            assert!(h.join().unwrap_or(false));
        }
    });
}

#[test]
fn every_propagate_export_has_both_measured_forms() {
    for line in PROPAGATE
        .lines()
        .filter(|l| l.starts_with("int32_t rm_teos10_"))
    {
        let name = line
            .trim_start_matches("int32_t rm_teos10_")
            .split("_propagate")
            .next()
            .unwrap_or("");
        let suffix = if line.contains("_propagate_f32(") {
            "_f32_u("
        } else {
            "_u("
        };
        assert!(
            HEADER.contains(&format!("rm_teos10_{name}{suffix}")),
            "{name}{suffix}"
        );
    }
}
