//! Checks the C `_propagate` exports: reference replay, correlation, atomic errors, limits,
//! concurrency and header coverage.

use ricemath_teos10_capi::propagate as c;
use ricemath_teos10_capi::{RM_TEOS10_NULL_POINTER, RmTeos10ErrorDetail};

const ROWS: &str = include_str!("../../tests/data/uncertain_reference.tsv");
const HEADER: &str = include_str!("../include/ricemath_teos10_propagate.h");

type F = dyn Fn(
        *const f64,
        *const f64,
        *const f64,
        *mut f64,
        *mut f64,
        *mut i32,
        *mut f64,
        *mut RmTeos10ErrorDetail,
    ) -> i32
    + Sync;

macro_rules! export {
    ($name:ident) => {
        // SAFETY: the tests pass valid pointers or deliberate nulls, as the C contract allows.
        &|a, b, d, e, f, g, h, i| unsafe { c::$name(a, b, d, e, f, g, h, i) }
    };
    ($name:ident, $($order:expr),+) => {
        // SAFETY: as above.
        &|a, b, d, e, f, g, h, i| unsafe { c::$name($($order),+, a, b, d, e, f, g, h, i) }
    };
}

#[derive(Debug, Clone, PartialEq)]
struct Out {
    code: i32,
    value: f64,
    std_dev: f64,
    note: i32,
    grad: Vec<f64>,
    field: String,
}

fn detail_field(d: &RmTeos10ErrorDetail) -> String {
    let bytes: Vec<u8> = d
        .field
        .iter()
        .take_while(|c| **c != 0)
        .map(|c| c.to_ne_bytes()[0])
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn run(f: &F, v: &[f64], u: &[f64], corr: Option<&[f64]>, want_grad: bool) -> Out {
    let (mut value, mut std_dev, mut note) = (-77.0_f64, -77.0_f64, -77_i32);
    let mut grad = vec![-77.0_f64; v.len()];
    let mut d = RmTeos10ErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };
    let code = f(
        v.as_ptr(),
        u.as_ptr(),
        corr.map_or(core::ptr::null(), <[f64]>::as_ptr),
        &raw mut value,
        &raw mut std_dev,
        &raw mut note,
        if want_grad {
            grad.as_mut_ptr()
        } else {
            core::ptr::null_mut()
        },
        &raw mut d,
    );
    Out {
        code,
        value,
        std_dev,
        note,
        grad,
        field: detail_field(&d),
    }
}

fn close(a: f64, b: f64, scale: f64) -> bool {
    (a - b).abs() <= 1e-9 * scale
}

fn ice2(name: &str) -> Option<Box<F>> {
    Some(match name {
        "rho_ice" => Box::new(export!(rm_teos10_rho_ice_propagate)),
        "entropy_ice" => Box::new(export!(rm_teos10_entropy_ice_propagate)),
        "enthalpy_ice" => Box::new(export!(rm_teos10_enthalpy_ice_propagate)),
        "internal_energy_ice" => Box::new(export!(rm_teos10_internal_energy_ice_propagate)),
        "cp_ice" => Box::new(export!(rm_teos10_cp_ice_propagate)),
        "specvol_ice" => Box::new(export!(rm_teos10_specvol_ice_propagate)),
        "alpha_wrt_t_ice" => Box::new(export!(rm_teos10_alpha_wrt_t_ice_propagate)),
        "kappa_t_ice" => Box::new(export!(rm_teos10_kappa_t_ice_propagate)),
        "kappa_ice" => Box::new(export!(rm_teos10_kappa_ice_propagate)),
        "sound_speed_ice" => Box::new(export!(rm_teos10_sound_speed_ice_propagate)),
        "adiabatic_lapse_rate_ice" => {
            Box::new(export!(rm_teos10_adiabatic_lapse_rate_ice_propagate))
        }
        "pressure_coefficient_ice" => {
            Box::new(export!(rm_teos10_pressure_coefficient_ice_propagate))
        }
        "helmholtz_energy_ice" => Box::new(export!(rm_teos10_helmholtz_energy_ice_propagate)),
        "chem_potential_water_ice" => {
            Box::new(export!(rm_teos10_chem_potential_water_ice_propagate))
        }
        "pt0_from_t_ice" => Box::new(export!(rm_teos10_pt0_from_t_ice_propagate)),
        "gibbs_ice_0_0" => Box::new(export!(rm_teos10_gibbs_ice_propagate, 0, 0)),
        "gibbs_ice_1_0" => Box::new(export!(rm_teos10_gibbs_ice_propagate, 1, 0)),
        "gibbs_ice_0_1" => Box::new(export!(rm_teos10_gibbs_ice_propagate, 0, 1)),
        "gibbs_ice_2_0" => Box::new(export!(rm_teos10_gibbs_ice_propagate, 2, 0)),
        "gibbs_ice_1_1" => Box::new(export!(rm_teos10_gibbs_ice_propagate, 1, 1)),
        "gibbs_ice_0_2" => Box::new(export!(rm_teos10_gibbs_ice_propagate, 0, 2)),
        _ => return None,
    })
}

fn sw3(name: &str) -> Option<Box<F>> {
    Some(match name {
        "rho_t" => Box::new(export!(rm_teos10_rho_t_propagate)),
        "specvol_t" => Box::new(export!(rm_teos10_specvol_t_propagate)),
        "alpha_wrt_t" => Box::new(export!(rm_teos10_alpha_wrt_t_propagate)),
        "beta_const_t" => Box::new(export!(rm_teos10_beta_const_t_propagate)),
        "kappa_t" => Box::new(export!(rm_teos10_kappa_t_propagate)),
        "kappa_const_t" => Box::new(export!(rm_teos10_kappa_const_t_propagate)),
        "sound_speed_t" => Box::new(export!(rm_teos10_sound_speed_t_propagate)),
        "entropy_t" => Box::new(export!(rm_teos10_entropy_t_propagate)),
        "enthalpy_t" => Box::new(export!(rm_teos10_enthalpy_t_propagate)),
        "internal_energy_t" => Box::new(export!(rm_teos10_internal_energy_t_propagate)),
        "cp_t" => Box::new(export!(rm_teos10_cp_t_propagate)),
        "chem_potential_water_t" => Box::new(export!(rm_teos10_chem_potential_water_t_propagate)),
        "chem_potential_relative_t" => {
            Box::new(export!(rm_teos10_chem_potential_relative_t_propagate))
        }
        "dilution_coefficient_t" => Box::new(export!(rm_teos10_dilution_coefficient_t_propagate)),
        _ => return None,
    })
}

#[test]
fn replay_the_reference_through_c() {
    let mut count = 0;
    for line in ROWS.lines().skip(2) {
        let f: Vec<&str> = line.split('\t').collect();
        let x: Vec<f64> = f[1..].iter().map(|s| s.parse().unwrap()).collect();
        let zeros = [0.0; 3];
        let (out, want) = if let Some(name) = f[0].strip_prefix("sw:") {
            let v = &x[..3];
            (
                run(&*sw3(name).expect("known function"), v, &zeros, None, true),
                x[4..7].to_vec(),
            )
        } else if f[0] == "pt_from_t_ice" {
            let g = export!(rm_teos10_pt_from_t_ice_propagate);
            (run(g, &x[..3], &zeros, None, true), x[4..7].to_vec())
        } else {
            let g = ice2(f[0]).expect("known function");
            (run(&*g, &x[..2], &zeros, None, true), x[4..6].to_vec())
        };
        assert_eq!(out.code, 0, "{line}");
        let scale = want.iter().fold(0.0_f64, |a, b| a.max(b.abs()));
        for (a, b) in out.grad.iter().zip(&want) {
            assert!(close(*a, *b, scale), "{line}: {a} against {b}");
        }
        assert_eq!(out.std_dev, 0.0, "{line}");
        assert!(close(out.value, x[3], x[3].abs()), "{line}");
        count += 1;
    }
    assert_eq!(count, ROWS.lines().count() - 2);
}

#[test]
fn nominal_bits_equal_the_plain_result() -> Result<(), Box<dyn core::error::Error>> {
    let v = [35.0_f64, 10.0, 1000.0];
    let out = run(
        export!(rm_teos10_rho_t_propagate),
        &v,
        &[0.01, 0.1, 1.0],
        None,
        true,
    );
    let plain = ricemath_teos10::density::rho_t(v[0], v[1], v[2])?;
    assert_eq!(out.value.to_bits(), plain.to_bits());
    let rust = ricemath_teos10::density::rho_t_propagate(v, [0.01, 0.1, 1.0], None)?;
    assert_eq!(out.std_dev.to_bits(), rust.output.std_dev.to_bits());
    assert_eq!(out.grad, rust.gradient.to_vec());
    Ok(())
}

#[test]
fn linked_and_exact_inputs() {
    let f = export!(rm_teos10_rho_t_propagate);
    let (v, u) = ([35.0, 10.0, 1000.0], [0.02, 0.3, 5.0]);
    let free = run(f, &v, &u, None, true);
    let ident = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    assert_eq!(run(f, &v, &u, Some(&ident), false).std_dev, free.std_dev);
    let r = [1.0, 0.5, -0.2, 0.5, 1.0, 0.1, -0.2, 0.1, 1.0];
    let linked = run(f, &v, &u, Some(&r), true);
    let mut var = 0.0;
    for i in 0..3 {
        for j in 0..3 {
            var += linked.grad[i] * linked.grad[j] * u[i] * u[j] * r[i * 3 + j];
        }
    }
    assert!(close(linked.std_dev, var.sqrt(), linked.std_dev));
    assert_eq!(run(f, &v, &u, Some(&r), false).std_dev, linked.std_dev);
    // Exact inputs: zero deviation, and the gradient still holds every input.
    let exact = run(f, &v, &[0.0; 3], None, true);
    assert_eq!((exact.code, exact.std_dev), (0, 0.0));
    assert!(exact.grad.iter().all(|g| g.is_finite() && *g != 0.0));
}

#[test]
fn invalid_inputs_leave_the_outputs_unchanged() {
    let f = export!(rm_teos10_rho_t_propagate);
    let v = [35.0, 10.0, 1000.0];
    for (u, pos) in [
        ([-1.0, 0.0, 0.0], 0),
        ([0.0, f64::NAN, 0.0], 1),
        ([0.0, 0.0, f64::INFINITY], 2),
    ] {
        let o = run(f, &v, &u, None, true);
        assert_eq!(o.code, 7 + 256 * (pos + 1));
        assert_eq!(o.field, "std_dev");
        assert_eq!((o.value, o.std_dev, o.note), (-77.0, -77.0, -77));
        assert!(o.grad.iter().all(|g| g.to_bits() == (-77.0_f64).to_bits()));
    }
    let bad = run(f, &[-1.0, 10.0, 1000.0], &[0.0; 3], None, true);
    let plain = {
        let mut out = 0.0;
        // SAFETY: valid output pointer, null detail.
        unsafe {
            ricemath_teos10_capi::rm_teos10_rho_t(
                -1.0,
                10.0,
                1000.0,
                &raw mut out,
                core::ptr::null_mut(),
            )
        }
    };
    assert_eq!(bad.code, plain);
    assert_eq!(bad.value, -77.0);
    // A null required pointer.
    let mut d = [0.0_f64; 1];
    let mut note = 0_i32;
    // SAFETY: the null `value` is rejected before any read; the other pointers are valid.
    let code = unsafe {
        c::rm_teos10_rho_t_propagate(
            core::ptr::null(),
            v.as_ptr(),
            core::ptr::null(),
            d.as_mut_ptr(),
            d.as_mut_ptr(),
            &raw mut note,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(
        code,
        RM_TEOS10_NULL_POINTER + 256,
        "value is the first pointer"
    );
    assert_eq!(d[0], 0.0);
}

#[test]
fn near_limit_status_is_zero_with_a_note() {
    let f = export!(rm_teos10_rho_t_propagate);
    let o = run(f, &[0.01, 10.0, 100.0], &[0.01, 0.0, 0.0], None, true);
    assert_eq!(o.code, 0);
    assert_eq!(o.note, 1 + 256, "near_limit names input sa");
    assert!(o.value.is_finite() && o.std_dev.is_finite());
    let g = export!(rm_teos10_t_freezing_air_propagate);
    let c = run(g, &[35.0, 100.0, 0.0], &[0.0, 0.0, 0.01], None, true);
    assert_eq!(c.code, 0);
    assert_eq!(c.note & 255, 1);
}

#[test]
fn concurrent_callers_agree_with_serial_results() {
    let f = export!(rm_teos10_rho_t_propagate);
    let g = export!(rm_teos10_t_freezing_air_propagate);
    let inputs: Vec<[f64; 3]> = (0..4)
        .map(|k| {
            [
                30.0 + f64::from(k),
                5.0 + f64::from(k),
                100.0 * f64::from(k + 1),
            ]
        })
        .collect();
    let serial: Vec<(Out, Out)> = inputs
        .iter()
        .map(|v| {
            (
                run(f, v, &[0.01, 0.1, 1.0], None, true),
                run(g, &[v[0], v[2], 0.0], &[0.0, 0.0, 0.01], None, true),
            )
        })
        .collect();
    std::thread::scope(|s| {
        for (v, want) in inputs.iter().zip(&serial) {
            s.spawn(move || {
                for _ in 0..200 {
                    assert_eq!(&run(f, v, &[0.01, 0.1, 1.0], None, true), &want.0);
                    assert_eq!(
                        &run(g, &[v[0], v[2], 0.0], &[0.0, 0.0, 0.01], None, true),
                        &want.1
                    );
                }
            });
        }
    });
}

#[test]
fn every_plain_export_with_a_core_propagate_form_is_declared() {
    let declared = HEADER.matches("_propagate(").count();
    let declared_f32 = HEADER.matches("_propagate_f32(").count();
    assert_eq!((declared, declared_f32), (94, 94));
}
