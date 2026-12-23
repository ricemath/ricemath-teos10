//! Tests of the `_u` and `_propagate` forms of part 3: `t_from_pt0_ice`, the potential
//! temperature, the salinity conversions and the Conservative Temperature functions.
//! Each gradient is checked against a central difference of the plain function.
//! `tests/uncertain.rs` replays `tests/data/uncertain_reference.tsv`.

use ricemath_teos10::Error;
use ricemath_teos10::conservative::*;
use ricemath_teos10::ice::{t_from_pt0_ice, t_from_pt0_ice_propagate, t_from_pt0_ice_u};
use ricemath_teos10::potential::*;
use ricemath_teos10::salinity::*;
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
    names: [&'static str; N],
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
    // Exact inputs: same bits, std_dev 0, and no warning.
    let exact = (c.u)(measured(c.point, [0.0; N])).unwrap();
    assert_eq!(exact.value.to_bits(), plain.to_bits(), "{}", c.name);
    assert_eq!(exact.std_dev, 0.0, "{}", c.name);
    // The gradient is the central difference of the plain function.
    let sd = [0.01; N];
    let p = (c.prop)(c.point, sd, None).unwrap();
    assert_eq!(p.output.value.to_bits(), plain.to_bits(), "{}", c.name);
    for i in 0..N {
        let h = 1e-3 * c.point[i].abs().max(1.0);
        let mut hi = c.point;
        let mut lo = c.point;
        hi[i] += h;
        lo[i] -= h;
        let fd = ((c.plain)(hi).unwrap() - (c.plain)(lo).unwrap()) / (2.0 * h);
        let tol = 1e-4 * fd.abs() + 1e-8 * (1.0 + plain.abs()) / h;
        assert!(
            (p.gradient[i] - fd).abs() <= tol,
            "{} input {}: {} vs {}",
            c.name,
            c.names[i],
            p.gradient[i],
            fd
        );
    }
    // `_u` with every input uncertain agrees with `_propagate`.
    let u = (c.u)(measured(c.point, sd)).unwrap();
    assert_eq!(u.value.to_bits(), plain.to_bits(), "{}", c.name);
    assert!(u.std_dev > 0.0 && u.std_dev.is_finite(), "{}", c.name);
    assert!(
        (u.std_dev - p.output.std_dev).abs() <= 1e-12 * u.std_dev,
        "{}",
        c.name
    );
    run_linked(c, &p, sd);
    run_limits(c);
    run_no_slope(c, sd);
}

fn run_linked<const N: usize>(c: &Case<N>, p: &Propagated<f64, N>, sd: [f64; N]) {
    // Linked inputs: a full correlation matrix gives the std_dev of the sum of the terms.
    let mut full = [[1.0; N]; N];
    for (i, row) in full.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    let linked = (c.prop)(c.point, sd, Some(&full)).unwrap();
    let sum: f64 = (0..N).map(|i| p.gradient[i] * sd[i]).sum();
    assert!(
        (linked.output.std_dev - sum.abs()).abs() <= 1e-9 * sum.abs() + 1e-15,
        "{}",
        c.name
    );
    // A matrix that is not symmetric and a bad std_dev are refused.
    if N > 1 {
        let mut bad = [[0.0; N]; N];
        for (i, row) in bad.iter_mut().enumerate() {
            row[i] = 1.0;
        }
        bad[0][1] = 0.5;
        assert!(matches!(
            (c.prop)(c.point, sd, Some(&bad)),
            Err(UncertainError::BadCorrelation { .. })
        ));
    }
    let mut neg = [0.0; N];
    neg[0] = -1.0;
    assert!(matches!(
        (c.prop)(c.point, neg, None),
        Err(UncertainError::BadStdDev { input }) if input == c.names[0]
    ));
}

fn run_limits<const N: usize>(c: &Case<N>) {
    // near_limit for each input with a lower limit 0.
    for i in 0..N {
        if !c.limited[i] {
            continue;
        }
        let mut v = c.point;
        v[i] = 0.5;
        let mut s = [0.0; N];
        s[i] = 0.4;
        let r = (c.u)(measured(v, s)).unwrap();
        let w = r.warning.expect(c.name);
        assert_eq!(w.kind, WarningKind::NearLimit);
        assert_eq!(w.input, c.names[i]);
        assert!(r.std_dev > 0.0);
    }
}

fn run_no_slope<const N: usize>(c: &Case<N>, sd: [f64; N]) {
    // No slope at sa = 0: unavailable when sa has a std_dev and the slope is needed.
    if c.names[0] == "sa" && c.name != "sp_from_sa" {
        let mut v = c.point;
        v[0] = 0.0;
        let mut s = [0.0; N];
        s[0] = 0.01;
        let r = (c.u)(measured(v, s));
        assert!(
            matches!(r, Err(UncertainError::Unavailable(_))),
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

#[test]
fn ice_and_potential() {
    run(&Case {
        name: "t_from_pt0_ice",
        plain: |v| t_from_pt0_ice(v[0], v[1]),
        u: |m| t_from_pt0_ice_u(m[0], m[1]),
        prop: t_from_pt0_ice_propagate,
        point: [-10.0, 1000.0],
        names: ["pt0", "p"],
        limited: [false, true],
    });
    run(&Case {
        name: "pt_from_t",
        plain: |v| pt_from_t(v[0], v[1], v[2], v[3]),
        u: |m| pt_from_t_u(m[0], m[1], m[2], m[3]),
        prop: pt_from_t_propagate,
        point: [35.0, 10.0, 1000.0, 200.0],
        names: ["sa", "t", "p", "p_ref"],
        limited: [true, false, true, true],
    });
    run(&Case {
        name: "pt0_from_t",
        plain: |v| pt0_from_t(v[0], v[1], v[2]),
        u: |m| pt0_from_t_u(m[0], m[1], m[2]),
        prop: pt0_from_t_propagate,
        point: [35.0, 10.0, 1000.0],
        names: ["sa", "t", "p"],
        limited: [true, false, true],
    });
}

#[test]
fn salinity() {
    run(&Case {
        name: "sr_from_sp",
        plain: |v| sr_from_sp(v[0]),
        u: |m| sr_from_sp_u(m[0]),
        prop: sr_from_sp_propagate,
        point: [35.0],
        names: ["sp"],
        limited: [true],
    });
    run(&Case {
        name: "sp_from_sr",
        plain: |v| sp_from_sr(v[0]),
        u: |m| sp_from_sr_u(m[0]),
        prop: sp_from_sr_propagate,
        point: [35.0],
        names: ["sr"],
        limited: [true],
    });
    run(&Case {
        name: "sa_from_sp",
        plain: |v| sa_from_sp(v[0], v[1]),
        u: |m| sa_from_sp_u(m[0], m[1]),
        prop: sa_from_sp_propagate,
        point: [35.0, 0.1],
        names: ["sp", "delta_sa"],
        limited: [true, false],
    });
    run(&Case {
        name: "sp_from_sa",
        plain: |v| sp_from_sa(v[0], v[1]),
        u: |m| sp_from_sa_u(m[0], m[1]),
        prop: sp_from_sa_propagate,
        point: [35.0, 0.1],
        names: ["sa", "delta_sa"],
        limited: [true, false],
    });
}

#[test]
fn conservative() {
    macro_rules! two {
        ($f:ident, $u:ident, $p:ident, $pt:expr, $n:expr) => {
            run(&Case {
                name: stringify!($f),
                plain: |v| $f(v[0], v[1]),
                u: |m| $u(m[0], m[1]),
                prop: $p,
                point: $pt,
                names: $n,
                limited: [true, false],
            })
        };
    }
    two!(
        entropy_from_pt,
        entropy_from_pt_u,
        entropy_from_pt_propagate,
        [35.0, 10.0],
        ["sa", "pt"]
    );
    two!(
        pt_from_entropy,
        pt_from_entropy_u,
        pt_from_entropy_propagate,
        [35.0, -5.0],
        ["sa", "entropy"]
    );
    two!(
        entropy_from_ct,
        entropy_from_ct_u,
        entropy_from_ct_propagate,
        [35.0, 10.0],
        ["sa", "ct"]
    );
    two!(
        ct_from_entropy,
        ct_from_entropy_u,
        ct_from_entropy_propagate,
        [35.0, -5.0],
        ["sa", "entropy"]
    );
    two!(
        pot_enthalpy_from_pt,
        pot_enthalpy_from_pt_u,
        pot_enthalpy_from_pt_propagate,
        [35.0, 10.0],
        ["sa", "pt"]
    );
    two!(
        ct_from_pt,
        ct_from_pt_u,
        ct_from_pt_propagate,
        [35.0, 10.0],
        ["sa", "pt"]
    );
    two!(
        pt_from_ct,
        pt_from_ct_u,
        pt_from_ct_propagate,
        [35.0, 10.0],
        ["sa", "ct"]
    );
    run(&Case {
        name: "ct_from_t",
        plain: |v| ct_from_t(v[0], v[1], v[2]),
        u: |m| ct_from_t_u(m[0], m[1], m[2]),
        prop: ct_from_t_propagate,
        point: [35.0, 10.0, 1000.0],
        names: ["sa", "t", "p"],
        limited: [true, false, true],
    });
    run(&Case {
        name: "t_from_ct",
        plain: |v| t_from_ct(v[0], v[1], v[2]),
        u: |m| t_from_ct_u(m[0], m[1], m[2]),
        prop: t_from_ct_propagate,
        point: [35.0, 10.0, 1000.0],
        names: ["sa", "ct", "p"],
        limited: [true, false, true],
    });
}

#[test]
fn f32_rounds_once() {
    let r = ct_from_t_u(
        Measured::new(35.0_f32, 0.01).unwrap(),
        Measured::new(10.0_f32, 0.01).unwrap(),
        Measured::exact(1000.0_f32),
    )
    .unwrap();
    assert_eq!(
        r.value.to_bits(),
        ct_from_t(35.0_f32, 10.0, 1000.0).unwrap().to_bits()
    );
    assert!(r.std_dev > 0.0);
}
