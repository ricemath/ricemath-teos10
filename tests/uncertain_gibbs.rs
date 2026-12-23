//! Tests of `gibbs_u` and `gibbs_propagate` (part 1 of the uncertain forms).

use ricemath_teos10::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_teos10::{gibbs, gibbs_propagate, gibbs_u};

fn m(v: f64, u: f64) -> Measured<f64> {
    Measured::new(v, u).unwrap()
}

#[test]
fn value_has_the_bits_of_the_plain_result() {
    for (ns, nt, np) in [(0, 0, 0), (0, 1, 0), (0, 0, 1), (1, 0, 0)] {
        let r = gibbs_u(ns, nt, np, m(35.0, 0.1), m(10.0, 0.2), m(1000.0, 5.0)).unwrap();
        let p = gibbs(ns, nt, np, 35.0_f64, 10.0, 1000.0).unwrap();
        assert_eq!(r.value.to_bits(), p.to_bits());
        assert!(r.std_dev > 0.0);
        assert!(r.warning.is_none());
    }
}

#[test]
fn exact_inputs_give_zero_std_dev() {
    let r = gibbs_u(
        0,
        0,
        1,
        Measured::exact(35.0_f64),
        Measured::exact(10.0_f64),
        Measured::exact(0.0_f64),
    )
    .unwrap();
    assert_eq!(r.std_dev.to_bits(), 0);
    // Also at order 2 and at sa = 0, where no slope is needed.
    let r = gibbs_u(
        0,
        1,
        1,
        Measured::exact(0.0_f64),
        Measured::exact(10.0_f64),
        Measured::exact(0.0_f64),
    )
    .unwrap();
    assert_eq!(r.std_dev.to_bits(), 0);
}

#[test]
fn gradient_agrees_with_a_central_difference() {
    let v = [35.0_f64, 10.0, 1000.0];
    let r = gibbs_propagate(0, 0, 0, v, [0.0; 3], None).unwrap();
    for k in 0..3 {
        let h = [1e-4, 1e-3, 1e-1][k];
        let mut a = v;
        let mut b = v;
        a[k] += h;
        b[k] -= h;
        let fd = (gibbs(0, 0, 0, a[0], a[1], a[2]).unwrap()
            - gibbs(0, 0, 0, b[0], b[1], b[2]).unwrap())
            / (2.0 * h);
        assert!(
            (fd - r.gradient[k]).abs() <= 1e-6 * r.gradient[k].abs().max(1e-3),
            "k={k} fd={fd} g={}",
            r.gradient[k]
        );
        assert!((fd - r.gradient[k]).abs() <= 1e-6 * r.gradient[k].abs().max(1e-3));
    }
    assert_eq!(r.output.std_dev, 0.0);
}

#[test]
fn variance_formula_with_correlation() {
    let v = [35.0_f64, 10.0, 1000.0];
    let u = [0.1, 0.2, 5.0];
    let r0 = gibbs_propagate(0, 0, 0, v, u, None).unwrap();
    let g: [f64; 3] = r0.gradient;
    let var0: f64 = (0..3).map(|i| (g[i] * u[i]).powi(2)).sum();
    assert!((r0.output.std_dev - var0.sqrt()).abs() <= 1e-12 * var0.sqrt());
    let c = [[1.0, 0.5, 0.0], [0.5, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let r1 = gibbs_propagate(0, 0, 0, v, u, Some(&c)).unwrap();
    let var1 = var0 + 2.0 * 0.5 * g[0] * g[1] * u[0] * u[1];
    assert!((r1.output.std_dev - var1.sqrt()).abs() <= 1e-12 * var1.sqrt());
}

#[test]
fn bad_correlation_is_refused() {
    let v = [35.0_f64, 10.0, 1000.0];
    let u = [0.1; 3];
    let asym = [[1.0, 0.5, 0.0], [0.4, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let diag = [[2.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let indef = [[1.0, 0.9, -0.9], [0.9, 1.0, 0.9], [-0.9, 0.9, 1.0]];
    for c in [asym, diag, indef] {
        assert!(matches!(
            gibbs_propagate(0, 0, 0, v, u, Some(&c)),
            Err(UncertainError::BadCorrelation { .. })
        ));
    }
}

#[test]
fn bad_std_dev_is_refused() {
    assert!(Measured::new(1.0_f64, -1.0).is_err());
    assert!(Measured::new(1.0_f64, f64::NAN).is_err());
    assert!(Measured::new(1.0_f64, f64::INFINITY).is_err());
    let e = gibbs_propagate(0, 0, 0, [35.0, 10.0, 0.0], [0.1, -1.0, 0.0], None).unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "t" });
    assert!(e.to_string().contains("`t`"));
}

#[test]
fn near_limit_warns_and_names_the_input() {
    let r = gibbs_u(0, 0, 0, m(35.0, 0.1), m(10.0, 0.1), m(5.0, 3.0)).unwrap();
    let w = r.warning.unwrap();
    assert_eq!(w.kind, WarningKind::NearLimit);
    assert_eq!(w.input, "p");
    let r = gibbs_u(0, 0, 0, m(0.1, 0.1), m(10.0, 0.1), m(5.0, 0.1)).unwrap();
    assert_eq!(r.warning.unwrap().input, "sa");
    assert!(r.to_string().contains("near_limit: sa"));
}

#[test]
fn no_slope_at_zero_salinity_and_order_two() {
    let e = gibbs_u(0, 0, 0, m(0.0, 0.1), m(10.0, 0.0), m(0.0, 0.0)).unwrap_err();
    assert!(matches!(e, UncertainError::Unavailable(_)));
    assert!(e.to_string().contains("sa"));
    // With sa exact the derivative of sa is not used.
    assert!(gibbs_u(0, 0, 0, Measured::exact(0.0_f64), m(10.0, 0.1), m(0.0, 0.0)).is_ok());
    // _propagate promises the full gradient.
    assert!(gibbs_propagate(0, 0, 0, [0.0, 10.0, 0.0], [0.0; 3], None).is_err());
    // Order 2 needs a third derivative.
    let e = gibbs_u(0, 1, 1, m(35.0, 0.1), m(10.0, 0.0), m(0.0, 0.0)).unwrap_err();
    assert!(matches!(e, UncertainError::Unavailable(_)));
}

#[test]
fn plain_errors_pass_through() {
    let e = gibbs_u(0, 0, 0, m(-1.0, 0.1), m(10.0, 0.0), m(0.0, 0.0)).unwrap_err();
    assert!(matches!(e, UncertainError::Plain(_)));
}

#[test]
fn f32_form_works() {
    let r = gibbs_u(
        0,
        0,
        1,
        Measured::new(35.0_f32, 0.1).unwrap(),
        Measured::exact(10.0_f32),
        Measured::exact(1000.0_f32),
    )
    .unwrap();
    assert_eq!(
        r.value.to_bits(),
        gibbs(0, 0, 1, 35.0_f32, 10.0, 1000.0).unwrap().to_bits()
    );
}
