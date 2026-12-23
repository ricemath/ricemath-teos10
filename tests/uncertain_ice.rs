//! Tests of the `_u` and `_propagate` forms of the ice functions (part 2 of the uncertain forms).
//! `tests/uncertain.rs` replays `tests/data/uncertain_reference.tsv`.

use ricemath_teos10::ice::*;
use ricemath_teos10::uncertain::{Measured, Propagated, Uncertain, UncertainError, WarningKind};

type Plain = fn(f64, f64) -> Result<f64, ricemath_teos10::Error>;
type U = fn(Measured<f64>, Measured<f64>) -> Result<Uncertain<f64>, UncertainError>;
type Prop =
    fn([f64; 2], [f64; 2], Option<&[[f64; 2]; 2]>) -> Result<Propagated<f64, 2>, UncertainError>;

fn table() -> Vec<(&'static str, Plain, U, Prop)> {
    vec![
        ("rho_ice", rho_ice, rho_ice_u, rho_ice_propagate),
        (
            "entropy_ice",
            entropy_ice,
            entropy_ice_u,
            entropy_ice_propagate,
        ),
        (
            "enthalpy_ice",
            enthalpy_ice,
            enthalpy_ice_u,
            enthalpy_ice_propagate,
        ),
        (
            "internal_energy_ice",
            internal_energy_ice,
            internal_energy_ice_u,
            internal_energy_ice_propagate,
        ),
        ("cp_ice", cp_ice, cp_ice_u, cp_ice_propagate),
        (
            "specvol_ice",
            specvol_ice,
            specvol_ice_u,
            specvol_ice_propagate,
        ),
        (
            "alpha_wrt_t_ice",
            alpha_wrt_t_ice,
            alpha_wrt_t_ice_u,
            alpha_wrt_t_ice_propagate,
        ),
        (
            "kappa_t_ice",
            kappa_t_ice,
            kappa_t_ice_u,
            kappa_t_ice_propagate,
        ),
        ("kappa_ice", kappa_ice, kappa_ice_u, kappa_ice_propagate),
        (
            "sound_speed_ice",
            sound_speed_ice,
            sound_speed_ice_u,
            sound_speed_ice_propagate,
        ),
        (
            "adiabatic_lapse_rate_ice",
            adiabatic_lapse_rate_ice,
            adiabatic_lapse_rate_ice_u,
            adiabatic_lapse_rate_ice_propagate,
        ),
        (
            "pressure_coefficient_ice",
            pressure_coefficient_ice,
            pressure_coefficient_ice_u,
            pressure_coefficient_ice_propagate,
        ),
        (
            "helmholtz_energy_ice",
            helmholtz_energy_ice,
            helmholtz_energy_ice_u,
            helmholtz_energy_ice_propagate,
        ),
        (
            "chem_potential_water_ice",
            chem_potential_water_ice,
            chem_potential_water_ice_u,
            chem_potential_water_ice_propagate,
        ),
    ]
}

fn m(v: f64, u: f64) -> Measured<f64> {
    Measured::new(v, u).unwrap()
}

#[test]
fn value_has_the_bits_of_the_plain_result_and_exact_inputs_give_zero() {
    for (name, plain, u, _) in table() {
        let r = u(m(-10.0, 0.1), m(1000.0, 5.0)).unwrap();
        assert_eq!(
            r.value.to_bits(),
            plain(-10.0, 1000.0).unwrap().to_bits(),
            "{name}"
        );
        assert!(r.std_dev > 0.0 && r.warning.is_none(), "{name}");
        let e = u(Measured::exact(-10.0), Measured::exact(1000.0)).unwrap();
        assert_eq!(e.std_dev.to_bits(), 0, "{name}");
        assert!(
            u(Measured::exact(f64::NAN), Measured::exact(0.0)).is_err(),
            "{name}"
        );
    }
    let r = pt_from_t_ice_u(m(-10.0, 0.1), m(1000.0, 5.0), m(10.0, 1.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        pt_from_t_ice(-10.0_f64, 1000.0, 10.0).unwrap().to_bits()
    );
    let r = pt0_from_t_ice_u(m(-10.0, 0.1), m(1000.0, 5.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        pt0_from_t_ice(-10.0_f64, 1000.0).unwrap().to_bits()
    );
}

#[test]
fn propagate_agrees_with_u_and_holds_the_gradient_of_an_exact_input() {
    for (name, _, u, prop) in table() {
        let a = u(m(-10.0, 0.1), m(1000.0, 0.0)).unwrap();
        let b = prop([-10.0, 1000.0], [0.1, 0.0], None).unwrap();
        assert_eq!(a.std_dev.to_bits(), b.output.std_dev.to_bits(), "{name}");
        assert!(b.gradient[1] != 0.0, "{name}");
    }
}

/// A fixed-seed generator (xorshift) and a normal deviate by Box-Muller.
struct Rng(u64);
impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let hi = f64::from(u32::try_from(self.0 >> 43).unwrap());
        let lo = f64::from(u32::try_from((self.0 >> 11) & 0xFFFF_FFFF).unwrap());
        (hi * 4_294_967_296.0 + lo + 0.5) / 9_007_199_254_740_992.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.uniform(), self.uniform());
        (-2.0 * a.ln()).sqrt() * (core::f64::consts::TAU * b).cos()
    }
}

#[test]
fn monte_carlo_agrees_for_five_functions_one_with_correlated_inputs() {
    let r = 0.8;
    for (name, plain, _, prop) in table() {
        if ![
            "rho_ice",
            "cp_ice",
            "kappa_ice",
            "sound_speed_ice",
            "enthalpy_ice",
        ]
        .contains(&name)
        {
            continue;
        }
        let correlated = name == "enthalpy_ice";
        let corr = [[1.0, r], [r, 1.0]];
        let (t0, p0, ut, up) = (-10.0, 3000.0, 0.5, 400.0);
        let s = prop([t0, p0], [ut, up], correlated.then_some(&corr))
            .unwrap()
            .output
            .std_dev;
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        let n = 20000;
        let (mut sum, mut sq) = (0.0, 0.0);
        for _ in 0..n {
            let (z1, z2) = (rng.normal(), rng.normal());
            let z2 = if correlated {
                r * z1 + (1.0 - r * r).sqrt() * z2
            } else {
                z2
            };
            let y = plain(t0 + ut * z1, p0 + up * z2).unwrap();
            sum += y;
            sq += y * y;
        }
        let mean = sum / f64::from(n);
        let mc = ((sq / f64::from(n) - mean * mean) * f64::from(n) / f64::from(n - 1)).sqrt();
        assert!((s - mc).abs() <= 0.03 * mc, "{name}: {s} against {mc}");
    }
}

#[test]
fn near_limit_names_p_and_p_ref_and_a_negative_nominal_value_is_an_error() {
    for (name, _, u, _) in table() {
        let w = u(m(-10.0, 0.1), m(5.0, 10.0)).unwrap();
        let w = w.warning.expect(name);
        assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "p"));
        assert!(u(m(-10.0, 0.1), m(-1.0, 0.0)).is_err(), "{name}");
    }
    let w = pt_from_t_ice_u(m(-10.0, 0.1), m(1000.0, 1.0), m(1.0, 1.0)).unwrap();
    assert_eq!(w.warning.unwrap().input, "p_ref");
    let w = pt0_from_t_ice_u(m(-10.0, 0.1), m(1.0, 1.0)).unwrap();
    assert_eq!(w.warning.unwrap().input, "p");
}

#[test]
fn bad_std_dev_and_bad_correlation_are_refused() {
    assert!(Measured::new(1.0_f64, -1.0).is_err());
    let e = rho_ice_propagate([-10.0, 1000.0], [f64::NAN, 0.0], None).unwrap_err();
    assert!(matches!(e, UncertainError::BadStdDev { input: "t" }));
    for bad in [
        [[1.0, 0.5], [0.4, 1.0]],
        [[2.0, 0.0], [0.0, 1.0]],
        [[1.0, 2.0], [2.0, 1.0]],
    ] {
        let e = rho_ice_propagate([-10.0, 1000.0], [0.1, 1.0], Some(&bad)).unwrap_err();
        assert!(matches!(e, UncertainError::BadCorrelation { .. }));
    }
}

#[test]
fn root_functions_follow_a_finite_difference_of_the_plain_solve() {
    let h = 1e-4;
    let g = pt_from_t_ice_propagate([-10.0, 1000.0, 200.0], [0.1, 1.0, 1.0], None)
        .unwrap()
        .gradient;
    let f = |t: f64, p: f64, r: f64| pt_from_t_ice(t, p, r).unwrap();
    let fd = [
        (f(-10.0 + h, 1000.0, 200.0) - f(-10.0 - h, 1000.0, 200.0)) / (2.0 * h),
        (f(-10.0, 1000.0 + 100.0 * h, 200.0) - f(-10.0, 1000.0 - 100.0 * h, 200.0)) / (200.0 * h),
        (f(-10.0, 1000.0, 200.0 + 100.0 * h) - f(-10.0, 1000.0, 200.0 - 100.0 * h)) / (200.0 * h),
    ];
    for (a, b) in g.iter().zip(fd) {
        assert!((a - b).abs() <= 1e-6 * (1.0 + b.abs()), "{a} against {b}");
    }
}
