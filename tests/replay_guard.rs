//! Tests of the replay helper itself: it rejects wrong results. Each test gives a closure that
//! is wrong in one way, and the replay must panic with `failed rows`.

mod common;

use ricemath_teos10::Float;
use ricemath_teos10::gibbs::gibbs;
use ricemath_teos10::potential::pt_from_t;

/// A relative error of 1e-9 is far above every bound of the f64 file.
#[test]
#[should_panic(expected = "failed rows")]
fn a_small_relative_error_fails() {
    common::replay::<f64, _>("pt0_from_t", |_, a| {
        pt_from_t(a[0], a[1], a[2], 0.0).map(|v| v * (1.0 + 1e-9))
    });
}

/// A value for an error row fails (the input checks are part of the contract).
#[test]
#[should_panic(expected = "failed rows")]
fn a_value_for_an_error_row_fails() {
    common::replay::<f64, _>("pt0_from_t", |_, a| Ok(a[1]));
}

/// The one-step lapse-rate form `pt = t + Gamma (p_ref - p)`, `Gamma = -g_tp / g_tt`, is the
/// naive method: it fails the bound of the potential temperature away from the surface.
#[test]
#[should_panic(expected = "failed rows")]
fn the_one_step_lapse_rate_form_fails() {
    common::replay::<f64, _>("pt_from_t", |_, a| {
        let (sa, t, p, p_ref) = (a[0], a[1], a[2], a[3]);
        let gamma = -gibbs(0, 1, 1, sa, t, p)? / gibbs(0, 2, 0, sa, t, p)?;
        Ok(t + gamma * (p_ref - p) * 1e4)
    });
}

/// The specific volume computed in f32 and replayed against the f64 file fails.
#[test]
#[should_panic(expected = "failed rows")]
fn f32_precision_fails_the_f64_file() {
    common::replay::<f64, _>("gibbs", |v, a| {
        let o: Vec<u32> = v.split(',').map(|s| s.parse().unwrap()).collect();
        let f = <f32 as Float>::from_f64;
        gibbs(o[0], o[1], o[2], f(a[0]), f(a[1]), f(a[2])).map(f64::from)
    });
}
