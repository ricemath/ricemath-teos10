//! Part 6 of the uncertain forms: inverse freezing functions, frazil, freezing with air,
//! geostrophy and stability. Each gradient is checked against a central difference of the plain
//! function (a test-only route), the value bits against the plain result, the all-exact and the
//! bad-input cases, the warnings, the seam of the frazil functions and a fixed-seed Monte Carlo run.

use ricemath_teos10::Error;
use ricemath_teos10::frazil as fz;
use ricemath_teos10::freezing as fr;
use ricemath_teos10::freezing_air as fa;
use ricemath_teos10::geostrophy as geo;
use ricemath_teos10::stability as st;
use ricemath_teos10::uncertain::{Measured, UncertainError, WarningKind};

type Plain<const N: usize> = dyn Fn([f64; N]) -> Result<f64, Error>;

fn central<const N: usize>(plain: &Plain<N>, x: [f64; N], i: usize, h: f64) -> f64 {
    let (mut a, mut b) = (x, x);
    a[i] += h;
    b[i] -= h;
    (plain(a).unwrap() - plain(b).unwrap()) / (2.0 * h)
}

fn check<const N: usize>(name: &str, plain: &Plain<N>, x: [f64; N], steps: [f64; N], g: [f64; N]) {
    for i in 0..N {
        let fd = central(plain, x, i, steps[i]);
        let tol = 1e-4 * (fd.abs() + g[i].abs()) + 1e-10;
        assert!(
            (fd - g[i]).abs() <= tol,
            "{name} input {i}: gradient {} difference {fd}",
            g[i]
        );
    }
}

#[test]
fn part6_uncertain_checks() {
    {
        let ct = fr::ct_freezing(20.0_f64, 500.0).unwrap() - 0.05;
        let g = fr::sa_freezing_from_ct_propagate([ct, 500.0], [0.01, 0.0], None).unwrap();
        check(
            "sa_freezing_from_ct",
            &|v| fr::sa_freezing_from_ct(v[0], v[1]),
            [ct, 500.0],
            [1e-4, 1.0],
            g.gradient,
        );
        let ct = fr::ct_freezing(20.0_f64, 500.0).unwrap();
        let g = fr::pressure_freezing_ct_propagate([20.0, ct], [0.0, 0.01], None).unwrap();
        check(
            "pressure_freezing_ct",
            &|v| fr::pressure_freezing_ct(v[0], v[1]),
            [20.0, ct],
            [1e-3, 1e-4],
            g.gradient,
        );
        let g = fr::pot_enthalpy_ice_freezing_propagate([35.0, 500.0], [0.01, 0.0], None).unwrap();
        check(
            "pot_enthalpy_ice_freezing",
            &|v| fr::pot_enthalpy_ice_freezing(v[0], v[1]),
            [35.0, 500.0],
            [1e-3, 1.0],
            g.gradient,
        );
    }

    {
        let x = [35.0, 500.0, 0.5];
        let s = [1e-3, 1.0, 1e-3];
        let g = fa::t_freezing_air_propagate(x, [0.01, 0.0, 0.1], None).unwrap();
        check(
            "t_freezing_air",
            &|v| fa::t_freezing_air(v[0], v[1], v[2]),
            x,
            s,
            g.gradient,
        );
        let g = fa::ct_freezing_air_propagate(x, [0.01, 0.0, 0.1], None).unwrap();
        check(
            "ct_freezing_air",
            &|v| fa::ct_freezing_air(v[0], v[1], v[2]),
            x,
            s,
            g.gradient,
        );
        let g = geo::coriolis_propagate([45.0], [0.1], None).unwrap();
        check(
            "coriolis",
            &|v| geo::coriolis(v[0]),
            [45.0],
            [1e-3],
            g.gradient,
        );
        let x = [10.0, 12.0, 1000.0, 45.0];
        let g = geo::geostrophic_velocity_propagate(x, [0.0, 0.1, 0.0, 0.1], None).unwrap();
        check(
            "geostrophic_velocity",
            &|v| geo::geostrophic_velocity(v[0], v[1], v[2], v[3]),
            x,
            [1e-3, 1e-3, 1.0, 1e-3],
            g.gradient,
        );
    }

    {
        let x = [34.5, 10.0, 100.0, 34.7, 9.0, 200.0];
        let s = [1e-4, 1e-4, 1e-2, 1e-4, 1e-4, 1e-2];
        let u = [0.01, 0.0, 0.0, 0.01, 0.0, 0.0];
        let g = st::turner_angle_propagate(x, u, None).unwrap();
        check(
            "turner_angle",
            &|v| st::turner_angle(v[0], v[1], v[2], v[3], v[4], v[5]),
            x,
            s,
            g.gradient,
        );
        let g = st::stability_ratio_propagate(x, u, None).unwrap();
        check(
            "stability_ratio",
            &|v| st::stability_ratio(v[0], v[1], v[2], v[3], v[4], v[5]),
            x,
            s,
            g.gradient,
        );
        let x7 = [34.5, 10.0, 100.0, 34.7, 9.0, 200.0, 9.81];
        let g = st::n_squared_propagate(x7, [0.01, 0.0, 0.0, 0.01, 0.0, 0.0, 0.0], None).unwrap();
        check(
            "n_squared",
            &|v| st::n_squared(v[0], v[1], v[2], v[3], v[4], v[5], v[6]),
            x7,
            [1e-4, 1e-4, 1e-2, 1e-4, 1e-4, 1e-2, 1e-4],
            g.gradient,
        );
        let g = st::grav_propagate([45.0, -100.0], [0.1, 0.0], None).unwrap();
        check(
            "grav",
            &|v| st::grav(v[0], v[1]),
            [45.0, -100.0],
            [1e-3, 1.0],
            g.gradient,
        );
    }

    {
        let x = [35.0, 500.0, 0.1];
        let all = fz::frazil_ratios_adiabatic_propagate(x, [0.01, 0.0, 0.01], None).unwrap();
        let f = |k: usize| {
            move |v: [f64; 3]| {
                fz::frazil_ratios_adiabatic(v[0], v[1], v[2]).map(|t| [t.0, t.1, t.2][k])
            }
        };
        for (k, out) in all.iter().enumerate() {
            let g = out.as_ref().unwrap().gradient;
            let h = f(k);
            check("frazil_ratios_adiabatic", &h, x, [1e-3, 1.0, 1e-4], g);
        }
        for (name, h_bulk) in [("ice", -30000.0_f64), ("liquid", 10000.0)] {
            let x = [35.0, h_bulk, 100.0];
            let all = fz::frazil_properties_propagate(x, [0.01, 100.0, 0.0], None).unwrap();
            let allp =
                fz::frazil_properties_potential_propagate(x, [0.01, 100.0, 0.0], None).unwrap();
            for k in 0..3 {
                let g = all[k].as_ref().unwrap().gradient;
                check(
                    &format!("frazil_properties {name} {k}"),
                    &move |v| fz::frazil_properties(v[0], v[1], v[2]).map(|t| [t.0, t.1, t.2][k]),
                    x,
                    [1e-3, 1.0, 1.0],
                    g,
                );
                let g = allp[k].as_ref().unwrap().gradient;
                check(
                    &format!("frazil_properties_potential {name} {k}"),
                    &move |v| {
                        fz::frazil_properties_potential(v[0], v[1], v[2])
                            .map(|t| [t.0, t.1, t.2][k])
                    },
                    x,
                    [1e-3, 1.0, 1.0],
                    g,
                );
            }
        }
    }

    {
        let m = |v: f64| Measured::exact(v);
        let r = geo::coriolis_u(m(45.0)).unwrap();
        assert_eq!(
            r.value.to_bits(),
            geo::coriolis(45.0_f64).unwrap().to_bits()
        );
        assert_eq!(r.std_dev, 0.0);
        let r = st::grav_u(m(45.0), m(-100.0)).unwrap();
        assert_eq!(
            r.value.to_bits(),
            st::grav(45.0_f64, -100.0).unwrap().to_bits()
        );
        assert_eq!(r.std_dev, 0.0);
        let r = fa::t_freezing_air_u(m(35.0), m(500.0), m(0.5)).unwrap();
        assert_eq!(
            r.value.to_bits(),
            fa::t_freezing_air(35.0_f64, 500.0, 0.5).unwrap().to_bits()
        );
        assert_eq!(r.std_dev, 0.0);
        let all = fz::frazil_properties_u(m(35.0), m(-30000.0), m(0.0)).unwrap();
        let plain = fz::frazil_properties(35.0_f64, -30000.0, 0.0).unwrap();
        assert_eq!(all[2].unwrap().value.to_bits(), plain.2.to_bits());
        assert_eq!(all[2].unwrap().std_dev, 0.0);
        let r = geo::coriolis_u(Measured::new(45.0_f32, 0.1).unwrap()).unwrap();
        assert_eq!(
            r.value.to_bits(),
            geo::coriolis(45.0_f32).unwrap().to_bits()
        );
    }

    {
        let e = geo::coriolis_propagate([45.0], [-1.0], None).unwrap_err();
        assert!(matches!(e, UncertainError::BadStdDev { .. }));
        let bad = [[1.0, 0.5], [0.4, 1.0]];
        let e = fr::pot_enthalpy_ice_freezing_propagate([35.0, 500.0], [0.01, 1.0], Some(&bad))
            .unwrap_err();
        assert!(matches!(e, UncertainError::BadCorrelation { .. }));

        {
            let r = geo::coriolis_u(Measured::new(89.9_f64, 0.1).unwrap()).unwrap();
            let w = r.warning.unwrap();
            assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "lat"));
            let r =
                st::grav_u(Measured::exact(45.0_f64), Measured::new(-0.1, 0.1).unwrap()).unwrap();
            assert_eq!(r.warning.unwrap().input, "z");
            let r = fa::t_freezing_air_u(
                Measured::exact(35.0_f64),
                Measured::exact(500.0),
                Measured::new(0.95, 0.05).unwrap(),
            )
            .unwrap();
            assert_eq!(r.warning.unwrap().input, "saturation_fraction");
            let r = fa::t_freezing_air_u(
                Measured::exact(35.0_f64),
                Measured::exact(500.0),
                Measured::new(0.01, 0.01).unwrap(),
            )
            .unwrap();
            assert_eq!(r.warning.unwrap().input, "saturation_fraction");
            let r = fz::frazil_ratios_adiabatic_u(
                Measured::exact(35.0_f64),
                Measured::exact(500.0),
                Measured::new(0.95, 0.03).unwrap(),
            )
            .unwrap();
            assert_eq!(r[0].unwrap().warning.unwrap().input, "w_ih");
        }
        {
            let limit = fr::ct_freezing(0.0_f64, 500.0).unwrap();
            let r = fr::sa_freezing_from_ct_u(
                Measured::new(limit - 0.01, 0.01).unwrap(),
                Measured::exact(500.0),
            )
            .unwrap();
            assert_eq!(r.warning.unwrap().input, "ct");
            assert!(r.std_dev > 0.0);
            let far = fr::sa_freezing_from_ct_u(
                Measured::new(limit - 5.0, 0.01).unwrap(),
                Measured::exact(500.0),
            )
            .unwrap();
            assert!(far.warning.is_none());
        }
    }

    {
        let hf = ricemath_teos10::ct_props::enthalpy(
            35.0_f64,
            fr::ct_freezing(35.0_f64, 0.0).unwrap(),
            0.0,
        )
        .unwrap();
        for h in [hf - 50.0, hf + 50.0] {
            let all = fz::frazil_properties_u(
                Measured::new(35.0_f64, 0.01).unwrap(),
                Measured::new(h, 100.0).unwrap(),
                Measured::exact(0.0),
            )
            .unwrap();
            for out in all {
                let o = out.unwrap();
                assert_eq!(o.warning.unwrap().input, "h_bulk");
                assert!(o.std_dev.is_finite());
            }
        }
        let far = fz::frazil_properties_u(
            Measured::new(35.0_f64, 0.01).unwrap(),
            Measured::new(hf + 5000.0, 100.0).unwrap(),
            Measured::exact(0.0),
        )
        .unwrap();
        assert!(far[1].unwrap().warning.is_none());

        {
            let r = st::turner_angle_u(
                Measured::new(35.0_f64, 0.01).unwrap(),
                Measured::exact(10.0),
                Measured::exact(100.0),
                Measured::exact(35.0),
                Measured::exact(10.0),
                Measured::exact(200.0),
            );
            // both differences are 0 here: the plain call gives a value, the uncertain call refuses a +/-
            assert!(matches!(r, Err(UncertainError::Unavailable(_))), "{r:?}");
            let r = st::turner_angle_u(
                Measured::exact(35.0_f64),
                Measured::exact(10.0),
                Measured::exact(100.0),
                Measured::exact(35.0),
                Measured::exact(10.0),
                Measured::exact(200.0),
            )
            .unwrap();
            assert_eq!(r.std_dev, 0.0);
        }
    }

    /// A fixed-seed Monte Carlo standard deviation: `SplitMix64` and a normal deviate by Box-Muller.
    fn monte_carlo(
        plain: &dyn Fn([f64; 3]) -> Result<f64, Error>,
        x: [f64; 3],
        u: [f64; 3],
        rho: f64,
    ) -> f64 {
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
        let n = 800;
        let (mut s, mut s2) = (0.0, 0.0);
        for _ in 0..n {
            let (z0, z1, z2) = (normal(), normal(), normal());
            // input 1 is correlated with input 0 by `rho`
            let c1 = rho * z0 + (1.0 - rho * rho).sqrt() * z1;
            let y = plain([x[0] + u[0] * z0, x[1] + u[1] * c1, x[2] + u[2] * z2]).unwrap();
            s += y;
            s2 += y * y;
        }
        let m = s / f64::from(n);
        ((s2 / f64::from(n) - m * m).max(0.0)).sqrt()
    }

    {
        // t_freezing_air with correlated sa and p
        let (x, u) = ([35.0, 500.0, 0.5], [0.5, 100.0, 0.1]);
        let rho = 0.8;
        let r = [[1.0, rho, 0.0], [rho, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let g = fa::t_freezing_air_propagate(x, u, Some(&r)).unwrap();
        let mc = monte_carlo(&|v| fa::t_freezing_air(v[0], v[1], v[2]), x, u, rho);
        assert!(
            (g.output.std_dev - mc).abs() <= 0.1 * mc,
            "{} {mc}",
            g.output.std_dev
        );
        // ct_freezing_air
        let g = fa::ct_freezing_air_propagate(x, u, None).unwrap();
        let mc = monte_carlo(&|v| fa::ct_freezing_air(v[0], v[1], v[2]), x, u, 0.0);
        assert!(
            (g.output.std_dev - mc).abs() <= 0.1 * mc,
            "{} {mc}",
            g.output.std_dev
        );
        // frazil ratio (output 1)
        let (x, u) = ([35.0, 500.0, 0.1], [0.5, 100.0, 0.02]);
        let g = fz::frazil_ratios_adiabatic_propagate(x, u, None).unwrap();
        let mc = monte_carlo(
            &|v| fz::frazil_ratios_adiabatic(v[0], v[1], v[2]).map(|t| t.1),
            x,
            u,
            0.0,
        );
        let sd = g[1].as_ref().unwrap().output.std_dev;
        assert!((sd - mc).abs() <= 0.1 * mc, "{sd} {mc}");
        // frazil properties, w_ih output at the ice side
        let (x, u) = ([35.0, -30000.0, 500.0], [0.5, 500.0, 50.0]);
        let g = fz::frazil_properties_propagate(x, u, None).unwrap();
        let mc = monte_carlo(
            &|v| fz::frazil_properties(v[0], v[1], v[2]).map(|t| t.2),
            x,
            u,
            0.0,
        );
        let sd = g[2].as_ref().unwrap().output.std_dev;
        assert!((sd - mc).abs() <= 0.1 * mc, "{sd} {mc}");
        // geostrophic velocity
        let (x, u) = ([12.0, 10.0, 1000.0], [0.5, 0.5, 100.0]);
        let g = geo::geostrophic_velocity_propagate(
            [x[1], x[0], x[2], 45.0],
            [u[1], u[0], u[2], 0.0],
            None,
        )
        .unwrap();
        let mc = monte_carlo(
            &|v| geo::geostrophic_velocity(v[1], v[0], v[2], 45.0),
            x,
            u,
            0.0,
        );
        assert!(
            (g.output.std_dev - mc).abs() <= 0.1 * mc,
            "{} {mc}",
            g.output.std_dev
        );
    }
}
