//! The Gibbs function of seawater of TEOS-10 and its derivatives up to the second order.
//!
//! Row: seed. Spec: `spec/gibbs.yaml`. Fixture rows: `tests/fixtures/values.tsv` (and the
//! `_f32` twin), function `gibbs` (variant `ns,nt,np`).
//!
//! The specific Gibbs energy `g(SA, t, p)` in J/kg is the sum of the pure water part (the
//! polynomial form of TEOS-10) and the saline part of IAPWS-08 (design point C7 of
//! `PLAN.md`):
//!
//! ```text
//! x^2 = SA / Su,  Su = 40 SSO / 35 g/kg,  y = t / 40,  z = p / 10^4   (t in degrees C, p in dbar)
//! g   = sum g_jk y^j z^k  +  sum g_ijk B_i(x) y^j z^k,   B_1 = x^2 ln x,  B_i = x^i  (i >= 2)
//! ```
//!
//! The coefficients are in `src/generated/coefficients.rs`. A derivative is the sum of the
//! derivatives of the terms, times the chain factors `(1 / Su)^ns (1 / 40)^nt (10^-8)^np`:
//! the derivative with respect to SA is per (g/kg), with respect to t per K, and with respect to
//! p per Pa. With `X = x^2`, the SA derivatives of the basis terms are
//!
//! ```text
//! B_1 = X ln(X) / 2:   dB_1/dX = ln(X) / 2 + 1/2,   d2B_1/dX2 = 1 / (2 X)
//! B_i = X^(i/2):       d^n B_i / dX^n = (i/2) (i/2 - 1) ... (i/2 - n + 1) x^(i - 2n)
//! ```
//!
//! Method (the tolerance of the fixture rows assumes it): each term is `c * a * b * B`, with
//! `a = d^nt y^j / dy^nt` and `b = d^np z^k / dz^np` as a falling factorial times a power by
//! repeated multiplication; the terms are added in the order of the tables, and the sum is
//! multiplied by the chain factor at the end. The rounding error is a few `EPSILON` times the
//! sum of the absolute values of the terms (the scale of the fixture rows).

use crate::error::{Error, check_positive, check_state, invalid, value};
use crate::float::{Float, from_u32, powu};
use crate::generated::coefficients::{PURE_WATER, SALINE, SFAC};
use crate::uncertain::{
    Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning, WarningKind,
    check_correlation, check_std_devs, std_from_gradient,
};

/// The highest total derivative order of [`gibbs`].
const MAX_ORDER: u32 = 2;

/// The `n`-th derivative of `v^j` with respect to `v`: `j (j - 1) ... (j - n + 1) v^(j - n)`.
fn dpow<T: Float>(v: T, j: u32, n: u32) -> T {
    if n > j {
        return T::ZERO;
    }
    let mut factor = 1_u32;
    for m in 0..n {
        factor *= j - m;
    }
    from_u32::<T>(factor) * powu(v, j - n)
}

/// The `n`-th derivative with respect to `X = x^2` of the saline basis term `B_i` (`X > 0` when `n >= 1`).
fn dbasis<T: Float>(i: u32, xx: T, x: T, n: u32) -> T {
    if i == 1 {
        return match n {
            0 if xx == T::ZERO => T::ZERO,
            0 => xx * xx.ln() * T::HALF,
            1 => (xx.ln() + T::ONE) * T::HALF,
            2 => T::HALF / xx,
            _ => {
                // (1/2) (-1)^n (n - 2)! X^(1 - n), for the uncertain forms (third order).
                let mut factor = T::HALF;
                for m in 1..n - 1 {
                    factor = factor * from_u32::<T>(m);
                }
                if n % 2 == 1 {
                    factor = -factor;
                }
                factor / powu(xx, n - 1)
            }
        };
    }
    // (i/2) (i/2 - 1) ... (i/2 - n + 1) as the product of (i - 2m) / 2.
    let mut factor = T::ONE;
    for m in 0..n {
        let top = i32::try_from(i).unwrap_or(i32::MAX) - 2 * i32::try_from(m).unwrap_or(0);
        factor = factor * T::from_f64(f64::from(top)) * T::HALF;
    }
    if factor == T::ZERO {
        return T::ZERO;
    }
    // x^(i - 2n): i - 2n >= -1 here (i >= 2, n <= 2, and a zero factor above for i = 2, n = 2).
    match (i + 1).checked_sub(2 * n) {
        Some(e) if e >= 1 => factor * powu(x, e - 1),
        Some(_) => factor / x,
        None => factor / powu(x, 2 * n - i),
    }
}

/// The derivative `(ns, nt, np)` of the Gibbs function, without input checks.
///
/// The caller has checked the state (`crate::error::check_state`), `ns + nt + np <= 2`, and
/// `sa > 0` when `ns >= 1`. Function rows call this for the Gibbs derivatives they need.
pub(crate) fn gibbs_unchecked<T: Float>(ns: u32, nt: u32, np: u32, sa: T, t: T, p: T) -> T {
    let y = t * T::from_f64(0.025);
    let z = p * T::from_f64(1e-4);
    let sfac = T::from_f64(SFAC);
    let xx = sa * sfac;
    let x = xx.sqrt();
    let mut sum = T::ZERO;
    if ns == 0 {
        for &(j, k, c) in &PURE_WATER {
            sum = sum + T::from_f64(c) * dpow(y, j, nt) * dpow(z, k, np);
        }
    }
    for &(i, j, k, c) in &SALINE {
        sum = sum + T::from_f64(c) * dpow(y, j, nt) * dpow(z, k, np) * dbasis(i, xx, x, ns);
    }
    let chain = powu(sfac, ns) * powu(T::from_f64(0.025), nt) * powu(T::from_f64(1e-8), np);
    sum * chain
}

/// Gives the specific Gibbs energy of seawater, or one of its derivatives, `(ns, nt, np)`. Every
/// other property of the library comes from this function.
///
/// # Usage
///
/// Use for Gibbs energy (`ns = nt = np = 0`) or derivatives; [`crate::rho_t`] gives density.
/// `ns`, `nt`, `np` are salinity, temperature, pressure orders, with sum at most 2.
/// Result units: J/kg / ((g/kg)^ns K^nt Pa^np); derivatives are per Pa, not dbar.
/// Salinity derivatives require `sa > 0`.
/// `sa` is Absolute Salinity in g/kg (finite, at least 0), `t` is in-situ
/// temperature in degrees C (ITS-90, finite), and `p` is sea pressure in dbar
/// (finite, at least 0). Do not pass Practical Salinity or absolute pressure.
/// Fixtures: SA 0 to 42, t -5 to 40, p 0 to 10000; also (120, 25, 0), (50, 70, 0).
///
/// # Errors
///
/// [`Error::InvalidInput`] naming `"order"` if the total order exceeds 2; then
/// `"sa"`, `"t"`, or `"p"` for nonfinite inputs or negative `sa` or `p`;
/// then `"sa"` for zero salinity when `ns >= 1`.
/// [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{gibbs, specvol_t};
/// let volume = gibbs(0, 0, 1, 35.0_f64, 10.0, 1000.0).unwrap();
/// assert_eq!(volume, specvol_t(35.0_f64, 10.0, 1000.0).unwrap());
/// ```
///
/// # How it fits
///
/// Call it only for a property that has no function of its own. [`specvol_t`](crate::specvol_t),
/// [`entropy_t`](crate::entropy_t) and [`rho_t`](crate::rho_t) are already written for you.
/// Background: [Gibbs free energy](https://en.wikipedia.org/wiki/Gibbs_free_energy).
///
/// # See also
///
/// - [`crate::specvol_t`]: the first pressure derivative.
/// - [`crate::entropy_t`]: minus the first temperature derivative.
/// - [`crate::gibbs_ice`]: Gibbs function for ice Ih.
///
/// # Specification
/// Spec `spec/gibbs.yaml` range note (the function group): ns + nt + np <= 2 (else `InvalidInput` order); sa finite and >= 0, t finite, p finite and >= 0 (else `InvalidInput` with the name); fixtures: SA 0 to 42 g/kg (and 120, 50 at p = 0), t -5 to 40 degrees C (70 at p = 0), p 0 to 10^4 dbar; sa > 0 when ns >= 1
/// Input units: `ns` integer order; `nt` integer order; `np` integer order; `sa` g/kg; `t` degrees C (ITS-90); `p` sea dbar. Result units: J/kg / ((g/kg)^ns K^nt Pa^np).
/// Citations: IAPWS-08 (read: none; locator: "missing"); IAPWS-09 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: arithmetic, Gibbs term sums and iterations use f32; constants are converted to f32 before use.
///
/// # References
/// Method: `docs/methods/gibbs.md#gibbs` (kind: published).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
///
/// Status: the sources are not complete yet (no read source; fitted coefficients of the seawater Gibbs function cannot be derived).
pub fn gibbs<T: Float>(ns: u32, nt: u32, np: u32, sa: T, t: T, p: T) -> Result<T, Error> {
    if ns > MAX_ORDER || nt > MAX_ORDER || np > MAX_ORDER || ns + nt + np > MAX_ORDER {
        return Err(invalid("order", "ns + nt + np must be at most 2"));
    }
    check_state(sa, t, p)?;
    if ns >= 1 {
        check_positive("sa", sa)?;
    }
    value(gibbs_unchecked(ns, nt, np, sa, t, p))
}

/// The names of the inputs of [`gibbs_u`], in order.
const U_NAMES: [&str; 3] = ["sa", "t", "p"];

/// The gradient of `gibbs(ns, nt, np, ..)` in `f64`, with respect to `sa`, `t`, `p`. An input
/// with `need` false gets 0. The derivative of order `ns + nt + np + 1` must exist: the total
/// order is at most 1.
fn gibbs_gradient(
    ns: u32,
    nt: u32,
    np: u32,
    v: [f64; 3],
    need: [bool; 3],
) -> Result<[f64; 3], UncertainError> {
    let [sa, t, p] = v;
    let [need_s, need_t, need_p] = need;
    if ns + nt + np + 1 > MAX_ORDER && need.iter().any(|&n| n) {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the derivative of order ns + nt + np + 1 > 2 is not available",
        }));
    }
    if need_s && sa <= 0.0 {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "sa: the slope with respect to sa is infinite at sa = 0",
        }));
    }
    let gs = if need_s {
        gibbs_unchecked(ns + 1, nt, np, sa, t, p)
    } else {
        0.0
    };
    let gt = if need_t {
        gibbs_unchecked(ns, nt + 1, np, sa, t, p)
    } else {
        0.0
    };
    let gp = if need_p {
        // The input p is in dbar, the derivative is per Pa: 1 dbar = 10^4 Pa.
        1e4 * gibbs_unchecked(ns, nt, np + 1, sa, t, p)
    } else {
        0.0
    };
    Ok([gs, gt, gp])
}

/// The warning `near_limit` for `sa` or `p` when `value - 2 std_dev < 0` (range `[0, inf)`).
fn near_zero(v: [f64; 3], u: [f64; 3]) -> Option<Warning> {
    let [sa, _, p] = v;
    let [usa, _, up] = u;
    let input = if sa - 2.0 * usa < 0.0 {
        "sa"
    } else if p - 2.0 * up < 0.0 {
        "p"
    } else {
        return None;
    };
    Some(Warning {
        kind: WarningKind::NearLimit,
        input,
    })
}

/// Gives [`gibbs`] with its gradient for arrays of value and `std_dev` `[sa, t, p]` and an
/// optional correlation matrix. The gradient holds all three partial derivatives, also of an
/// exact input. The total order `ns + nt + np` is at most 1 here.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradient.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`], and [`UncertainError::Unavailable`] when a derivative is infinite
/// (`sa = 0`) or of order 3.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::gibbs_propagate;
/// let r = gibbs_propagate(0, 0, 0, [35.0_f64, 10.0, 1000.0], [0.1, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`gibbs_u`]: one measured number for each input.
/// - [`gibbs`]: the plain call.
///
/// # References
/// Same method and sources as `gibbs`.
/// Status: the sources are not complete yet (same as gibbs, which is incomplete).
pub fn gibbs_propagate<T: Float>(
    ns: u32,
    nt: u32,
    np: u32,
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    check_std_devs(&std_dev, &U_NAMES)?;
    if let Some(r) = correlation {
        check_correlation(r)?;
    }
    let plain = gibbs(ns, nt, np, value[0], value[1], value[2])?;
    let v = value.map(Float::to_f64);
    let u = std_dev.map(Float::to_f64);
    let g = gibbs_gradient(ns, nt, np, v, [true; 3])?;
    let r64 = correlation.map(|r| r.map(|row| row.map(Float::to_f64)));
    let s = std_from_gradient(&g, &u, r64.as_ref());
    if !s.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the standard deviation is not finite",
        }));
    }
    Ok(Propagated {
        output: Uncertain {
            value: plain,
            std_dev: T::from_f64(s),
            warning: near_zero(v, u),
        },
        gradient: g.map(T::from_f64),
    })
}

/// Gives [`gibbs`] with a standard deviation, from one [`Measured`] for each of `sa`, `t`, `p`.
/// The value has the same bits as the plain result. The total order `ns + nt + np` is at most 1
/// here; at order 2 the result is an [`UncertainError::Unavailable`] unless all inputs are exact.
///
/// The warning `near_limit` names `sa` or `p` when `value - 2 std_dev` is below 0. At `sa = 0`
/// with `sa` uncertain the slope is infinite and the result is unavailable. The `std_dev` is
/// calculated in `f64` and rounded once.
///
/// # Usage
///
/// Use it when `sa`, `t` and `p` are measured numbers with a standard deviation.
///
/// # Errors
///
/// As [`gibbs_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{gibbs, gibbs_u};
/// use ricemath_teos10::uncertain::Measured;
/// let sa = Measured::new(35.0_f64, 0.1).unwrap();
/// let r = gibbs_u(0, 0, 0, sa, Measured::exact(10.0), Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), gibbs(0, 0, 0, 35.0_f64, 10.0, 1000.0).unwrap().to_bits());
/// ```
///
/// # See also
///
/// - [`gibbs_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`gibbs`]: the plain call.
///
/// # References
/// Same method and sources as `gibbs`.
/// Status: the sources are not complete yet (same as gibbs, which is incomplete).
pub fn gibbs_u<T: Float>(
    ns: u32,
    nt: u32,
    np: u32,
    sa: Measured<T>,
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let std_dev = [sa.std_dev(), t.std_dev(), p.std_dev()];
    let plain = gibbs(ns, nt, np, sa.value(), t.value(), p.value())?;
    let u = std_dev.map(Float::to_f64);
    if u.iter().all(|&x| x == 0.0) {
        return Ok(Uncertain {
            value: plain,
            std_dev: T::ZERO,
            warning: None,
        });
    }
    let v = [sa.value().to_f64(), t.value().to_f64(), p.value().to_f64()];
    let g = gibbs_gradient(ns, nt, np, v, u.map(|x| x > 0.0))?;
    let s = std_from_gradient(&g, &u, None);
    if !s.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the standard deviation is not finite",
        }));
    }
    Ok(Uncertain {
        value: plain,
        std_dev: T::from_f64(s),
        warning: near_zero(v, u),
    })
}

#[cfg(test)]
mod tests {
    use super::{dbasis, dpow, gibbs, gibbs_unchecked};
    use crate::error::Error;
    use crate::float::Float;

    #[test]
    fn helpers() {
        assert_eq!(dpow(2.0_f64, 3, 0).to_bits(), 8.0_f64.to_bits());
        assert_eq!(dpow(2.0_f64, 3, 2).to_bits(), 12.0_f64.to_bits());
        assert_eq!(dpow(2.0_f64, 1, 2).to_bits(), 0);
        assert_eq!(dbasis(1, 0.0_f64, 0.0, 0).to_bits(), 0);
        assert_eq!(dbasis(2, 4.0_f64, 2.0, 2).to_bits(), 0);
        // d2/dX2 X^(3/2) = 3/4 X^(-1/2).
        assert_eq!(dbasis(3, 4.0_f64, 2.0, 2).to_bits(), 0.375_f64.to_bits());
        // d/dX X^(5/2) = 5/2 X^(3/2).
        assert_eq!(dbasis(5, 4.0_f64, 2.0, 1).to_bits(), 20.0_f64.to_bits());
    }

    #[test]
    fn pure_water_has_no_saline_part() {
        // At SA = 0 the saline part is 0, so g is the pure water polynomial; at t = p = 0 that
        // is its first coefficient.
        let g = gibbs(0, 0, 0, 0.0_f64, 0.0, 0.0).unwrap();
        assert_eq!(g.to_bits(), 101.342_743_139_674_f64.to_bits());
    }

    #[test]
    fn checks_and_orders() {
        assert!(matches!(
            gibbs(1, 1, 1, 35.0_f64, 1.0, 1.0),
            Err(Error::InvalidInput { name: "order", .. })
        ));
        assert!(matches!(
            gibbs(3, 0, 0, 35.0_f32, 1.0, 1.0),
            Err(Error::InvalidInput { name: "order", .. })
        ));
        assert!(matches!(
            gibbs(1, 0, 0, 0.0_f64, 1.0, 1.0),
            Err(Error::InvalidInput { name: "sa", .. })
        ));
        assert!(matches!(
            gibbs(0, 0, 0, -1.0_f64, 1.0, 1.0),
            Err(Error::InvalidInput { name: "sa", .. })
        ));
        assert!(matches!(
            gibbs(0, 0, 0, 1.0_f64, f64::NAN, 1.0),
            Err(Error::InvalidInput { name: "t", .. })
        ));
        assert!(matches!(
            gibbs(0, 0, 0, 1.0_f64, 1.0, -1.0),
            Err(Error::InvalidInput { name: "p", .. })
        ));
        let a = gibbs(0, 2, 0, 35.0_f64, 10.0, 1000.0).unwrap();
        assert_eq!(
            a.to_bits(),
            gibbs_unchecked(0, 2, 0, 35.0_f64, 10.0, 1000.0).to_bits()
        );
        assert!(a < 0.0);
    }

    #[test]
    fn f32_is_near_f64() {
        let a = gibbs(0, 0, 1, 35.0_f32, 10.0, 1000.0).unwrap();
        let b = gibbs(0, 0, 1, 35.0_f64, 10.0, 1000.0).unwrap();
        assert!(Float::abs(f64::from(a) - b) <= 1e-6 * b);
    }
}
