//! CT and pt derivatives: independent oracle rows and inverse properties.
use ricemath_teos10::conservative::{
    ct_first_derivatives, ct_first_derivatives_wrt_t, ct_from_enthalpy, pt_first_derivatives,
};
use ricemath_teos10::ct_props::enthalpy;
use ricemath_teos10::{Error, Float};

fn evaluate<T: Float>(name: &str, sa: T, a: T, p: T) -> Result<Vec<T>, Error> {
    match name {
        "ct_first_derivatives" => ct_first_derivatives(sa, a).map(Vec::from),
        "ct_first_derivatives_wrt_t" => ct_first_derivatives_wrt_t(sa, a, p).map(Vec::from),
        "pt_first_derivatives" => pt_first_derivatives(sa, a).map(Vec::from),
        "ct_from_enthalpy" => ct_from_enthalpy(sa, a, p).map(|v| vec![v]),
        _ => panic!("unknown function {name}"),
    }
}
fn number(s: &str) -> f64 {
    s.parse().unwrap()
}
fn replay<T: Float>(text: &str) {
    let mut counts = [0; 4];
    let mut errors = [0; 4];
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let r: Vec<_> = line.split('\t').collect();
        let i = [
            "ct_first_derivatives",
            "ct_first_derivatives_wrt_t",
            "pt_first_derivatives",
            "ct_from_enthalpy",
        ]
        .iter()
        .position(|n| *n == r[0])
        .unwrap();
        let got = evaluate(
            r[0],
            T::from_f64(number(r[1])),
            T::from_f64(number(r[2])),
            T::from_f64(number(r[3])),
        );
        if let Some(want) = r[5].strip_prefix("InvalidInput:") {
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if name == want),
                "{line}: {got:?}"
            );
            errors[i] += 1;
        } else {
            let got = got.unwrap();
            let y = got[r[4].parse::<usize>().unwrap()].to_f64();
            let o = number(r[6]);
            let bound = number(r[8]) * T::EPSILON.to_f64() * number(r[7]);
            assert!((y - o).abs() <= bound, "O: {line}: {y:e}, bound {bound:e}");
            if r[9] != "-" {
                let x = number(r[9]);
                assert!((y - x).abs() <= bound + (x - o).abs(), "X: {line}: {y:e}");
            }
            counts[i] += 1;
        }
    }
    assert_eq!(counts, [32, 144, 32, 48]);
    assert_eq!(errors, [6, 9, 6, 9]);
}
#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/ct_derivs.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/ct_derivs_f32.tsv"));
}
#[test]
fn inverse_and_surface_properties() {
    for sa in [0.0, 10.0, 35.16504, 40.0] {
        for t in [-1.0, 5.0, 20.0, 30.0] {
            let ct = ricemath_teos10::ct_from_pt(sa, t).unwrap();
            let c = ct_first_derivatives(sa, t).unwrap();
            let q = pt_first_derivatives(sa, ct).unwrap();
            assert!((q[1] - 1.0 / c[1]).abs() <= 1e-12);
            assert!((q[0] + c[0] / c[1]).abs() <= 1e-12);
            let surface = ct_first_derivatives_wrt_t(sa, t, 0.0).unwrap();
            assert!((surface[1] - c[1]).abs() <= 1e-12);
            assert!((surface[0] - c[0]).abs() <= 1e-12);
            for p in [0.0, 1000.0, 5000.0] {
                let back = ct_from_enthalpy(sa, enthalpy(sa, ct, p).unwrap(), p).unwrap();
                assert!((back - ct).abs() <= 1e-9);
            }
        }
    }
}
