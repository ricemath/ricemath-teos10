//! Fixed-seed laws of each calculating module, 2000 states per law.

use ricemath_teos10::{
    self as teos, chemical, conservative, ct_props, density, energy, frazil, freezing,
    freezing_air, geostrophy, ice, potential, salinity, stability,
};

const CASES: u32 = 2000;

/// Xorshift64, independently seeded by each law.
struct Random(u64);

impl Random {
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Includes the seed, index and input in every failed law.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for case in 0..CASES {
        let input = limits.map(|(low, high)| random.number(low, high));
        let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| check(input)));
        assert!(result.is_ok(), "seed {seed}, case {case}, input {input:?}");
    }
}

/// PLAN C9: k eps scale, with k=32 for composite properties and roots.
/// Each law supplies the magnitudes of its terms; zero identities use explicit unit scale.
fn close(what: &str, got: f64, want: f64, scale: f64) {
    let bound = 32.0 * f64::EPSILON * scale.max(f64::MIN_POSITIVE);
    assert!(
        (got - want).abs() <= bound,
        "{what}: {got:e}, want {want:e}, bound {bound:e}"
    );
}

#[test]
fn gibbs_and_density_identity() {
    law(
        13,
        [(1.0, 40.0), (1.0, 30.0), (0.0, 5000.0)],
        |[s, t, p]| {
            let v = teos::gibbs(0, 0, 1, s, t, p).unwrap();
            close("g_p = v", v, density::specvol_t(s, t, p).unwrap(), v);
            close("rho v", density::rho_t(s, t, p).unwrap() * v, 1.0, 1.0);
            assert!(teos::gibbs(0, 2, 0, s, t, p).unwrap() < 0.0);
        },
    );
}

#[test]
fn energy_legendre_identity() {
    law(
        19,
        [(1.0, 40.0), (1.0, 30.0), (0.0, 5000.0)],
        |[s, t, p]| {
            let g = teos::gibbs(0, 0, 0, s, t, p).unwrap();
            let ts = (teos::constants::T0 + t) * energy::entropy_t(s, t, p).unwrap();
            close(
                "h = g + Ts",
                energy::enthalpy_t(s, t, p).unwrap(),
                g + ts,
                g.abs() + ts.abs(),
            );
            assert!(energy::cp_t(s, t, p).unwrap() > 0.0);
        },
    );
}

#[test]
fn potential_temperature_reference_identity() {
    law(
        23,
        [(1.0, 40.0), (1.0, 30.0), (0.0, 5000.0)],
        |[s, t, p]| {
            close(
                "pt at p",
                potential::pt_from_t(s, t, p, p).unwrap(),
                t,
                t.abs(),
            );
        },
    );
}

#[test]
fn conservative_temperature_round_trip() {
    law(29, [(1.0, 40.0), (1.0, 30.0)], |[s, t]| {
        let ct = conservative::ct_from_pt(s, t).unwrap();
        close(
            "pt from CT",
            conservative::pt_from_ct(s, ct).unwrap(),
            t,
            t.abs(),
        );
    });
}

#[test]
fn ct_density_volume_identity() {
    law(
        31,
        [(1.0, 40.0), (1.0, 30.0), (0.0, 5000.0)],
        |[s, c, p]| {
            close(
                "rho v",
                ct_props::rho(s, c, p).unwrap() * ct_props::specvol(s, c, p).unwrap(),
                1.0,
                1.0,
            );
        },
    );
}

#[test]
fn salinity_round_trip() {
    law(37, [(1.0, 40.0), (-0.1, 0.1)], |[s, anomaly]| {
        let sa = salinity::sa_from_sp(s, anomaly).unwrap();
        close(
            "SP from SA",
            salinity::sp_from_sa(sa, anomaly).unwrap(),
            s,
            s.abs(),
        );
        close(
            "SP from SR",
            salinity::sp_from_sr(salinity::sr_from_sp(s).unwrap()).unwrap(),
            s,
            s.abs(),
        );
    });
}

#[test]
fn chemical_dilution_identity() {
    law(
        41,
        [(1.0, 40.0), (1.0, 30.0), (0.0, 5000.0)],
        |[s, t, p]| {
            let want = s * teos::gibbs(2, 0, 0, s, t, p).unwrap();
            close(
                "SA g_ss",
                chemical::dilution_coefficient_t(s, t, p).unwrap(),
                want,
                want.abs(),
            );
        },
    );
}

#[test]
fn ice_density_volume_identity() {
    law(43, [(-30.0, -1.0), (0.0, 5000.0)], |[t, p]| {
        close(
            "ice rho v",
            ice::rho_ice(t, p).unwrap() * ice::specvol_ice(t, p).unwrap(),
            1.0,
            1.0,
        );
        close(
            "ice entropy",
            ice::entropy_ice(t, p).unwrap(),
            -ice::gibbs_ice(1, 0, t, p).unwrap(),
            ice::entropy_ice(t, p).unwrap().abs(),
        );
    });
}

#[test]
fn freezing_temperature_order() {
    law(47, [(1.0, 35.0), (0.0, 4000.0)], |[s, p]| {
        let t = freezing::t_freezing(s, p).unwrap();
        assert!(freezing::t_freezing(s + 1.0, p).unwrap() < t);
        assert!(freezing::t_freezing(s, p + 100.0).unwrap() < t);
    });
}

#[test]
fn air_freezing_identity() {
    law(53, [(1.0, 35.0), (0.0, 4000.0)], |[s, p]| {
        let t = freezing::t_freezing(s, p).unwrap();
        close(
            "air-free",
            freezing_air::t_freezing_air(s, p, 0.0).unwrap(),
            t,
            t.abs(),
        );
        assert!(freezing_air::t_freezing_air(s, p, 1.0).unwrap() < t);
    });
}

#[test]
fn stability_gravity_scale() {
    law(59, [(30.0, 35.0), (5.0, 20.0), (1.0, 10.0)], |[s, c, g]| {
        let a = stability::n_squared(s, c, 0.0, s + 0.1, c - 0.1, 100.0, g).unwrap();
        let b = stability::n_squared(s, c, 0.0, s + 0.1, c - 0.1, 100.0, 2.0 * g).unwrap();
        close("N2 gravity squared", b, 4.0 * a, a.abs());
    });
}

#[test]
fn geostrophy_hemisphere_symmetry() {
    law(
        61,
        [(1.0, 85.0), (100.0, 10000.0), (-10.0, 10.0)],
        |[lat, d, stream]| {
            let a = geostrophy::coriolis(lat).unwrap();
            close(
                "coriolis odd",
                geostrophy::coriolis(-lat).unwrap(),
                -a,
                a.abs(),
            );
            let v = geostrophy::geostrophic_velocity(0.0, stream, d, lat).unwrap();
            close(
                "station exchange",
                geostrophy::geostrophic_velocity(stream, 0.0, d, lat).unwrap(),
                -v,
                v.abs(),
            );
        },
    );
}

#[test]
fn frazil_warm_water_identity() {
    law(
        67,
        [(1.0, 35.0), (5.0, 25.0), (0.0, 4000.0)],
        |[s, t, p]| {
            let h = energy::enthalpy_t(s, t, p).unwrap();
            let (sa, ct, fraction) = frazil::frazil_properties(s, h, p).unwrap();
            close("no ice", fraction, 0.0, 1.0);
            close("salinity conserved", sa, s, s.abs());
            // Enthalpy inversion is conditioned by h/CP0 (spec ct_derivs.yaml).
            close(
                "enthalpy conserved",
                ct_props::enthalpy(sa, ct, p).unwrap(),
                h,
                h.abs() + teos::constants::CP0 * t.abs(),
            );
        },
    );
}

#[test]
fn bulk_table_inverse_and_batch_identity() {
    law(71, [(1.0, 40.0)], |[sp]| {
        let id = teos::bulk::function_id("sr_from_sp").unwrap();
        assert_eq!(teos::bulk::function_info(id).unwrap().name, "sr_from_sp");
        let mut out = [Ok(0.0)];
        teos::batch::sr_from_sp_batch(&[sp], &mut out).unwrap();
        close(
            "batch plain bits",
            out[0].unwrap(),
            salinity::sr_from_sp(sp).unwrap(),
            sp,
        );
    });
}

#[test]
fn float_absolute_value_symmetry() {
    law(73, [(-1.0e100, 1.0e100)], |[x]| {
        let a = <f64 as teos::Float>::abs(x);
        let b = <f64 as teos::Float>::abs(-x);
        assert_eq!(a.to_bits(), b.to_bits());
    });
}

#[test]
fn uncertainty_zero_and_scale_laws() {
    law(79, [(1.0, 40.0), (0.001, 0.1)], |[sp, deviation]| {
        let exact = teos::uncertain::Measured::new(sp, 0.0).unwrap();
        let result = salinity::sr_from_sp_u(exact).unwrap();
        assert_eq!(
            result.value.to_bits(),
            salinity::sr_from_sp(sp).unwrap().to_bits()
        );
        close("exact input deviation", result.std_dev, 0.0, 1.0);
        let a =
            salinity::sr_from_sp_u(teos::uncertain::Measured::new(sp, deviation).unwrap()).unwrap();
        let b =
            salinity::sr_from_sp_u(teos::uncertain::Measured::new(sp, 2.0 * deviation).unwrap())
                .unwrap();
        close(
            "linear deviation scaling",
            b.std_dev,
            2.0 * a.std_dev,
            b.std_dev,
        );
    });
}
