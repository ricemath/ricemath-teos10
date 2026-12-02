//! Ice Ih: routes O and X from generated values, and thermodynamic properties (route P).
use ricemath_teos10::ice::{
    adiabatic_lapse_rate_ice, chem_potential_water_ice, helmholtz_energy_ice, kappa_ice,
    kappa_t_ice, pressure_coefficient_ice, pt_from_t_ice, pt0_from_t_ice, rho_ice, sound_speed_ice,
    t_from_pt0_ice,
};
use ricemath_teos10::{Error, Float};

const NAMES: [&str; 8] = [
    "kappa_ice",
    "sound_speed_ice",
    "adiabatic_lapse_rate_ice",
    "pressure_coefficient_ice",
    "helmholtz_energy_ice",
    "chem_potential_water_ice",
    "pt_from_t_ice",
    "t_from_pt0_ice",
];

fn call<T: Float>(name: &str, t: T, p: T, pr: T) -> Result<T, Error> {
    match name {
        "kappa_ice" => kappa_ice(t, p),
        "sound_speed_ice" => sound_speed_ice(t, p),
        "adiabatic_lapse_rate_ice" => adiabatic_lapse_rate_ice(t, p),
        "pressure_coefficient_ice" => pressure_coefficient_ice(t, p),
        "helmholtz_energy_ice" => helmholtz_energy_ice(t, p),
        "chem_potential_water_ice" => chem_potential_water_ice(t, p),
        "pt_from_t_ice" => pt_from_t_ice(t, p, pr),
        "t_from_pt0_ice" => t_from_pt0_ice(t, p),
        _ => panic!("unknown function {name}"),
    }
}

fn replay<T: Float>(text: &str) {
    let mut counts = [0; 8];
    let mut errors = [0; 8];
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 9, "{line}");
        let num = |i: usize| f[i].parse::<f64>().unwrap();
        let got = call(
            f[0],
            T::from_f64(num(1)),
            T::from_f64(num(2)),
            T::from_f64(num(3)),
        );
        let index = NAMES.iter().position(|n| *n == f[0]).unwrap();
        if f[4] == "-" {
            counts[index] += 1;
            let y = got.unwrap().to_f64();
            let (o, scale, k, x) = (num(5), num(6), num(7), num(8));
            let bound = k * T::EPSILON.to_f64() * scale;
            assert!((y - o).abs() <= bound, "O {line}: {y:e}");
            assert!((y - x).abs() <= bound + (x - o).abs(), "X {line}: {y:e}");
        } else {
            errors[index] += 1;
            let want = f[4].strip_prefix("InvalidInput:").unwrap();
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                "{line}: {got:?}"
            );
        }
    }
    assert_eq!(counts, [24, 24, 24, 24, 24, 24, 48, 24]);
    assert_eq!(errors, [5, 5, 5, 5, 5, 5, 8, 5]);
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/ice_props2.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/ice_props2_f32.tsv"));
}

#[test]
fn thermodynamic_identities_and_round_trips() {
    for t in [-40.0_f64, -30.0, -20.0, -10.0, -2.0, 0.0] {
        for p in [0.0, 1000.0, 5000.0, 10000.0] {
            let k = kappa_ice(t, p).unwrap();
            assert!(k > 0.0 && k < kappa_t_ice(t, p).unwrap());
            let c = sound_speed_ice(t, p).unwrap();
            let c2 = 1.0 / (rho_ice(t, p).unwrap() * k);
            assert!((c * c - c2).abs() <= 16.0 * f64::EPSILON * c2);
            assert_eq!(pt_from_t_ice(t, p, p).unwrap().to_bits(), t.to_bits());
            let pt = pt0_from_t_ice(t, p).unwrap();
            assert!((t_from_pt0_ice(pt, p).unwrap() - t).abs() < 2e-12);
            for name in NAMES {
                let a =
                    f64::from(call(name, f32::from_f64(t), f32::from_f64(p), 2000.0_f32).unwrap());
                let b = call(name, t, p, 2000.0).unwrap();
                assert!(
                    (a - b).abs() <= 1e-4 * b.abs() + 1e-4,
                    "{name} {t} {p}: {a} {b}"
                );
            }
        }
    }
}
