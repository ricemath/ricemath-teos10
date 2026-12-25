//! Part 1 (rest) of the uncertain forms: the 14 functions of the in-situ temperature in
//! `chemical`, `density` and `energy`. Each gradient is checked against a central difference of
//! the plain function (a test-only route), the value bits against the plain result, the all-exact
//! case, the warnings, the error at `sa = 0` and a fixed-seed Monte Carlo run for 5 functions
//! (one with correlated inputs). The derivatives against mpmath are in `tests/uncertain.rs`.

use ricemath_teos10::Error;
use ricemath_teos10::chemical::*;
use ricemath_teos10::density::*;
use ricemath_teos10::energy::*;
use ricemath_teos10::uncertain::{Measured, Uncertain, UncertainError, WarningKind};

type Plain = fn(f64, f64, f64) -> Result<f64, Error>;
type U = fn(Measured<f64>, Measured<f64>, Measured<f64>) -> Result<Uncertain<f64>, UncertainError>;
type Prop = fn(
    [f64; 3],
    [f64; 3],
    Option<&[[f64; 3]; 3]>,
) -> Result<ricemath_teos10::uncertain::Propagated<f64, 3>, UncertainError>;

macro_rules! cases {
    ($($f:ident, $u:ident, $p:ident);* $(;)?) => {
        vec![$(row(stringify!($f), $f::<f64>, $u::<f64>, $p::<f64>)),*]
    };
}

// The arguments coerce the function items to function pointers.
fn row(name: &'static str, f: Plain, u: U, p: Prop) -> (&'static str, Plain, U, Prop) {
    (name, f, u, p)
}

fn all() -> Vec<(&'static str, Plain, U, Prop)> {
    cases!(
        chem_potential_water_t, chem_potential_water_t_u, chem_potential_water_t_propagate;
        chem_potential_relative_t, chem_potential_relative_t_u, chem_potential_relative_t_propagate;
        dilution_coefficient_t, dilution_coefficient_t_u, dilution_coefficient_t_propagate;
        rho_t, rho_t_u, rho_t_propagate;
        specvol_t, specvol_t_u, specvol_t_propagate;
        alpha_wrt_t, alpha_wrt_t_u, alpha_wrt_t_propagate;
        beta_const_t, beta_const_t_u, beta_const_t_propagate;
        kappa_t, kappa_t_u, kappa_t_propagate;
        kappa_const_t, kappa_const_t_u, kappa_const_t_propagate;
        sound_speed_t, sound_speed_t_u, sound_speed_t_propagate;
        entropy_t, entropy_t_u, entropy_t_propagate;
        enthalpy_t, enthalpy_t_u, enthalpy_t_propagate;
        internal_energy_t, internal_energy_t_u, internal_energy_t_propagate;
        cp_t, cp_t_u, cp_t_propagate;
    )
}

const X: [f64; 3] = [35.0, 10.0, 1000.0];

#[test]
fn gradients_agree_with_central_differences() {
    let steps = [1e-3, 1e-3, 1.0];
    for (name, plain, _, prop) in all() {
        let g = prop(X, [0.0; 3], None).unwrap().gradient;
        let value = plain(X[0], X[1], X[2]).unwrap();
        for i in 0..3 {
            let (mut hi, mut lo) = (X, X);
            hi[i] += steps[i];
            lo[i] -= steps[i];
            let fd = (plain(hi[0], hi[1], hi[2]).unwrap() - plain(lo[0], lo[1], lo[2]).unwrap())
                / (2.0 * steps[i]);
            let tol = 1e-5 * (fd.abs() + g[i].abs()) + 1e-9 * value.abs() / steps[i] * 1e-3;
            assert!(
                (fd - g[i]).abs() <= tol,
                "{name} input {i}: {} against {fd}",
                g[i]
            );
        }
    }
}

#[test]
fn values_have_the_bits_of_the_plain_result_and_exact_inputs_give_zero() {
    for (name, plain, u, prop) in all() {
        let want = plain(X[0], X[1], X[2]).unwrap();
        let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
        let r = u(m(X[0], 0.01), m(X[1], 0.02), m(X[2], 1.0)).unwrap();
        assert_eq!(r.value.to_bits(), want.to_bits(), "{name}");
        assert!(r.std_dev > 0.0 && r.std_dev.is_finite(), "{name}");
        assert!(r.warning.is_none(), "{name}");
        let e = u(m(X[0], 0.0), m(X[1], 0.0), m(X[2], 0.0)).unwrap();
        assert_eq!(e.value.to_bits(), want.to_bits(), "{name}");
        assert_eq!(e.std_dev, 0.0, "{name}");
        let pr = prop(X, [0.01, 0.02, 1.0], None).unwrap();
        assert_eq!(pr.output.value.to_bits(), want.to_bits(), "{name}");
        assert_eq!(pr.output.std_dev.to_bits(), r.std_dev.to_bits(), "{name}");
    }
}

#[test]
fn a_bad_std_dev_and_a_bad_input_are_errors() {
    for (name, _, u, prop) in all() {
        assert!(Measured::new(1.0_f64, -1.0).is_err());
        assert!(Measured::new(1.0_f64, f64::NAN).is_err());
        let e = prop(X, [f64::INFINITY, 0.0, 0.0], None);
        assert!(matches!(e, Err(UncertainError::BadStdDev { .. })), "{name}");
        let e = u(
            Measured::exact(-1.0),
            Measured::exact(10.0),
            Measured::exact(0.0),
        );
        assert!(matches!(e, Err(UncertainError::Plain(_))), "{name}");
    }
}

#[test]
fn near_limit_names_sa_and_p() {
    for (name, _, u, _) in all() {
        let r = u(
            Measured::new(0.01, 0.01).unwrap(),
            Measured::exact(10.0),
            Measured::exact(1000.0),
        )
        .unwrap();
        let w = r.warning.unwrap_or_else(|| panic!("{name}: no warning"));
        assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "sa"), "{name}");
        let r = u(
            Measured::exact(35.0),
            Measured::exact(10.0),
            Measured::new(1.0, 1.0).unwrap(),
        )
        .unwrap();
        let w = r.warning.unwrap_or_else(|| panic!("{name}: no warning"));
        assert_eq!(w.input, "p", "{name}");
        // a temperature has no range
        let r = u(
            Measured::exact(35.0),
            Measured::new(-5.0, 10.0).unwrap(),
            Measured::exact(1000.0),
        )
        .unwrap();
        assert!(r.warning.is_none(), "{name}");
    }
}

#[test]
fn sa_zero_with_an_uncertain_sa_is_an_error_and_an_exact_sa_is_not() {
    for (name, plain, u, prop) in all() {
        if plain(0.0, 10.0, 1000.0).is_err() {
            continue; // the plain call refuses sa = 0
        }
        let e = u(
            Measured::new(0.0, 0.01).unwrap(),
            Measured::exact(10.0),
            Measured::exact(1000.0),
        );
        assert!(matches!(e, Err(UncertainError::Unavailable(_))), "{name}");
        let ok = u(
            Measured::exact(0.0),
            Measured::new(10.0, 0.01).unwrap(),
            Measured::exact(1000.0),
        )
        .unwrap();
        assert!(ok.std_dev.is_finite() && ok.std_dev > 0.0, "{name}");
        // the gradient promises every partial, so it is an error at sa = 0
        let e = prop([0.0, 10.0, 1000.0], [0.0; 3], None);
        assert!(matches!(e, Err(UncertainError::Unavailable(_))), "{name}");
    }
}

#[test]
fn the_f32_form_rounds_the_f64_result_once() {
    let r = rho_t_u(
        Measured::new(35.0_f32, 0.01).unwrap(),
        Measured::exact(10.0),
        Measured::exact(1000.0),
    )
    .unwrap();
    let d = rho_t_u(
        Measured::new(35.0_f64, 0.01).unwrap(),
        Measured::exact(10.0),
        Measured::exact(1000.0),
    )
    .unwrap();
    assert_eq!(
        r.value.to_bits(),
        rho_t(35.0_f32, 10.0, 1000.0).unwrap().to_bits()
    );
    assert!((f64::from(r.std_dev) - d.std_dev).abs() <= 1e-6 * d.std_dev);
}

// A fixed-seed Monte Carlo standard deviation: `SplitMix64` and a normal deviate by Box-Muller.
fn monte_carlo(plain: Plain, x: [f64; 3], u: [f64; 3], rho: f64) -> f64 {
    let mut state = 20_261_223_u64;
    let mut next = || {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        f64::from(u32::try_from((z ^ (z >> 31)) >> 32).unwrap_or(0)) / 4_294_967_296.0
    };
    let mut normal = || {
        let (a, b) = (next().max(1e-300), next());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    };
    let n = 4000;
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let (z0, z1, z2) = (normal(), normal(), normal());
        // input 1 is correlated with input 0 by `rho`
        let c1 = rho * z0 + (1.0 - rho * rho).sqrt() * z1;
        let y = plain(x[0] + u[0] * z0, x[1] + u[1] * c1, x[2] + u[2] * z2).unwrap();
        s += y;
        s2 += y * y;
    }
    let m = s / f64::from(n);
    ((s2 / f64::from(n) - m * m).max(0.0)).sqrt()
}

#[test]
fn the_std_dev_agrees_with_a_fixed_seed_monte_carlo_run() {
    let (x, u) = (X, [0.5, 1.0, 200.0]);
    for (name, rho) in [
        ("rho_t", 0.8),
        ("cp_t", 0.0),
        ("sound_speed_t", 0.0),
        ("enthalpy_t", -0.6),
        ("kappa_t", 0.0),
    ] {
        let (_, plain, _, prop) = all().into_iter().find(|c| c.0 == name).unwrap();
        let r = [[1.0, rho, 0.0], [rho, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let g = prop(x, u, Some(&r)).unwrap();
        let mc = monte_carlo(plain, x, u, rho);
        assert!(
            (g.output.std_dev - mc).abs() <= 0.1 * mc,
            "{name}: {} against {mc}",
            g.output.std_dev
        );
    }
}
