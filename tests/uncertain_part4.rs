//! Tests of the `_u` and `_propagate` forms of part 4: the `ct_props` functions, the CT
//! derivatives and `ct_from_enthalpy`. Each gradient is checked against a central difference of
//! the plain function; the values keep the bits of the plain call.
//! `tests/uncertain.rs` replays `tests/data/uncertain_reference.tsv`.

use ricemath_teos10::Error;
use ricemath_teos10::conservative::*;
use ricemath_teos10::ct_props::*;
use ricemath_teos10::uncertain::{Measured, Propagated, Uncertain, UncertainError, WarningKind};

type Plain<const N: usize> = fn([f64; N]) -> Result<f64, Error>;
type U<const N: usize> = fn([Measured<f64>; N]) -> Result<Uncertain<f64>, UncertainError>;
type Prop<const N: usize> =
    fn([f64; N], [f64; N], Option<&[[f64; N]; N]>) -> Result<Propagated<f64, N>, UncertainError>;

struct Case<const N: usize> {
    name: &'static str,
    plain: Plain<N>,
    u: U<N>,
    prop: Prop<N>,
    point: [f64; N],
    limited: [bool; N],
}

fn measured<const N: usize>(v: [f64; N], s: [f64; N]) -> [Measured<f64>; N] {
    let mut out = [Measured::exact(0.0); N];
    for i in 0..N {
        out[i] = Measured::new(v[i], s[i]).unwrap();
    }
    out
}

fn run<const N: usize>(c: &Case<N>) {
    let plain = (c.plain)(c.point).unwrap();
    let exact = (c.u)(measured(c.point, [0.0; N])).unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits(), "{}", c.name);
    assert_eq!(exact.std_dev, 0.0, "{}", c.name);
    assert!(exact.warning.is_none());
    let sd = [0.01; N];
    let p = (c.prop)(c.point, sd, None).unwrap();
    assert_eq!(p.output.value.to_bits(), plain.to_bits(), "{}", c.name);
    for i in 0..N {
        let h = 1e-3 * c.point[i].abs().max(1.0);
        let (mut hi, mut lo) = (c.point, c.point);
        hi[i] += h;
        lo[i] -= h;
        let fd = ((c.plain)(hi).unwrap() - (c.plain)(lo).unwrap()) / (2.0 * h);
        let tol = 1e-4 * fd.abs() + 1e-8 * (1.0 + plain.abs()) / h;
        assert!(
            (p.gradient[i] - fd).abs() <= tol,
            "{} input {i}: {} vs {fd}",
            c.name,
            p.gradient[i]
        );
    }
    let u = (c.u)(measured(c.point, sd)).unwrap();
    assert!(
        (u.std_dev - p.output.std_dev).abs() <= 1e-12 * u.std_dev,
        "{}",
        c.name
    );
    // Linked inputs add the terms; a matrix that is not symmetric is refused.
    let linked = (c.prop)(c.point, sd, Some(&[[1.0; N]; N])).unwrap();
    let sum: f64 = (0..N).map(|i| p.gradient[i] * sd[i]).sum();
    assert!((linked.output.std_dev - sum.abs()).abs() <= 1e-9 * sum.abs() + 1e-15);
    let mut bad = [[0.0; N]; N];
    for (i, row) in bad.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    bad[0][1] = 0.5;
    assert!(matches!(
        (c.prop)(c.point, sd, Some(&bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    edge_cases(c, sd);
}

/// The near-limit warning and the no-slope point at `sa = 0`.
fn edge_cases<const N: usize>(c: &Case<N>, sd: [f64; N]) {
    // near_limit for each input with the lower limit 0.
    for i in (0..N).filter(|&i| c.limited[i]) {
        let mut v = c.point;
        v[i] = 0.5;
        let mut s = [0.0; N];
        s[i] = 0.4;
        let r = (c.u)(measured(v, s)).unwrap();
        assert_eq!(r.warning.expect(c.name).kind, WarningKind::NearLimit);
    }
    // No slope at sa = 0: unavailable with sa uncertain, normal otherwise.
    if c.name != "beta" {
        let mut v = c.point;
        v[0] = 0.0;
        let mut s = [0.0; N];
        s[0] = 0.01;
        assert!(
            matches!((c.u)(measured(v, s)), Err(UncertainError::Unavailable(_))),
            "{}",
            c.name
        );
        let mut s2 = [0.0; N];
        s2[N - 1] = 0.01;
        let r = (c.u)(measured(v, s2)).unwrap();
        assert!(r.std_dev > 0.0 && r.value.to_bits() == (c.plain)(v).unwrap().to_bits());
        assert!(matches!(
            (c.prop)(v, sd, None),
            Err(UncertainError::Unavailable(_))
        ));
        assert_eq!((c.u)(measured(v, [0.0; N])).unwrap().std_dev, 0.0);
    }
}

macro_rules! case3 {
    ($f:ident, $u:ident, $p:ident, $pt:expr, $lim:expr) => {
        run(&Case {
            name: stringify!($f),
            plain: |v| $f(v[0], v[1], v[2]),
            u: |m| $u(m[0], m[1], m[2]),
            prop: $p,
            point: $pt,
            limited: $lim,
        })
    };
}
macro_rules! case2 {
    ($f:ident, $u:ident, $p:ident) => {
        run(&Case {
            name: stringify!($f),
            plain: |v| $f(v[0], v[1]),
            u: |m| $u(m[0], m[1]),
            prop: $p,
            point: [35.0, 10.0],
            limited: [true, false],
        })
    };
}

#[test]
fn ct_props_with_pressure() {
    let l = [true, false, true];
    let pt = [35.0, 10.0, 1000.0];
    case3!(rho, rho_u, rho_propagate, pt, l);
    case3!(specvol, specvol_u, specvol_propagate, pt, l);
    case3!(alpha, alpha_u, alpha_propagate, pt, l);
    case3!(beta, beta_u, beta_propagate, pt, l);
    case3!(sound_speed, sound_speed_u, sound_speed_propagate, pt, l);
    case3!(enthalpy, enthalpy_u, enthalpy_propagate, pt, l);
    case3!(
        internal_energy,
        internal_energy_u,
        internal_energy_propagate,
        pt,
        l
    );
    case3!(
        ct_from_enthalpy,
        ct_from_enthalpy_u,
        ct_from_enthalpy_propagate,
        [35.0, 4.0e4, 1000.0],
        l
    );
}

#[test]
fn sigma_functions() {
    case2!(sigma0, sigma0_u, sigma0_propagate);
    case2!(sigma1, sigma1_u, sigma1_propagate);
    case2!(sigma2, sigma2_u, sigma2_propagate);
    case2!(sigma3, sigma3_u, sigma3_propagate);
    case2!(sigma4, sigma4_u, sigma4_propagate);
}

type Multi<const N: usize, const K: usize> =
    Result<[Result<Propagated<f64, N>, UncertainError>; K], UncertainError>;
type MultiU<const N: usize, const K: usize> =
    Result<[Result<Uncertain<f64>, UncertainError>; K], UncertainError>;

type MultiProp<const N: usize, const K: usize> =
    fn([f64; N], [f64; N], Option<&[[f64; N]; N]>) -> Multi<N, K>;

/// Checks the outputs of a multi-output function against central differences.
fn multi<const N: usize, const K: usize>(
    plain: fn([f64; N]) -> [f64; K],
    prop: MultiProp<N, K>,
    u: fn([Measured<f64>; N]) -> MultiU<N, K>,
    point: [f64; N],
) {
    let want = plain(point);
    let out = prop(point, [0.01; N], None).unwrap();
    let us = u(measured(point, [0.01; N])).unwrap();
    let exact = u(measured(point, [0.0; N])).unwrap();
    for k in 0..K {
        let r = out[k].as_ref().unwrap();
        assert_eq!(r.output.value.to_bits(), want[k].to_bits());
        assert_eq!(exact[k].as_ref().unwrap().std_dev, 0.0);
        assert!(
            (us[k].as_ref().unwrap().std_dev - r.output.std_dev).abs() <= 1e-12 * r.output.std_dev
        );
        for i in 0..N {
            let h = 1e-3 * point[i].abs().max(1.0);
            let (mut hi, mut lo) = (point, point);
            hi[i] += h;
            lo[i] -= h;
            let fd = (plain(hi)[k] - plain(lo)[k]) / (2.0 * h);
            assert!(
                (r.gradient[i] - fd).abs() <= 1e-4 * fd.abs() + 1e-9 * want[k].abs() / h,
                "{k} {i}: {} vs {fd}",
                r.gradient[i]
            );
        }
    }
    // The first output is unavailable at sa = 0, the others are normal.
    let mut zero = point;
    zero[0] = 0.0;
    let out = prop(zero, [0.0; N], None).unwrap();
    assert!(matches!(out[0], Err(UncertainError::Unavailable(_))));
    assert!(matches!(out[1], Err(UncertainError::Unavailable(_))));
    let mut s = [0.0; N];
    s[N - 1] = 0.01;
    assert!(u(measured(zero, s)).unwrap()[1].is_ok());
    // A bad std_dev or matrix is an error of the whole call.
    let mut neg = [0.0; N];
    neg[0] = -1.0;
    assert!(matches!(
        prop(point, neg, None),
        Err(UncertainError::BadStdDev { .. })
    ));
}

#[test]
fn ct_derivatives() {
    multi(
        |v| ct_first_derivatives(v[0], v[1]).unwrap(),
        ct_first_derivatives_propagate,
        |m| ct_first_derivatives_u(m[0], m[1]),
        [35.0, 10.0],
    );
    multi(
        |v| ct_first_derivatives_wrt_t(v[0], v[1], v[2]).unwrap(),
        ct_first_derivatives_wrt_t_propagate,
        |m| ct_first_derivatives_wrt_t_u(m[0], m[1], m[2]),
        [35.0, 10.0, 1000.0],
    );
    multi(
        |v| pt_first_derivatives(v[0], v[1]).unwrap(),
        pt_first_derivatives_propagate,
        |m| pt_first_derivatives_u(m[0], m[1]),
        [35.0, 10.0],
    );
}

#[test]
fn f32_forms_round_once() {
    let r = rho_u(
        Measured::new(35.0_f32, 0.01).unwrap(),
        Measured::exact(10.0_f32),
        Measured::exact(1000.0_f32),
    )
    .unwrap();
    assert_eq!(
        r.value.to_bits(),
        rho(35.0_f32, 10.0, 1000.0).unwrap().to_bits()
    );
    let d = rho_u(
        Measured::new(35.0_f64, 0.01).unwrap(),
        Measured::exact(10.0_f64),
        Measured::exact(1000.0_f64),
    )
    .unwrap();
    assert!((f64::from(r.std_dev) - d.std_dev).abs() <= 1e-6 * d.std_dev);
}
