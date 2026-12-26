//! The Gibbs function of ice Ih (IAPWS-06), the density and other properties of ice.
//!
//! Row `ICE-GIBBS`. Spec: `spec/ice.yaml`; replay and property tests: `tests/ice.rs`.
//! The property functions after `rho_ice`: spec `spec/ice_props.yaml`, tests
//! `tests/ice_props.rs`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn gibbs_ice<T: Float>(nt: u32, np: u32, t: T, p: T) -> Result<T, Error>
//! pub fn rho_ice<T: Float>(t: T, p: T) -> Result<T, Error>
//! pub(crate) fn gibbs_ice_unchecked<T: Float>(nt: u32, np: u32, t: T, p: T) -> T
//! ```
//!
//! `gibbs_ice_unchecked` is the computation without input checks; `gibbs_ice` and `rho_ice`
//! call it, and the freezing row calls it too. Fixture rows: `tests/fixtures/values.tsv` and
//! `values_f32.tsv`, function `gibbs_ice` (variant `nt,np`, arguments `a1 = t`, `a2 = p`) and
//! `rho_ice`.
//!
//! Inputs: `gibbs_ice`: `nt + np <= 2` (else `InvalidInput` `"order"`), then `t` by
//! `crate::error::check_finite("t", t)`, then `p` by `check_non_negative("p", p)`. `rho_ice`:
//! `t`, then `p`. Each result goes through `crate::error::value`. `t` in degrees C, `p` sea
//! pressure in dbar; derivatives per K and per Pa, as for the seawater function.
//!
//! The constants are in `src/generated/ice.rs` (written by the generator; do not edit it). This
//! row adds the one line `pub(crate) mod ice;` to `src/generated.rs`, where its comment says.
//! The function, with the constants of `crate::generated::ice` (`ICE_G0`, `ICE_S0`,
//! `ICE_T1`, `ICE_R1`, `ICE_T2`, `ICE_R2`, complex values as (real, imaginary) pairs),
//! `TT = 273.16` K, `PT = 611.657` Pa, `T0` and `DBAR_TO_PA` of `crate::constants`:
//!
//! ```text
//! tau = (T0 + t) / TT,   d = DBAR_TO_PA * p / PT          (the pressure above P0, in units of PT)
//! g0(d)  = sum_k ICE_G0[k] d^k   (k = 0..4),   r2(d) = sum_k ICE_R2[k] d^k   (k = 0..2, complex)
//! F(tk, tau)  = (tk - tau) ln(tk - tau) + (tk + tau) ln(tk + tau) - 2 tk ln(tk) - tau^2 / tk
//! F'(tk, tau) = -ln(tk - tau) + ln(tk + tau) - 2 tau / tk
//! F''(tk, tau) = 1 / (tk - tau) + 1 / (tk + tau) - 2 / tk
//! g    = g0 - ICE_S0 * TT * tau + TT * Re(r1 F(t1, tau) + r2 F(t2, tau))
//! g_t  = -ICE_S0 + Re(r1 F'(t1) + r2 F'(t2))
//! g_tt = Re(r1 F''(t1) + r2 F''(t2)) / TT
//! g_p  = g0'(d) / PT + TT * Re(r2'(d) F(t2)) / PT
//! g_tp = Re(r2'(d) F'(t2)) / PT
//! g_pp = g0''(d) / PT^2 + TT * Re(r2''(d) F(t2)) / PT^2
//! rho_ice = 1 / g_p
//! ```
//!
//! (`'` on `g0` and `r2` is the derivative with respect to `d`.) Write a small private complex
//! type in this file (add, sub, mul, div, and `ln(z) = ln(hypot(re, im)) + i atan2(im, re)`
//! with `Float::hypot` and `Float::atan2`); no allocation. Fixture rows: `k = 16`.

use crate::constants::{DBAR_TO_PA, P0, T0};
use crate::error::{Error, check_finite, check_non_negative, invalid, value};
use crate::float::{Float, from_u32, powu};
use crate::generated::ice::{ICE_G0, ICE_R1, ICE_R2, ICE_S0, ICE_T1, ICE_T2};
use crate::solve::newton;
use crate::uncertain::{
    Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning, WarningKind,
    check_correlation, check_std_devs, propagate_call, std_from_gradient, u_call,
};

/// A complex number for the analytic ice terms.
#[derive(Clone, Copy)]
struct Complex<T> {
    re: T,
    im: T,
}

impl<T: Float> Complex<T> {
    fn pair((re, im): (f64, f64)) -> Self {
        Self {
            re: T::from_f64(re),
            im: T::from_f64(im),
        }
    }

    fn real(re: T) -> Self {
        Self { re, im: T::ZERO }
    }

    fn add(self, rhs: Self) -> Self {
        Self {
            re: self.re + rhs.re,
            im: self.im + rhs.im,
        }
    }

    fn sub(self, rhs: Self) -> Self {
        Self {
            re: self.re - rhs.re,
            im: self.im - rhs.im,
        }
    }

    fn mul(self, rhs: Self) -> Self {
        Self {
            re: self.re * rhs.re - self.im * rhs.im,
            im: self.re * rhs.im + self.im * rhs.re,
        }
    }

    fn scale(self, factor: T) -> Self {
        Self {
            re: self.re * factor,
            im: self.im * factor,
        }
    }

    fn div(self, rhs: Self) -> Self {
        let norm = rhs.re * rhs.re + rhs.im * rhs.im;
        Self {
            re: (self.re * rhs.re + self.im * rhs.im) / norm,
            im: (self.im * rhs.re - self.re * rhs.im) / norm,
        }
    }

    fn ln(self) -> Self {
        Self {
            re: self.re.hypot(self.im).ln(),
            im: self.im.atan2(self.re),
        }
    }
}

/// The temperature basis F and its first three derivatives with respect to tau (the third one is for the exact derivatives of the uncertain forms).
fn basis<T: Float>(tk: Complex<T>, tau: T, nt: u32) -> Complex<T> {
    let a = tk.sub(Complex::real(tau));
    let b = tk.add(Complex::real(tau));
    let one = Complex::real(T::ONE);
    match nt {
        0 => a
            .mul(a.ln())
            .add(b.mul(b.ln()))
            .sub(tk.mul(tk.ln()).scale(T::TWO))
            .sub(Complex::real(tau * tau).div(tk)),
        1 => b.ln().sub(a.ln()).sub(Complex::real(T::TWO * tau).div(tk)),
        2 => one.div(a).add(one.div(b)).sub(one.div(tk).scale(T::TWO)),
        _ => one.div(a.mul(a)).sub(one.div(b.mul(b))),
    }
}

/// The pressure polynomial g0 or its derivative with respect to d.
fn pressure_polynomial<T: Float>(d: T, np: u32) -> T {
    let mut sum = T::ZERO;
    for (k, c) in (0_u32..).zip(ICE_G0) {
        if k >= np {
            let factor = match np {
                0 => T::ONE,
                1 => from_u32(k),
                _ => from_u32(k * (k - 1)),
            };
            sum = sum + T::from_f64(c) * factor * powu(d, k - np);
        }
    }
    sum
}

/// The derivative `(nt, np)` without checks; callers validate the order, t and p.
pub(crate) fn gibbs_ice_unchecked<T: Float>(nt: u32, np: u32, t: T, p: T) -> T {
    // The Gibbs value near zero Celsius cancels large terms. Evaluate f32 inputs
    // in f64 before rounding the result to preserve relative accuracy there.
    if T::MANTISSA_DIGITS < f64::MANTISSA_DIGITS {
        return T::from_f64(gibbs_ice_unchecked(nt, np, t.to_f64(), p.to_f64()));
    }
    let tt = T::from_f64(273.16);
    let pt = T::from_f64(611.657);
    let tau = (T::from_f64(T0) + t) / tt;
    let d = T::from_f64(DBAR_TO_PA) * p / pt;
    let [r20, r21, r22] = ICE_R2.map(Complex::<T>::pair);
    let r2 = match np {
        0 => r20.add(r21.scale(d)).add(r22.scale(d * d)),
        1 => r21.add(r22.scale(T::TWO * d)),
        _ => r22.scale(T::TWO),
    };
    let mut thermal = r2.mul(basis(Complex::pair(ICE_T2), tau, nt));
    if np == 0 {
        thermal = Complex::pair(ICE_R1)
            .mul(basis(Complex::pair(ICE_T1), tau, nt))
            .add(thermal);
    }
    let mut result = match nt {
        0 => tt * thermal.re,
        1 => thermal.re,
        2 => thermal.re / tt,
        _ => thermal.re / (tt * tt),
    };
    if nt == 0 {
        result = pressure_polynomial(d, np) + result;
    }
    if np == 0 {
        let s0 = T::from_f64(ICE_S0);
        result = match nt {
            0 => result - s0 * tt * tau,
            1 => result - s0,
            _ => result,
        };
    }
    result / powu(pt, np)
}

/// Gives the specific Gibbs energy of ice Ih, or one of its derivatives `(nt, np)`. Use it for an
/// ice property that has no function of its own.
///
/// # Usage
///
/// Use for ice Gibbs energy (`nt = np = 0`) or derivatives; [`rho_ice`] gives density.
/// `nt`, `np` are temperature and pressure orders, with sum at most 2.
/// Result units are J/kg divided by K^nt Pa^np; pressure derivatives are per Pa.
/// `t` is temperature in degrees C (ITS-90, finite); `p` is sea pressure in dbar
/// (finite, at least 0). Fixtures cover t -30 to 0 and p 0 to 10000.
/// Do not pass kelvin or absolute pressure; these are properties of ice Ih.
///
/// # Errors
///
/// [`Error::InvalidInput`] naming `"order"` if `nt + np > 2`, then `"t"` for a
/// nonfinite temperature, then `"p"` for nonfinite or negative pressure.
/// [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{gibbs_ice, rho_ice};
/// let volume = gibbs_ice(0, 1, 0.0_f64, 0.0).unwrap();
/// assert_eq!(1.0 / volume, rho_ice(0.0_f64, 0.0).unwrap());
/// ```
///
/// # How it fits
///
/// [`rho_ice`] is `1 / g_p` of this function. [`gibbs`](crate::gibbs()) is the same
/// for seawater. Background: [Ice Ih](https://en.wikipedia.org/wiki/Ice_Ih).
///
/// # See also
///
/// - [`rho_ice`]: reciprocal of the first pressure derivative.
/// - [`crate::gibbs()`]: seawater Gibbs function.
///
/// # Specification
/// Spec `spec/ice.yaml` range note (the function group): nt + np <= 2 (else `InvalidInput` order); t finite; p finite and >= 0; fixtures: t -30 to 0 degrees C, p 0 to 10^4 dbar
/// Input units: `nt` integer order; `np` integer order; `t` degrees C (ITS-90); `p` sea dbar. Result units: J/kg / (K^nt Pa^np).
/// Citations: IAPWS-06 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: the ice Gibbs derivative is evaluated in f64, then rounded once to f32.
///
/// # References
/// Method: `docs/methods/ice.md#gibbs_ice` (kind: published).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
///
/// Status: the sources are not complete yet (no read source; fitted coefficients of the ice Gibbs function cannot be derived).
pub fn gibbs_ice<T: Float>(nt: u32, np: u32, t: T, p: T) -> Result<T, Error> {
    if nt > 2 || np > 2 || nt + np > 2 {
        return Err(invalid("order", "nt + np must be at most 2"));
    }
    check_finite("t", t)?;
    check_non_negative("p", p)?;
    value(gibbs_ice_unchecked(nt, np, t, p))
}

/// The gradient `[d/dt, d/dp]` of [`gibbs_ice`] of order `(nt, np)`, with `p` in dbar. The
/// plain result is per Pa, so the `p` derivative is scaled by `DBAR_TO_PA`.
fn gibbs_gradient(nt: u32, np: u32, t: f64, p: f64) -> [f64; 2] {
    [
        gibbs_ice_order3(nt + 1, np, t, p),
        DBAR_TO_PA * gibbs_ice_order3(nt, np + 1, t, p),
    ]
}

/// Gives [`gibbs_ice`] with a standard deviation, from one [`Measured`] for each of `t` and `p`.
/// The value has the same bits as the plain result; it is the Gibbs energy of ice Ih (or one of
/// its derivatives `(nt, np)`), in J/kg divided by K^nt Pa^np. The `std_dev` is calculated in
/// `f64` with exact derivatives and rounded once. The warning `near_limit` names `p` when
/// `p - 2 std_dev` is below 0.
///
/// # Usage
///
/// Use it when `t` (degrees C; its `std_dev` is a temperature difference) and `p` (sea dbar) are
/// measured numbers. The orders `nt` and `np` are integers and stay plain.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`gibbs_ice`]; [`UncertainError::Unavailable`]
/// when the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::{gibbs_ice, gibbs_ice_u};
/// use ricemath_teos10::uncertain::Measured;
/// let t = Measured::new(-10.0_f64, 0.1).unwrap();
/// let r = gibbs_ice_u(0, 0, t, Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), gibbs_ice(0, 0, -10.0_f64, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`gibbs_ice_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`gibbs_ice`]: the plain call.
///
/// # References
/// Same method and sources as `gibbs_ice`.
/// Status: the sources are not complete yet (same as `gibbs_ice`, which is incomplete).
pub fn gibbs_ice_u<T: Float>(
    nt: u32,
    np: u32,
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = gibbs_ice(nt, np, t.value(), p.value())?;
    finish_u(
        plain,
        [t.value(), p.value()],
        [t.std_dev(), p.std_dev()],
        [false, true],
        ["t", "p"],
        |v| gibbs_gradient(nt, np, v[0], v[1]),
    )
}

/// Gives [`gibbs_ice`] with its gradient for arrays of value and `std_dev` `[t, p]` and an optional
/// correlation matrix. The gradient holds both partial derivatives (per degree C and per dbar),
/// also of an exact input.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradient.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::gibbs_ice_propagate;
/// let r = gibbs_ice_propagate(0, 0, [-10.0_f64, 1000.0], [0.1, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[1].is_finite());
/// ```
///
/// # See also
///
/// - [`gibbs_ice_u`]: one measured number for each input.
/// - [`gibbs_ice`]: the plain call.
///
/// # References
/// Same method and sources as `gibbs_ice`.
/// Status: the sources are not complete yet (same as `gibbs_ice`, which is incomplete).
pub fn gibbs_ice_propagate<T: Float>(
    nt: u32,
    np: u32,
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = gibbs_ice(nt, np, value[0], value[1])?;
    finish_propagate(
        plain,
        value,
        std_dev,
        correlation,
        [false, true],
        ["t", "p"],
        |v| gibbs_gradient(nt, np, v[0], v[1]),
    )
}

/// Gives the density of ice Ih in kg/m^3, `rho = 1 / g_p`. Use it to see how much ice floats above
/// the water.
///
/// # Usage
///
/// Use for ice Ih density; [`crate::rho_t`] gives liquid seawater density.
/// `t` is temperature in degrees C (ITS-90, finite); `p` is sea pressure in dbar
/// (finite, at least 0). Fixtures cover t -30 to 0 and p 0 to 10000.
/// Do not pass kelvin or absolute pressure; these are properties of ice Ih.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `t`, then nonfinite or negative `p`.
/// [`Error::NoValue`] if the reciprocal volume is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{rho_ice, gibbs_ice};
/// let density = rho_ice(0.0_f64, 0.0).unwrap();
/// assert_eq!(density, 1.0 / gibbs_ice(0, 1, 0.0_f64, 0.0).unwrap());
/// ```
///
/// # How it fits
///
/// [`gibbs_ice`] gives the Gibbs energy that this value comes from.
/// [`rho_t`](crate::rho_t) gives the density of the liquid. Background: [Ice
/// Ih](https://en.wikipedia.org/wiki/Ice_Ih).
///
/// # See also
///
/// - [`gibbs_ice`]: ice energy and derivatives.
/// - [`crate::rho_t`]: liquid seawater density.
///
/// # Specification
/// Spec `spec/ice.yaml` range note (the function group): nt + np <= 2 (else `InvalidInput` order); t finite; p finite and >= 0; fixtures: t -30 to 0 degrees C, p 0 to 10^4 dbar
/// Input units: `t` degrees C (ITS-90); `p` sea dbar. Result units: kg/m^3.
/// Citations: IAPWS-06 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: outer arithmetic and iterations use f32; each ice Gibbs derivative uses f64 followed by one rounding to f32.
///
/// # References
/// Method: `docs/methods/ice.md#rho_ice` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
pub fn rho_ice<T: Float>(t: T, p: T) -> Result<T, Error> {
    check_finite("t", t)?;
    check_non_negative("p", p)?;
    value(T::ONE / gibbs_ice_unchecked(0, 1, t, p))
}

// The property functions: `t` finite in degrees C, sea pressure `p` finite and >= 0 in dbar;
// fixtures cover -40 to 0 degrees C and 0 to 10000 dbar.

/// Checks `t`, then `p`, as [`rho_ice`] does.
fn check_inputs<T: Float>(t: T, p: T) -> Result<(), Error> {
    check_finite("t", t)?;
    check_non_negative("p", p)
}

/// The absolute temperature `T0 + t` in K.
fn kelvin<T: Float>(t: T) -> T {
    T::from_f64(T0) + t
}

/// The specific enthalpy `g - (T0 + t) g_t` without checks.
fn enthalpy_unchecked<T: Float>(t: T, p: T) -> T {
    gibbs_ice_unchecked(0, 0, t, p) - kelvin(t) * gibbs_ice_unchecked(1, 0, t, p)
}

/// The specific entropy of ice Ih, `-g_t`. In J/(kg K).
///
/// # Usage
///
/// Use to obtain specific entropy of ice Ih from temperature and sea pressure.
///
/// # Errors
/// [`Error::InvalidInput`] for `t`, then `p`; [`Error::NoValue`].
///
/// # Examples
/// ```
/// use ricemath_teos10::ice::entropy_ice;
/// assert!(entropy_ice(-10.0_f64, 1000.0).unwrap() < 0.0);
/// ```
///
/// # See also
///
/// [`gibbs_ice`].
///
/// # Specification
/// Spec `spec/ice_props.yaml` range note (the function group): t finite; p finite and >= 0 (else `InvalidInput` with the name); fixtures: t -40 to 0 degrees C, p 0 to 10^4 dbar
/// Input units: `t` degrees C (ITS-90); `p` sea dbar. Result units: J/(kg K).
/// Citations: IAPWS-06 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: outer arithmetic and iterations use f32; each ice Gibbs derivative uses f64 followed by one rounding to f32.
///
/// # References
/// Method: `docs/methods/ice.md#entropy_ice` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
pub fn entropy_ice<T: Float>(t: T, p: T) -> Result<T, Error> {
    check_inputs(t, p)?;
    value(-gibbs_ice_unchecked(1, 0, t, p))
}

/// The specific enthalpy of ice Ih, `g - (T0 + t) g_t`. In J/kg.
///
/// # Usage
///
/// Use to obtain specific enthalpy of ice Ih from temperature and sea pressure.
///
/// # Errors
/// [`Error::InvalidInput`] for `t`, then `p`; [`Error::NoValue`].
///
/// # Examples
/// ```
/// use ricemath_teos10::ice::enthalpy_ice;
/// assert!(enthalpy_ice(-10.0_f64, 1000.0).unwrap() < 0.0);
/// ```
///
/// # See also
///
/// [`internal_energy_ice`].
///
/// # Specification
/// Spec `spec/ice_props.yaml` range note (the function group): t finite; p finite and >= 0 (else `InvalidInput` with the name); fixtures: t -40 to 0 degrees C, p 0 to 10^4 dbar
/// Input units: `t` degrees C (ITS-90); `p` sea dbar. Result units: J/kg.
/// Citations: IAPWS-06 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: outer arithmetic and iterations use f32; each ice Gibbs derivative uses f64 followed by one rounding to f32.
///
/// # References
/// Method: `docs/methods/ice.md#enthalpy_ice` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
pub fn enthalpy_ice<T: Float>(t: T, p: T) -> Result<T, Error> {
    check_inputs(t, p)?;
    value(enthalpy_unchecked(t, p))
}

/// The specific internal energy of ice Ih, `h - (P0 + 10^4 p) g_p`. In J/kg.
///
/// # Usage
///
/// Use to obtain specific internal energy of ice Ih from temperature and pressure.
///
/// # Errors
/// [`Error::InvalidInput`] for `t`, then `p`; [`Error::NoValue`].
///
/// # Examples
/// ```
/// use ricemath_teos10::ice::internal_energy_ice;
/// assert!(internal_energy_ice(-10.0_f64, 1000.0).unwrap() < 0.0);
/// ```
///
/// # See also
///
/// [`enthalpy_ice`].
///
/// # Specification
/// Spec `spec/ice_props.yaml` range note (the function group): t finite; p finite and >= 0 (else `InvalidInput` with the name); fixtures: t -40 to 0 degrees C, p 0 to 10^4 dbar
/// Input units: `t` degrees C (ITS-90); `p` sea dbar. Result units: J/kg.
/// Citations: IAPWS-06 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: outer arithmetic and iterations use f32; each ice Gibbs derivative uses f64 followed by one rounding to f32.
///
/// # References
/// Method: `docs/methods/ice.md#internal_energy_ice` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
pub fn internal_energy_ice<T: Float>(t: T, p: T) -> Result<T, Error> {
    check_inputs(t, p)?;
    let pressure = T::from_f64(P0) + T::from_f64(DBAR_TO_PA) * p;
    value(enthalpy_unchecked(t, p) - pressure * gibbs_ice_unchecked(0, 1, t, p))
}

/// The isobaric heat capacity of ice Ih, `-(T0 + t) g_tt`. In J/(kg K).
///
/// # Usage
///
/// Use to obtain the heat capacity of ice Ih at constant sea pressure.
///
/// # Errors
/// [`Error::InvalidInput`] for `t`, then `p`; [`Error::NoValue`].
///
/// # Examples
/// ```
/// use ricemath_teos10::ice::cp_ice;
/// assert!(cp_ice(-10.0_f64, 1000.0).unwrap() > 0.0);
/// ```
///
/// # See also
///
/// [`enthalpy_ice`].
///
/// # Specification
/// Spec `spec/ice_props.yaml` range note (the function group): t finite; p finite and >= 0 (else `InvalidInput` with the name); fixtures: t -40 to 0 degrees C, p 0 to 10^4 dbar
/// Input units: `t` degrees C (ITS-90); `p` sea dbar. Result units: J/(kg K).
/// Citations: IAPWS-06 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: outer arithmetic and iterations use f32; each ice Gibbs derivative uses f64 followed by one rounding to f32.
///
/// # References
/// Method: `docs/methods/ice.md#cp_ice` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
pub fn cp_ice<T: Float>(t: T, p: T) -> Result<T, Error> {
    check_inputs(t, p)?;
    value(-kelvin(t) * gibbs_ice_unchecked(2, 0, t, p))
}

/// The specific volume of ice Ih, `g_p`. In m^3/kg.
///
/// # Usage
///
/// Use to obtain specific volume of ice Ih from temperature and sea pressure.
///
/// # Errors
/// [`Error::InvalidInput`] for `t`, then `p`; [`Error::NoValue`].
///
/// # Examples
/// ```
/// use ricemath_teos10::ice::specvol_ice;
/// assert!((0.001..0.0012).contains(&specvol_ice(-10.0_f64, 1000.0).unwrap()));
/// ```
///
/// # See also
///
/// [`rho_ice`].
///
/// # Specification
/// Spec `spec/ice_props.yaml` range note (the function group): t finite; p finite and >= 0 (else `InvalidInput` with the name); fixtures: t -40 to 0 degrees C, p 0 to 10^4 dbar
/// Input units: `t` degrees C (ITS-90); `p` sea dbar. Result units: m^3/kg.
/// Citations: IAPWS-06 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: outer arithmetic and iterations use f32; each ice Gibbs derivative uses f64 followed by one rounding to f32.
///
/// # References
/// Method: `docs/methods/ice.md#specvol_ice` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
pub fn specvol_ice<T: Float>(t: T, p: T) -> Result<T, Error> {
    check_inputs(t, p)?;
    value(gibbs_ice_unchecked(0, 1, t, p))
}

/// The thermal expansion coefficient of ice Ih with respect to in-situ
/// temperature, `g_tp / g_p`. In 1/K.
///
/// # Usage
///
/// Use to obtain thermal expansion of ice Ih with respect to in-situ temperature.
///
/// # Errors
/// [`Error::InvalidInput`] for `t`, then `p`; [`Error::NoValue`].
///
/// # Examples
/// ```
/// use ricemath_teos10::ice::alpha_wrt_t_ice;
/// assert!(alpha_wrt_t_ice(-10.0_f64, 1000.0).unwrap() > 0.0);
/// ```
///
/// # See also
///
/// [`specvol_ice`].
///
/// # Specification
/// Spec `spec/ice_props.yaml` range note (the function group): t finite; p finite and >= 0 (else `InvalidInput` with the name); fixtures: t -40 to 0 degrees C, p 0 to 10^4 dbar
/// Input units: `t` degrees C (ITS-90); `p` sea dbar. Result units: 1/K.
/// Citations: IAPWS-06 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: outer arithmetic and iterations use f32; each ice Gibbs derivative uses f64 followed by one rounding to f32.
///
/// # References
/// Method: `docs/methods/ice.md#alpha_wrt_t_ice` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
pub fn alpha_wrt_t_ice<T: Float>(t: T, p: T) -> Result<T, Error> {
    check_inputs(t, p)?;
    value(gibbs_ice_unchecked(1, 1, t, p) / gibbs_ice_unchecked(0, 1, t, p))
}

/// The isothermal compressibility of ice Ih, `-g_pp / g_p`. In 1/Pa.
///
/// # Usage
///
/// Use to obtain isothermal compressibility of ice Ih from temperature and pressure.
///
/// # Errors
/// [`Error::InvalidInput`] for `t`, then `p`; [`Error::NoValue`].
///
/// # Examples
/// ```
/// use ricemath_teos10::ice::kappa_t_ice;
/// assert!(kappa_t_ice(-10.0_f64, 1000.0).unwrap() > 0.0);
/// ```
///
/// # See also
///
/// [`specvol_ice`].
///
/// # Specification
/// Spec `spec/ice_props.yaml` range note (the function group): t finite; p finite and >= 0 (else `InvalidInput` with the name); fixtures: t -40 to 0 degrees C, p 0 to 10^4 dbar
/// Input units: `t` degrees C (ITS-90); `p` sea dbar. Result units: 1/Pa.
/// Citations: IAPWS-06 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: outer arithmetic and iterations use f32; each ice Gibbs derivative uses f64 followed by one rounding to f32.
///
/// # References
/// Method: `docs/methods/ice.md#kappa_t_ice` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
pub fn kappa_t_ice<T: Float>(t: T, p: T) -> Result<T, Error> {
    check_inputs(t, p)?;
    value(-gibbs_ice_unchecked(0, 2, t, p) / gibbs_ice_unchecked(0, 1, t, p))
}

/// The potential temperature of ice Ih at the sea pressure 0: the root `x` of
/// `g_t(x, 0) = g_t(t, p)`, by Newton steps from `t`. In degrees C.
///
/// # Usage
///
/// Use to refer ice temperature adiabatically to sea pressure zero.
///
/// # Errors
/// [`Error::InvalidInput`] for `t`, then `p`; [`Error::NoValue`] or [`Error::NoConvergence`] from the iteration.
///
/// # Examples
/// ```
/// use ricemath_teos10::ice::pt0_from_t_ice;
/// assert!(pt0_from_t_ice(-10.0_f64, 1000.0).unwrap() < -10.0);
/// ```
///
/// # See also
///
/// [`entropy_ice`].
///
/// # Specification
/// Spec `spec/ice_props.yaml` range note (the function group): t finite; p finite and >= 0 (else `InvalidInput` with the name); fixtures: t -40 to 0 degrees C, p 0 to 10^4 dbar
/// Input units: `t` degrees C (ITS-90); `p` sea dbar. Result units: degrees C (ITS-90).
/// Citations: IAPWS-06 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: outer arithmetic and iterations use f32; each ice Gibbs derivative uses f64 followed by one rounding to f32.
///
/// # References
/// Method: `docs/methods/ice.md#pt0_from_t_ice` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
pub fn pt0_from_t_ice<T: Float>(t: T, p: T) -> Result<T, Error> {
    check_inputs(t, p)?;
    let target = gibbs_ice_unchecked(1, 0, t, p);
    let root = newton(
        |x| {
            Ok((
                gibbs_ice_unchecked(1, 0, x, T::ZERO) - target,
                gibbs_ice_unchecked(2, 0, x, T::ZERO),
            ))
        },
        t,
    )?;
    value(root)
}

/// Isentropic compressibility of ice Ih, `(g_tp² - g_tt g_pp)/(g_p g_tt)`, in 1/Pa.
/// # Usage
/// Evaluate the adiabatic pressure response of ice.
/// # Errors
/// [`Error::InvalidInput`] for `t`, then `p`; [`Error::NoValue`] for a nonfinite result.
/// # Examples
/// ```
/// use ricemath_teos10::ice::kappa_ice;
/// assert!(kappa_ice(-10.0_f64, 1000.0).unwrap() > 0.0);
/// ```
/// # See also
/// [`kappa_t_ice`].
///
/// # Specification
/// Spec `spec/ice_props2.yaml` range note (the function group): finite temperatures in degrees C; finite nonnegative sea pressures in dbar; `InvalidInput` in argument order as `rho_ice` (pt0 is checked as t); fixture grid -40 to 0 degrees C, 0 to 10000 dbar, `p_ref` 0 and 2000 dbar
/// Input units: `t` degrees C (ITS-90); `p` sea dbar. Result units: 1/Pa.
/// Citations: IAPWS-06 (read: none; locator: "missing").
/// f32: outer arithmetic and iterations use f32; each ice Gibbs derivative uses f64 followed by one rounding to f32.
///
/// # References
/// Method: `docs/methods/ice.md#kappa_ice` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
pub fn kappa_ice<T: Float>(t: T, p: T) -> Result<T, Error> {
    check_inputs(t, p)?;
    let gp = gibbs_ice_unchecked(0, 1, t, p);
    let gtt = gibbs_ice_unchecked(2, 0, t, p);
    let gtp = gibbs_ice_unchecked(1, 1, t, p);
    let gpp = gibbs_ice_unchecked(0, 2, t, p);
    value((gtp * gtp - gtt * gpp) / (gp * gtt))
}

/// Sound speed of ice Ih, `g_p sqrt(g_tt/(g_tp² - g_tt g_pp))`, in m/s.
/// # Usage
/// Evaluate the speed of an adiabatic pressure disturbance.
/// # Errors
/// [`Error::InvalidInput`] for `t`, then `p`; [`Error::NoValue`] for a nonfinite result.
/// # Examples
/// ```
/// use ricemath_teos10::ice::sound_speed_ice;
/// assert!(sound_speed_ice(-10.0_f64, 1000.0).unwrap() > 0.0);
/// ```
/// # See also
/// [`kappa_ice`].
///
/// # Specification
/// Spec `spec/ice_props2.yaml` range note (the function group): finite temperatures in degrees C; finite nonnegative sea pressures in dbar; `InvalidInput` in argument order as `rho_ice` (pt0 is checked as t); fixture grid -40 to 0 degrees C, 0 to 10000 dbar, `p_ref` 0 and 2000 dbar
/// Input units: `t` degrees C (ITS-90); `p` sea dbar. Result units: m/s.
/// Citations: IAPWS-06 (read: none; locator: "missing").
/// f32: outer arithmetic and iterations use f32; each ice Gibbs derivative uses f64 followed by one rounding to f32.
///
/// # References
/// Method: `docs/methods/ice.md#sound_speed_ice` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
pub fn sound_speed_ice<T: Float>(t: T, p: T) -> Result<T, Error> {
    check_inputs(t, p)?;
    let gp = gibbs_ice_unchecked(0, 1, t, p);
    let gtt = gibbs_ice_unchecked(2, 0, t, p);
    let gtp = gibbs_ice_unchecked(1, 1, t, p);
    let gpp = gibbs_ice_unchecked(0, 2, t, p);
    value(gp * (gtt / (gtp * gtp - gtt * gpp)).sqrt())
}

/// Adiabatic lapse rate of ice Ih, `-g_tp/g_tt`, in K/Pa.
/// # Usage
/// Evaluate the temperature response to adiabatic compression.
/// # Errors
/// [`Error::InvalidInput`] for `t`, then `p`; [`Error::NoValue`] for a nonfinite result.
/// # Examples
/// ```
/// use ricemath_teos10::ice::adiabatic_lapse_rate_ice;
/// assert!(adiabatic_lapse_rate_ice(-10.0_f64, 1000.0).unwrap() > 0.0);
/// ```
/// # See also
/// [`pt_from_t_ice`].
///
/// # Specification
/// Spec `spec/ice_props2.yaml` range note (the function group): finite temperatures in degrees C; finite nonnegative sea pressures in dbar; `InvalidInput` in argument order as `rho_ice` (pt0 is checked as t); fixture grid -40 to 0 degrees C, 0 to 10000 dbar, `p_ref` 0 and 2000 dbar
/// Input units: `t` degrees C (ITS-90); `p` sea dbar. Result units: K/Pa.
/// Citations: IAPWS-06 (read: none; locator: "missing").
/// f32: outer arithmetic and iterations use f32; each ice Gibbs derivative uses f64 followed by one rounding to f32.
///
/// # References
/// Method: `docs/methods/ice.md#adiabatic_lapse_rate_ice` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
pub fn adiabatic_lapse_rate_ice<T: Float>(t: T, p: T) -> Result<T, Error> {
    check_inputs(t, p)?;
    value(-gibbs_ice_unchecked(1, 1, t, p) / gibbs_ice_unchecked(2, 0, t, p))
}

/// Pressure coefficient of ice Ih, `-g_tp/g_pp`, in Pa/K.
/// # Usage
/// Evaluate the pressure response to warming at constant volume.
/// # Errors
/// [`Error::InvalidInput`] for `t`, then `p`; [`Error::NoValue`] for a nonfinite result.
/// # Examples
/// ```
/// use ricemath_teos10::ice::pressure_coefficient_ice;
/// assert!(pressure_coefficient_ice(-10.0_f64, 1000.0).unwrap() > 0.0);
/// ```
/// # See also
/// [`alpha_wrt_t_ice`].
///
/// # Specification
/// Spec `spec/ice_props2.yaml` range note (the function group): finite temperatures in degrees C; finite nonnegative sea pressures in dbar; `InvalidInput` in argument order as `rho_ice` (pt0 is checked as t); fixture grid -40 to 0 degrees C, 0 to 10000 dbar, `p_ref` 0 and 2000 dbar
/// Input units: `t` degrees C (ITS-90); `p` sea dbar. Result units: Pa/K.
/// Citations: IAPWS-06 (read: none; locator: "missing").
/// f32: outer arithmetic and iterations use f32; each ice Gibbs derivative uses f64 followed by one rounding to f32.
///
/// # References
/// Method: `docs/methods/ice.md#pressure_coefficient_ice` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
pub fn pressure_coefficient_ice<T: Float>(t: T, p: T) -> Result<T, Error> {
    check_inputs(t, p)?;
    value(-gibbs_ice_unchecked(1, 1, t, p) / gibbs_ice_unchecked(0, 2, t, p))
}

/// Specific Helmholtz energy of ice Ih, `g - (P0 + DBAR_TO_PA p) g_p`, in J/kg.
/// # Usage
/// Evaluate ice energy using absolute pressure in the pressure-volume term.
/// # Errors
/// [`Error::InvalidInput`] for `t`, then `p`; [`Error::NoValue`] for a nonfinite result.
/// # Examples
/// ```
/// use ricemath_teos10::ice::helmholtz_energy_ice;
/// assert!(helmholtz_energy_ice(-10.0_f64, 1000.0).unwrap().is_finite());
/// ```
/// # See also
/// [`internal_energy_ice`].
///
/// # Specification
/// Spec `spec/ice_props2.yaml` range note (the function group): finite temperatures in degrees C; finite nonnegative sea pressures in dbar; `InvalidInput` in argument order as `rho_ice` (pt0 is checked as t); fixture grid -40 to 0 degrees C, 0 to 10000 dbar, `p_ref` 0 and 2000 dbar
/// Input units: `t` degrees C (ITS-90); `p` sea dbar. Result units: J/kg.
/// Citations: IAPWS-06 (read: none; locator: "missing").
/// f32: outer arithmetic and iterations use f32; each ice Gibbs derivative uses f64 followed by one rounding to f32.
///
/// # References
/// Method: `docs/methods/ice.md#helmholtz_energy_ice` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
pub fn helmholtz_energy_ice<T: Float>(t: T, p: T) -> Result<T, Error> {
    check_inputs(t, p)?;
    let pressure = T::from_f64(P0) + T::from_f64(DBAR_TO_PA) * p;
    value(gibbs_ice_unchecked(0, 0, t, p) - pressure * gibbs_ice_unchecked(0, 1, t, p))
}

/// Chemical potential of water in ice Ih, `g`, in J/kg.
/// # Usage
/// Evaluate the ice chemical potential for phase equilibrium.
/// # Errors
/// [`Error::InvalidInput`] for `t`, then `p`; [`Error::NoValue`] for a nonfinite result.
/// # Examples
/// ```
/// use ricemath_teos10::ice::chem_potential_water_ice;
/// assert!(chem_potential_water_ice(-10.0_f64, 1000.0).unwrap().is_finite());
/// ```
/// # See also
/// [`gibbs_ice`].
///
/// # Specification
/// Spec `spec/ice_props2.yaml` range note (the function group): finite temperatures in degrees C; finite nonnegative sea pressures in dbar; `InvalidInput` in argument order as `rho_ice` (pt0 is checked as t); fixture grid -40 to 0 degrees C, 0 to 10000 dbar, `p_ref` 0 and 2000 dbar
/// Input units: `t` degrees C (ITS-90); `p` sea dbar. Result units: J/kg.
/// Citations: IAPWS-06 (read: none; locator: "missing").
/// f32: outer arithmetic and iterations use f32; each ice Gibbs derivative uses f64 followed by one rounding to f32.
///
/// # References
/// Method: `docs/methods/ice.md#chem_potential_water_ice` (kind: definition).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
pub fn chem_potential_water_ice<T: Float>(t: T, p: T) -> Result<T, Error> {
    check_inputs(t, p)?;
    value(gibbs_ice_unchecked(0, 0, t, p))
}

/// Potential temperature of ice Ih at `p_ref`, in degrees C.
/// Solves `g_t(x, p_ref) = g_t(t, p)` by Newton steps starting at `t`; pressures in dbar.
/// # Usage
/// Refer ice temperature adiabatically to a chosen sea pressure.
/// # Errors
/// [`Error::InvalidInput`] for `t`, `p`, then `p_ref`; [`Error::NoValue`] or [`Error::NoConvergence`].
/// # Examples
/// ```
/// use ricemath_teos10::ice::pt_from_t_ice;
/// assert!(pt_from_t_ice(-10.0_f64, 1000.0, 0.0).unwrap() < -10.0);
/// ```
/// # See also
/// [`pt0_from_t_ice`].
///
/// # Specification
/// Spec `spec/ice_props2.yaml` range note (the function group): finite temperatures in degrees C; finite nonnegative sea pressures in dbar; `InvalidInput` in argument order as `rho_ice` (pt0 is checked as t); fixture grid -40 to 0 degrees C, 0 to 10000 dbar, `p_ref` 0 and 2000 dbar
/// Input units: `t` degrees C (ITS-90); `p` sea dbar; `p_ref` sea dbar. Result units: degrees C (ITS-90).
/// Citations: IAPWS-06 (read: none; locator: "missing").
/// f32: outer arithmetic and iterations use f32; each ice Gibbs derivative uses f64 followed by one rounding to f32.
///
/// # References
/// Method: `docs/methods/ice.md#pt_from_t_ice` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
pub fn pt_from_t_ice<T: Float>(t: T, p: T, p_ref: T) -> Result<T, Error> {
    check_inputs(t, p)?;
    check_non_negative("p_ref", p_ref)?;
    let target = gibbs_ice_unchecked(1, 0, t, p);
    value(newton(
        |x| {
            Ok((
                gibbs_ice_unchecked(1, 0, x, p_ref) - target,
                gibbs_ice_unchecked(2, 0, x, p_ref),
            ))
        },
        t,
    )?)
}

/// In-situ ice temperature from potential temperature `pt0` at zero sea pressure.
/// Solves `g_t(x, p) = g_t(pt0, 0)` from `pt0`; temperatures in degrees C, `p` in dbar.
/// # Usage
/// Recover ice temperature at the destination sea pressure.
/// # Errors
/// [`Error::InvalidInput`] for `t` (the `pt0` argument), then `p`; [`Error::NoValue`] or [`Error::NoConvergence`].
/// # Examples
/// ```
/// use ricemath_teos10::ice::t_from_pt0_ice;
/// assert!(t_from_pt0_ice(-10.0_f64, 1000.0).unwrap() > -10.0);
/// ```
/// # See also
/// [`pt0_from_t_ice`].
///
/// # Specification
/// Spec `spec/ice_props2.yaml` range note (the function group): finite temperatures in degrees C; finite nonnegative sea pressures in dbar; `InvalidInput` in argument order as `rho_ice` (pt0 is checked as t); fixture grid -40 to 0 degrees C, 0 to 10000 dbar, `p_ref` 0 and 2000 dbar
/// Input units: `pt0` degrees C (ITS-90); `p` sea dbar. Result units: degrees C (ITS-90).
/// Citations: IAPWS-06 (read: none; locator: "missing").
/// f32: outer arithmetic and iterations use f32; each ice Gibbs derivative uses f64 followed by one rounding to f32.
///
/// # References
/// Method: `docs/methods/ice.md#t_from_pt0_ice` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
pub fn t_from_pt0_ice<T: Float>(pt0: T, p: T) -> Result<T, Error> {
    check_inputs(pt0, p)?;
    pt_from_t_ice(pt0, T::ZERO, p)
}

// The uncertain forms. The derivatives of the plain functions are exact: each function is an
// expression of the ice Gibbs derivatives, differentiated with a small forward-mode type
// (`Dual`). The expressions have no comparison, so no branch can lose a derivative. The ice
// Gibbs function has no seam and no point without a slope in its range.

/// The derivative `(nt, np)` of the ice Gibbs function in `f64` for `nt + np <= 3`, per K and per
/// Pa (the order 3 is needed by the derivative of a function of the order 2).
fn gibbs_ice_order3(nt: u32, np: u32, t: f64, p: f64) -> f64 {
    let tt = 273.16_f64;
    let pt = 611.657_f64;
    let tau = (T0 + t) / tt;
    let d = DBAR_TO_PA * p / pt;
    let [r20, r21, r22] = ICE_R2.map(Complex::<f64>::pair);
    let r2 = match np {
        0 => r20.add(r21.scale(d)).add(r22.scale(d * d)),
        1 => r21.add(r22.scale(2.0 * d)),
        2 => r22.scale(2.0),
        _ => Complex::real(0.0),
    };
    let basis3 = |tk: Complex<f64>| {
        let one = Complex::real(1.0);
        let a = tk.sub(Complex::real(tau));
        let b = tk.add(Complex::real(tau));
        one.div(a.mul(a)).sub(one.div(b.mul(b)))
    };
    let f = |tk: Complex<f64>| {
        if nt >= 3 {
            basis3(tk)
        } else {
            basis(tk, tau, nt)
        }
    };
    let mut thermal = r2.mul(f(Complex::pair(ICE_T2)));
    if np == 0 {
        thermal = Complex::pair(ICE_R1)
            .mul(f(Complex::pair(ICE_T1)))
            .add(thermal);
    }
    let mut result = match nt {
        0 => tt * thermal.re,
        1 => thermal.re,
        2 => thermal.re / tt,
        _ => thermal.re / (tt * tt),
    };
    if nt == 0 {
        let mut poly = 0.0;
        for (k, c) in (0_u32..).zip(ICE_G0) {
            if k >= np {
                let mut factor = 1.0;
                for j in 0..np {
                    factor *= f64::from(k - j);
                }
                poly += c * factor * powu(d, k - np);
            }
        }
        result += poly;
    }
    if np == 0 {
        result = match nt {
            0 => result - ICE_S0 * tt * tau,
            1 => result - ICE_S0,
            _ => result,
        };
    }
    result / powu(pt, np)
}

/// A value with its derivative with respect to one input.
#[derive(Clone, Copy)]
struct Dual {
    v: f64,
    d: f64,
}

impl Dual {
    fn sub(self, o: Self) -> Self {
        Self {
            v: self.v - o.v,
            d: self.d - o.d,
        }
    }
    fn mul(self, o: Self) -> Self {
        Self {
            v: self.v * o.v,
            d: self.d * o.v + self.v * o.d,
        }
    }
    fn div(self, o: Self) -> Self {
        Self {
            v: self.v / o.v,
            d: (self.d * o.v - self.v * o.d) / (o.v * o.v),
        }
    }
    fn neg(self) -> Self {
        Self {
            v: -self.v,
            d: -self.d,
        }
    }
    fn sqrt(self) -> Self {
        let r = libm::sqrt(self.v);
        Self {
            v: r,
            d: self.d / (2.0 * r),
        }
    }
}

/// The plain functions of one `t` and one `p` that are expressions of the Gibbs derivatives.
#[derive(Clone, Copy)]
pub(crate) enum IceFn {
    Rho,
    Entropy,
    Enthalpy,
    InternalEnergy,
    Cp,
    Specvol,
    Alpha,
    KappaT,
    Kappa,
    Sound,
    Lapse,
    PressCoef,
    Helmholtz,
    Chem,
}

/// The derivative of the function with respect to input `x` (0 is `t`, 1 is `p` in dbar).
fn expr_derivative(kind: IceFn, x: usize, t: f64, p: f64) -> f64 {
    // The input p is in dbar and the derivative is per Pa: 1 dbar = 10^4 Pa.
    let g = |a: u32, b: u32| Dual {
        v: gibbs_ice_order3(a, b, t, p),
        d: if x == 0 {
            gibbs_ice_order3(a + 1, b, t, p)
        } else {
            DBAR_TO_PA * gibbs_ice_order3(a, b + 1, t, p)
        },
    };
    let kt = Dual {
        v: T0 + t,
        d: if x == 0 { 1.0 } else { 0.0 },
    };
    let pa = Dual {
        v: P0 + DBAR_TO_PA * p,
        d: if x == 1 { DBAR_TO_PA } else { 0.0 },
    };
    let one = Dual { v: 1.0, d: 0.0 };
    let enthalpy = || g(0, 0).sub(kt.mul(g(1, 0)));
    let r = match kind {
        IceFn::Rho => one.div(g(0, 1)),
        IceFn::Entropy => g(1, 0).neg(),
        IceFn::Enthalpy => enthalpy(),
        IceFn::InternalEnergy => enthalpy().sub(pa.mul(g(0, 1))),
        IceFn::Cp => kt.mul(g(2, 0)).neg(),
        IceFn::Specvol => g(0, 1),
        IceFn::Alpha => g(1, 1).div(g(0, 1)),
        IceFn::KappaT => g(0, 2).div(g(0, 1)).neg(),
        IceFn::Kappa => {
            let top = g(1, 1).mul(g(1, 1)).sub(g(2, 0).mul(g(0, 2)));
            top.div(g(0, 1).mul(g(2, 0)))
        }
        IceFn::Sound => {
            let top = g(1, 1).mul(g(1, 1)).sub(g(2, 0).mul(g(0, 2)));
            g(0, 1).mul(g(2, 0).div(top).sqrt())
        }
        IceFn::Lapse => g(1, 1).div(g(2, 0)).neg(),
        IceFn::PressCoef => g(1, 1).div(g(0, 2)).neg(),
        IceFn::Helmholtz => g(0, 0).sub(pa.mul(g(0, 1))),
        IceFn::Chem => g(0, 0),
    };
    r.d
}

/// The gradient `[d/dt, d/dp]` of a function of `t` and `p`.
fn expr_gradient(kind: IceFn, t: f64, p: f64) -> [f64; 2] {
    [
        expr_derivative(kind, 0, t, p),
        expr_derivative(kind, 1, t, p),
    ]
}

/// The gradient of the root `x` of `g_t(x, p_ref) = g_t(t, p)` by the implicit function theorem:
/// `g_tt(x, p_ref) dx = g_tt(t, p) dt + g_tp(t, p) dp - g_tp(x, p_ref) dp_ref`. The input
/// `p_ref` is absent (0) for `pt0_from_t_ice`. The loop of the plain function is not used.
fn root_gradient<const N: usize>(x: f64, v: &[f64; N]) -> [f64; N] {
    let t = v.first().copied().unwrap_or(0.0);
    let p = v.get(1).copied().unwrap_or(0.0);
    let p_ref = v.get(2).copied().unwrap_or(0.0);
    let denominator = gibbs_ice_order3(2, 0, x, p_ref);
    let mut g = [0.0; N];
    for (i, slot) in g.iter_mut().enumerate() {
        *slot = match i {
            0 => gibbs_ice_order3(2, 0, t, p) / denominator,
            1 => DBAR_TO_PA * gibbs_ice_order3(1, 1, t, p) / denominator,
            _ => -DBAR_TO_PA * gibbs_ice_order3(1, 1, x, p_ref) / denominator,
        };
    }
    g
}

/// The warning `near_limit` for the first input with a lower limit 0 whose value minus 2
/// standard deviations is below 0.
fn near_zero_limit<const N: usize>(
    v: &[f64; N],
    u: &[f64; N],
    limited: [bool; N],
    names: [&'static str; N],
) -> Option<Warning> {
    for (((x, s), lim), name) in v.iter().zip(u).zip(limited).zip(names) {
        if lim && x - 2.0 * s < 0.0 {
            return Some(Warning {
                kind: WarningKind::NearLimit,
                input: name,
            });
        }
    }
    None
}

/// The standard deviation of a result, refusing a value that is not finite.
fn finite_std(s: f64) -> Result<f64, UncertainError> {
    if s.is_finite() {
        Ok(s)
    } else {
        Err(UncertainError::Unavailable(Unavailable {
            reason: "the standard deviation is not finite",
        }))
    }
}

/// The body of a `_u` function: `plain` is the plain result.
fn finish_u<T: Float, const N: usize>(
    plain: T,
    value: [T; N],
    std_dev: [T; N],
    limited: [bool; N],
    names: [&'static str; N],
    gradient: impl Fn(&[f64; N]) -> [f64; N],
) -> Result<Uncertain<T>, UncertainError> {
    let u = std_dev.map(Float::to_f64);
    if u.iter().all(|&x| x == 0.0) {
        return Ok(Uncertain {
            value: plain,
            std_dev: T::ZERO,
            warning: None,
        });
    }
    let v = value.map(Float::to_f64);
    let g = gradient(&v);
    let s = finite_std(std_from_gradient(&g, &u, None))?;
    Ok(Uncertain {
        value: plain,
        std_dev: T::from_f64(s),
        warning: near_zero_limit(&v, &u, limited, names),
    })
}

/// The body of a `_propagate` function: `plain` is the plain result.
fn finish_propagate<T: Float, const N: usize>(
    plain: T,
    value: [T; N],
    std_dev: [T; N],
    correlation: Option<&[[T; N]; N]>,
    limited: [bool; N],
    names: [&'static str; N],
    gradient: impl Fn(&[f64; N]) -> [f64; N],
) -> Result<Propagated<T, N>, UncertainError> {
    check_std_devs(&std_dev, &names)?;
    if let Some(r) = correlation {
        check_correlation(r)?;
    }
    let u = std_dev.map(Float::to_f64);
    let v = value.map(Float::to_f64);
    let g = gradient(&v);
    let r64 = correlation.map(|r| r.map(|row| row.map(Float::to_f64)));
    let s = finite_std(std_from_gradient(&g, &u, r64.as_ref()))?;
    Ok(Propagated {
        output: Uncertain {
            value: plain,
            std_dev: T::from_f64(s),
            warning: near_zero_limit(&v, &u, limited, names),
        },
        gradient: g.map(T::from_f64),
    })
}

/// Gives [`rho_ice`] with a standard deviation, from one [`Measured`] for each of `t` and `p`.
/// The value has the same bits as the plain result; it is the density of ice Ih in kg/m^3, `1 / g_p`. The `std_dev` is
/// calculated in `f64` with exact derivatives and rounded once. The warning `near_limit` names
/// `p` when `p - 2 std_dev` is below 0.
///
/// # Usage
///
/// Use it when `t` (degrees C; its `std_dev` is a temperature difference) and `p` (sea dbar) are
/// measured numbers.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`rho_ice`]; [`UncertainError::Unavailable`] when
/// the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::{rho_ice, rho_ice_u};
/// use ricemath_teos10::uncertain::Measured;
/// let t = Measured::new(-10.0_f64, 0.1).unwrap();
/// let r = rho_ice_u(t, Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), rho_ice(-10.0_f64, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`rho_ice_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`rho_ice`]: the plain call.
///
/// # References
/// Same method and sources as `rho_ice`.
pub fn rho_ice_u<T: Float>(t: Measured<T>, p: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain = rho_ice(t.value(), p.value())?;
    finish_u(
        plain,
        [t.value(), p.value()],
        [t.std_dev(), p.std_dev()],
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::Rho, v[0], v[1]),
    )
}

/// Gives [`rho_ice`] with its gradient for arrays of value and `std_dev` `[t, p]` and an optional
/// correlation matrix. The gradient holds both partial derivatives (per degree C and per dbar),
/// also of an exact input.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradient.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::rho_ice_propagate;
/// let r = rho_ice_propagate([-10.0_f64, 1000.0], [0.1, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[1].is_finite());
/// ```
///
/// # See also
///
/// - [`rho_ice_u`]: one measured number for each input.
/// - [`rho_ice`]: the plain call.
///
/// # References
/// Same method and sources as `rho_ice`.
pub fn rho_ice_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = rho_ice(value[0], value[1])?;
    finish_propagate(
        plain,
        value,
        std_dev,
        correlation,
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::Rho, v[0], v[1]),
    )
}

/// Gives [`entropy_ice`] with a standard deviation, from one [`Measured`] for each of `t` and `p`.
/// The value has the same bits as the plain result; it is the specific entropy of ice Ih in J/(kg K), `-g_t`. The `std_dev` is
/// calculated in `f64` with exact derivatives and rounded once. The warning `near_limit` names
/// `p` when `p - 2 std_dev` is below 0.
///
/// # Usage
///
/// Use it when `t` (degrees C; its `std_dev` is a temperature difference) and `p` (sea dbar) are
/// measured numbers.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`entropy_ice`]; [`UncertainError::Unavailable`] when
/// the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::{entropy_ice, entropy_ice_u};
/// use ricemath_teos10::uncertain::Measured;
/// let t = Measured::new(-10.0_f64, 0.1).unwrap();
/// let r = entropy_ice_u(t, Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), entropy_ice(-10.0_f64, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`entropy_ice_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`entropy_ice`]: the plain call.
///
/// # References
/// Same method and sources as `entropy_ice`.
pub fn entropy_ice_u<T: Float>(
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = entropy_ice(t.value(), p.value())?;
    finish_u(
        plain,
        [t.value(), p.value()],
        [t.std_dev(), p.std_dev()],
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::Entropy, v[0], v[1]),
    )
}

/// Gives [`entropy_ice`] with its gradient for arrays of value and `std_dev` `[t, p]` and an optional
/// correlation matrix. The gradient holds both partial derivatives (per degree C and per dbar),
/// also of an exact input.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradient.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::entropy_ice_propagate;
/// let r = entropy_ice_propagate([-10.0_f64, 1000.0], [0.1, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[1].is_finite());
/// ```
///
/// # See also
///
/// - [`entropy_ice_u`]: one measured number for each input.
/// - [`entropy_ice`]: the plain call.
///
/// # References
/// Same method and sources as `entropy_ice`.
pub fn entropy_ice_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = entropy_ice(value[0], value[1])?;
    finish_propagate(
        plain,
        value,
        std_dev,
        correlation,
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::Entropy, v[0], v[1]),
    )
}

/// Gives [`enthalpy_ice`] with a standard deviation, from one [`Measured`] for each of `t` and `p`.
/// The value has the same bits as the plain result; it is the specific enthalpy of ice Ih in J/kg, `g - (T0 + t) g_t`. The `std_dev` is
/// calculated in `f64` with exact derivatives and rounded once. The warning `near_limit` names
/// `p` when `p - 2 std_dev` is below 0.
///
/// # Usage
///
/// Use it when `t` (degrees C; its `std_dev` is a temperature difference) and `p` (sea dbar) are
/// measured numbers.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`enthalpy_ice`]; [`UncertainError::Unavailable`] when
/// the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::{enthalpy_ice, enthalpy_ice_u};
/// use ricemath_teos10::uncertain::Measured;
/// let t = Measured::new(-10.0_f64, 0.1).unwrap();
/// let r = enthalpy_ice_u(t, Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), enthalpy_ice(-10.0_f64, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`enthalpy_ice_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`enthalpy_ice`]: the plain call.
///
/// # References
/// Same method and sources as `enthalpy_ice`.
pub fn enthalpy_ice_u<T: Float>(
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = enthalpy_ice(t.value(), p.value())?;
    finish_u(
        plain,
        [t.value(), p.value()],
        [t.std_dev(), p.std_dev()],
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::Enthalpy, v[0], v[1]),
    )
}

/// Gives [`enthalpy_ice`] with its gradient for arrays of value and `std_dev` `[t, p]` and an optional
/// correlation matrix. The gradient holds both partial derivatives (per degree C and per dbar),
/// also of an exact input.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradient.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::enthalpy_ice_propagate;
/// let r = enthalpy_ice_propagate([-10.0_f64, 1000.0], [0.1, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[1].is_finite());
/// ```
///
/// # See also
///
/// - [`enthalpy_ice_u`]: one measured number for each input.
/// - [`enthalpy_ice`]: the plain call.
///
/// # References
/// Same method and sources as `enthalpy_ice`.
pub fn enthalpy_ice_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = enthalpy_ice(value[0], value[1])?;
    finish_propagate(
        plain,
        value,
        std_dev,
        correlation,
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::Enthalpy, v[0], v[1]),
    )
}

/// Gives [`internal_energy_ice`] with a standard deviation, from one [`Measured`] for each of `t` and `p`.
/// The value has the same bits as the plain result; it is the specific internal energy of ice Ih in J/kg. The `std_dev` is
/// calculated in `f64` with exact derivatives and rounded once. The warning `near_limit` names
/// `p` when `p - 2 std_dev` is below 0.
///
/// # Usage
///
/// Use it when `t` (degrees C; its `std_dev` is a temperature difference) and `p` (sea dbar) are
/// measured numbers.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`internal_energy_ice`]; [`UncertainError::Unavailable`] when
/// the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::{internal_energy_ice, internal_energy_ice_u};
/// use ricemath_teos10::uncertain::Measured;
/// let t = Measured::new(-10.0_f64, 0.1).unwrap();
/// let r = internal_energy_ice_u(t, Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), internal_energy_ice(-10.0_f64, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`internal_energy_ice_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`internal_energy_ice`]: the plain call.
///
/// # References
/// Same method and sources as `internal_energy_ice`.
pub fn internal_energy_ice_u<T: Float>(
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = internal_energy_ice(t.value(), p.value())?;
    finish_u(
        plain,
        [t.value(), p.value()],
        [t.std_dev(), p.std_dev()],
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::InternalEnergy, v[0], v[1]),
    )
}

/// Gives [`internal_energy_ice`] with its gradient for arrays of value and `std_dev` `[t, p]` and an optional
/// correlation matrix. The gradient holds both partial derivatives (per degree C and per dbar),
/// also of an exact input.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradient.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::internal_energy_ice_propagate;
/// let r = internal_energy_ice_propagate([-10.0_f64, 1000.0], [0.1, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[1].is_finite());
/// ```
///
/// # See also
///
/// - [`internal_energy_ice_u`]: one measured number for each input.
/// - [`internal_energy_ice`]: the plain call.
///
/// # References
/// Same method and sources as `internal_energy_ice`.
pub fn internal_energy_ice_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = internal_energy_ice(value[0], value[1])?;
    finish_propagate(
        plain,
        value,
        std_dev,
        correlation,
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::InternalEnergy, v[0], v[1]),
    )
}

/// Gives [`cp_ice`] with a standard deviation, from one [`Measured`] for each of `t` and `p`.
/// The value has the same bits as the plain result; it is the isobaric heat capacity of ice Ih in J/(kg K), `-(T0 + t) g_tt`. The `std_dev` is
/// calculated in `f64` with exact derivatives and rounded once. The warning `near_limit` names
/// `p` when `p - 2 std_dev` is below 0.
///
/// # Usage
///
/// Use it when `t` (degrees C; its `std_dev` is a temperature difference) and `p` (sea dbar) are
/// measured numbers.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`cp_ice`]; [`UncertainError::Unavailable`] when
/// the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::{cp_ice, cp_ice_u};
/// use ricemath_teos10::uncertain::Measured;
/// let t = Measured::new(-10.0_f64, 0.1).unwrap();
/// let r = cp_ice_u(t, Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), cp_ice(-10.0_f64, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`cp_ice_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`cp_ice`]: the plain call.
///
/// # References
/// Same method and sources as `cp_ice`.
pub fn cp_ice_u<T: Float>(t: Measured<T>, p: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let plain = cp_ice(t.value(), p.value())?;
    finish_u(
        plain,
        [t.value(), p.value()],
        [t.std_dev(), p.std_dev()],
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::Cp, v[0], v[1]),
    )
}

/// Gives [`cp_ice`] with its gradient for arrays of value and `std_dev` `[t, p]` and an optional
/// correlation matrix. The gradient holds both partial derivatives (per degree C and per dbar),
/// also of an exact input.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradient.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::cp_ice_propagate;
/// let r = cp_ice_propagate([-10.0_f64, 1000.0], [0.1, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[1].is_finite());
/// ```
///
/// # See also
///
/// - [`cp_ice_u`]: one measured number for each input.
/// - [`cp_ice`]: the plain call.
///
/// # References
/// Same method and sources as `cp_ice`.
pub fn cp_ice_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = cp_ice(value[0], value[1])?;
    finish_propagate(
        plain,
        value,
        std_dev,
        correlation,
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::Cp, v[0], v[1]),
    )
}

/// Gives [`specvol_ice`] with a standard deviation, from one [`Measured`] for each of `t` and `p`.
/// The value has the same bits as the plain result; it is the specific volume of ice Ih in m^3/kg, `g_p`. The `std_dev` is
/// calculated in `f64` with exact derivatives and rounded once. The warning `near_limit` names
/// `p` when `p - 2 std_dev` is below 0.
///
/// # Usage
///
/// Use it when `t` (degrees C; its `std_dev` is a temperature difference) and `p` (sea dbar) are
/// measured numbers.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`specvol_ice`]; [`UncertainError::Unavailable`] when
/// the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::{specvol_ice, specvol_ice_u};
/// use ricemath_teos10::uncertain::Measured;
/// let t = Measured::new(-10.0_f64, 0.1).unwrap();
/// let r = specvol_ice_u(t, Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), specvol_ice(-10.0_f64, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`specvol_ice_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`specvol_ice`]: the plain call.
///
/// # References
/// Same method and sources as `specvol_ice`.
pub fn specvol_ice_u<T: Float>(
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = specvol_ice(t.value(), p.value())?;
    finish_u(
        plain,
        [t.value(), p.value()],
        [t.std_dev(), p.std_dev()],
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::Specvol, v[0], v[1]),
    )
}

/// Gives [`specvol_ice`] with its gradient for arrays of value and `std_dev` `[t, p]` and an optional
/// correlation matrix. The gradient holds both partial derivatives (per degree C and per dbar),
/// also of an exact input.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradient.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::specvol_ice_propagate;
/// let r = specvol_ice_propagate([-10.0_f64, 1000.0], [0.1, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[1].is_finite());
/// ```
///
/// # See also
///
/// - [`specvol_ice_u`]: one measured number for each input.
/// - [`specvol_ice`]: the plain call.
///
/// # References
/// Same method and sources as `specvol_ice`.
pub fn specvol_ice_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = specvol_ice(value[0], value[1])?;
    finish_propagate(
        plain,
        value,
        std_dev,
        correlation,
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::Specvol, v[0], v[1]),
    )
}

/// Gives [`alpha_wrt_t_ice`] with a standard deviation, from one [`Measured`] for each of `t` and `p`.
/// The value has the same bits as the plain result; it is the thermal expansion coefficient of ice Ih in 1/K, `g_tp / g_p`. The `std_dev` is
/// calculated in `f64` with exact derivatives and rounded once. The warning `near_limit` names
/// `p` when `p - 2 std_dev` is below 0.
///
/// # Usage
///
/// Use it when `t` (degrees C; its `std_dev` is a temperature difference) and `p` (sea dbar) are
/// measured numbers.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`alpha_wrt_t_ice`]; [`UncertainError::Unavailable`] when
/// the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::{alpha_wrt_t_ice, alpha_wrt_t_ice_u};
/// use ricemath_teos10::uncertain::Measured;
/// let t = Measured::new(-10.0_f64, 0.1).unwrap();
/// let r = alpha_wrt_t_ice_u(t, Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), alpha_wrt_t_ice(-10.0_f64, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`alpha_wrt_t_ice_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`alpha_wrt_t_ice`]: the plain call.
///
/// # References
/// Same method and sources as `alpha_wrt_t_ice`.
pub fn alpha_wrt_t_ice_u<T: Float>(
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = alpha_wrt_t_ice(t.value(), p.value())?;
    finish_u(
        plain,
        [t.value(), p.value()],
        [t.std_dev(), p.std_dev()],
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::Alpha, v[0], v[1]),
    )
}

/// Gives [`alpha_wrt_t_ice`] with its gradient for arrays of value and `std_dev` `[t, p]` and an optional
/// correlation matrix. The gradient holds both partial derivatives (per degree C and per dbar),
/// also of an exact input.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradient.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::alpha_wrt_t_ice_propagate;
/// let r = alpha_wrt_t_ice_propagate([-10.0_f64, 1000.0], [0.1, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[1].is_finite());
/// ```
///
/// # See also
///
/// - [`alpha_wrt_t_ice_u`]: one measured number for each input.
/// - [`alpha_wrt_t_ice`]: the plain call.
///
/// # References
/// Same method and sources as `alpha_wrt_t_ice`.
pub fn alpha_wrt_t_ice_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = alpha_wrt_t_ice(value[0], value[1])?;
    finish_propagate(
        plain,
        value,
        std_dev,
        correlation,
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::Alpha, v[0], v[1]),
    )
}

/// Gives [`kappa_t_ice`] with a standard deviation, from one [`Measured`] for each of `t` and `p`.
/// The value has the same bits as the plain result; it is the isothermal compressibility of ice Ih in 1/Pa, `-g_pp / g_p`. The `std_dev` is
/// calculated in `f64` with exact derivatives and rounded once. The warning `near_limit` names
/// `p` when `p - 2 std_dev` is below 0.
///
/// # Usage
///
/// Use it when `t` (degrees C; its `std_dev` is a temperature difference) and `p` (sea dbar) are
/// measured numbers.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`kappa_t_ice`]; [`UncertainError::Unavailable`] when
/// the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::{kappa_t_ice, kappa_t_ice_u};
/// use ricemath_teos10::uncertain::Measured;
/// let t = Measured::new(-10.0_f64, 0.1).unwrap();
/// let r = kappa_t_ice_u(t, Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), kappa_t_ice(-10.0_f64, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`kappa_t_ice_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`kappa_t_ice`]: the plain call.
///
/// # References
/// Same method and sources as `kappa_t_ice`.
pub fn kappa_t_ice_u<T: Float>(
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = kappa_t_ice(t.value(), p.value())?;
    finish_u(
        plain,
        [t.value(), p.value()],
        [t.std_dev(), p.std_dev()],
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::KappaT, v[0], v[1]),
    )
}

/// Gives [`kappa_t_ice`] with its gradient for arrays of value and `std_dev` `[t, p]` and an optional
/// correlation matrix. The gradient holds both partial derivatives (per degree C and per dbar),
/// also of an exact input.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradient.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::kappa_t_ice_propagate;
/// let r = kappa_t_ice_propagate([-10.0_f64, 1000.0], [0.1, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[1].is_finite());
/// ```
///
/// # See also
///
/// - [`kappa_t_ice_u`]: one measured number for each input.
/// - [`kappa_t_ice`]: the plain call.
///
/// # References
/// Same method and sources as `kappa_t_ice`.
pub fn kappa_t_ice_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = kappa_t_ice(value[0], value[1])?;
    finish_propagate(
        plain,
        value,
        std_dev,
        correlation,
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::KappaT, v[0], v[1]),
    )
}

/// Gives [`kappa_ice`] with a standard deviation, from one [`Measured`] for each of `t` and `p`.
/// The value has the same bits as the plain result; it is the isentropic compressibility of ice Ih in 1/Pa. The `std_dev` is
/// calculated in `f64` with exact derivatives and rounded once. The warning `near_limit` names
/// `p` when `p - 2 std_dev` is below 0.
///
/// # Usage
///
/// Use it when `t` (degrees C; its `std_dev` is a temperature difference) and `p` (sea dbar) are
/// measured numbers.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`kappa_ice`]; [`UncertainError::Unavailable`] when
/// the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::{kappa_ice, kappa_ice_u};
/// use ricemath_teos10::uncertain::Measured;
/// let t = Measured::new(-10.0_f64, 0.1).unwrap();
/// let r = kappa_ice_u(t, Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), kappa_ice(-10.0_f64, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`kappa_ice_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`kappa_ice`]: the plain call.
///
/// # References
/// Same method and sources as `kappa_ice`.
pub fn kappa_ice_u<T: Float>(
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = kappa_ice(t.value(), p.value())?;
    finish_u(
        plain,
        [t.value(), p.value()],
        [t.std_dev(), p.std_dev()],
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::Kappa, v[0], v[1]),
    )
}

/// Gives [`kappa_ice`] with its gradient for arrays of value and `std_dev` `[t, p]` and an optional
/// correlation matrix. The gradient holds both partial derivatives (per degree C and per dbar),
/// also of an exact input.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradient.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::kappa_ice_propagate;
/// let r = kappa_ice_propagate([-10.0_f64, 1000.0], [0.1, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[1].is_finite());
/// ```
///
/// # See also
///
/// - [`kappa_ice_u`]: one measured number for each input.
/// - [`kappa_ice`]: the plain call.
///
/// # References
/// Same method and sources as `kappa_ice`.
pub fn kappa_ice_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = kappa_ice(value[0], value[1])?;
    finish_propagate(
        plain,
        value,
        std_dev,
        correlation,
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::Kappa, v[0], v[1]),
    )
}

/// Gives [`sound_speed_ice`] with a standard deviation, from one [`Measured`] for each of `t` and `p`.
/// The value has the same bits as the plain result; it is the sound speed in ice Ih in m/s. The `std_dev` is
/// calculated in `f64` with exact derivatives and rounded once. The warning `near_limit` names
/// `p` when `p - 2 std_dev` is below 0.
///
/// # Usage
///
/// Use it when `t` (degrees C; its `std_dev` is a temperature difference) and `p` (sea dbar) are
/// measured numbers.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`sound_speed_ice`]; [`UncertainError::Unavailable`] when
/// the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::{sound_speed_ice, sound_speed_ice_u};
/// use ricemath_teos10::uncertain::Measured;
/// let t = Measured::new(-10.0_f64, 0.1).unwrap();
/// let r = sound_speed_ice_u(t, Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), sound_speed_ice(-10.0_f64, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`sound_speed_ice_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`sound_speed_ice`]: the plain call.
///
/// # References
/// Same method and sources as `sound_speed_ice`.
pub fn sound_speed_ice_u<T: Float>(
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = sound_speed_ice(t.value(), p.value())?;
    finish_u(
        plain,
        [t.value(), p.value()],
        [t.std_dev(), p.std_dev()],
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::Sound, v[0], v[1]),
    )
}

/// Gives [`sound_speed_ice`] with its gradient for arrays of value and `std_dev` `[t, p]` and an optional
/// correlation matrix. The gradient holds both partial derivatives (per degree C and per dbar),
/// also of an exact input.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradient.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::sound_speed_ice_propagate;
/// let r = sound_speed_ice_propagate([-10.0_f64, 1000.0], [0.1, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[1].is_finite());
/// ```
///
/// # See also
///
/// - [`sound_speed_ice_u`]: one measured number for each input.
/// - [`sound_speed_ice`]: the plain call.
///
/// # References
/// Same method and sources as `sound_speed_ice`.
pub fn sound_speed_ice_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = sound_speed_ice(value[0], value[1])?;
    finish_propagate(
        plain,
        value,
        std_dev,
        correlation,
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::Sound, v[0], v[1]),
    )
}

/// Gives [`adiabatic_lapse_rate_ice`] with a standard deviation, from one [`Measured`] for each of `t` and `p`.
/// The value has the same bits as the plain result; it is the adiabatic lapse rate of ice Ih in K/Pa, `-g_tp / g_tt`. The `std_dev` is
/// calculated in `f64` with exact derivatives and rounded once. The warning `near_limit` names
/// `p` when `p - 2 std_dev` is below 0.
///
/// # Usage
///
/// Use it when `t` (degrees C; its `std_dev` is a temperature difference) and `p` (sea dbar) are
/// measured numbers.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`adiabatic_lapse_rate_ice`]; [`UncertainError::Unavailable`] when
/// the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::{adiabatic_lapse_rate_ice, adiabatic_lapse_rate_ice_u};
/// use ricemath_teos10::uncertain::Measured;
/// let t = Measured::new(-10.0_f64, 0.1).unwrap();
/// let r = adiabatic_lapse_rate_ice_u(t, Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), adiabatic_lapse_rate_ice(-10.0_f64, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`adiabatic_lapse_rate_ice_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`adiabatic_lapse_rate_ice`]: the plain call.
///
/// # References
/// Same method and sources as `adiabatic_lapse_rate_ice`.
pub fn adiabatic_lapse_rate_ice_u<T: Float>(
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = adiabatic_lapse_rate_ice(t.value(), p.value())?;
    finish_u(
        plain,
        [t.value(), p.value()],
        [t.std_dev(), p.std_dev()],
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::Lapse, v[0], v[1]),
    )
}

/// Gives [`adiabatic_lapse_rate_ice`] with its gradient for arrays of value and `std_dev` `[t, p]` and an optional
/// correlation matrix. The gradient holds both partial derivatives (per degree C and per dbar),
/// also of an exact input.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradient.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::adiabatic_lapse_rate_ice_propagate;
/// let r = adiabatic_lapse_rate_ice_propagate([-10.0_f64, 1000.0], [0.1, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[1].is_finite());
/// ```
///
/// # See also
///
/// - [`adiabatic_lapse_rate_ice_u`]: one measured number for each input.
/// - [`adiabatic_lapse_rate_ice`]: the plain call.
///
/// # References
/// Same method and sources as `adiabatic_lapse_rate_ice`.
pub fn adiabatic_lapse_rate_ice_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = adiabatic_lapse_rate_ice(value[0], value[1])?;
    finish_propagate(
        plain,
        value,
        std_dev,
        correlation,
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::Lapse, v[0], v[1]),
    )
}

/// Gives [`pressure_coefficient_ice`] with a standard deviation, from one [`Measured`] for each of `t` and `p`.
/// The value has the same bits as the plain result; it is the pressure coefficient of ice Ih in Pa/K, `-g_tp / g_pp`. The `std_dev` is
/// calculated in `f64` with exact derivatives and rounded once. The warning `near_limit` names
/// `p` when `p - 2 std_dev` is below 0.
///
/// # Usage
///
/// Use it when `t` (degrees C; its `std_dev` is a temperature difference) and `p` (sea dbar) are
/// measured numbers.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`pressure_coefficient_ice`]; [`UncertainError::Unavailable`] when
/// the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::{pressure_coefficient_ice, pressure_coefficient_ice_u};
/// use ricemath_teos10::uncertain::Measured;
/// let t = Measured::new(-10.0_f64, 0.1).unwrap();
/// let r = pressure_coefficient_ice_u(t, Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), pressure_coefficient_ice(-10.0_f64, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`pressure_coefficient_ice_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`pressure_coefficient_ice`]: the plain call.
///
/// # References
/// Same method and sources as `pressure_coefficient_ice`.
pub fn pressure_coefficient_ice_u<T: Float>(
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = pressure_coefficient_ice(t.value(), p.value())?;
    finish_u(
        plain,
        [t.value(), p.value()],
        [t.std_dev(), p.std_dev()],
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::PressCoef, v[0], v[1]),
    )
}

/// Gives [`pressure_coefficient_ice`] with its gradient for arrays of value and `std_dev` `[t, p]` and an optional
/// correlation matrix. The gradient holds both partial derivatives (per degree C and per dbar),
/// also of an exact input.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradient.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::pressure_coefficient_ice_propagate;
/// let r = pressure_coefficient_ice_propagate([-10.0_f64, 1000.0], [0.1, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[1].is_finite());
/// ```
///
/// # See also
///
/// - [`pressure_coefficient_ice_u`]: one measured number for each input.
/// - [`pressure_coefficient_ice`]: the plain call.
///
/// # References
/// Same method and sources as `pressure_coefficient_ice`.
pub fn pressure_coefficient_ice_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = pressure_coefficient_ice(value[0], value[1])?;
    finish_propagate(
        plain,
        value,
        std_dev,
        correlation,
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::PressCoef, v[0], v[1]),
    )
}

/// Gives [`helmholtz_energy_ice`] with a standard deviation, from one [`Measured`] for each of `t` and `p`.
/// The value has the same bits as the plain result; it is the Helmholtz energy of ice Ih in J/kg. The `std_dev` is
/// calculated in `f64` with exact derivatives and rounded once. The warning `near_limit` names
/// `p` when `p - 2 std_dev` is below 0.
///
/// # Usage
///
/// Use it when `t` (degrees C; its `std_dev` is a temperature difference) and `p` (sea dbar) are
/// measured numbers.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`helmholtz_energy_ice`]; [`UncertainError::Unavailable`] when
/// the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::{helmholtz_energy_ice, helmholtz_energy_ice_u};
/// use ricemath_teos10::uncertain::Measured;
/// let t = Measured::new(-10.0_f64, 0.1).unwrap();
/// let r = helmholtz_energy_ice_u(t, Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), helmholtz_energy_ice(-10.0_f64, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`helmholtz_energy_ice_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`helmholtz_energy_ice`]: the plain call.
///
/// # References
/// Same method and sources as `helmholtz_energy_ice`.
pub fn helmholtz_energy_ice_u<T: Float>(
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = helmholtz_energy_ice(t.value(), p.value())?;
    finish_u(
        plain,
        [t.value(), p.value()],
        [t.std_dev(), p.std_dev()],
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::Helmholtz, v[0], v[1]),
    )
}

/// Gives [`helmholtz_energy_ice`] with its gradient for arrays of value and `std_dev` `[t, p]` and an optional
/// correlation matrix. The gradient holds both partial derivatives (per degree C and per dbar),
/// also of an exact input.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradient.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::helmholtz_energy_ice_propagate;
/// let r = helmholtz_energy_ice_propagate([-10.0_f64, 1000.0], [0.1, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[1].is_finite());
/// ```
///
/// # See also
///
/// - [`helmholtz_energy_ice_u`]: one measured number for each input.
/// - [`helmholtz_energy_ice`]: the plain call.
///
/// # References
/// Same method and sources as `helmholtz_energy_ice`.
pub fn helmholtz_energy_ice_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = helmholtz_energy_ice(value[0], value[1])?;
    finish_propagate(
        plain,
        value,
        std_dev,
        correlation,
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::Helmholtz, v[0], v[1]),
    )
}

/// Gives [`chem_potential_water_ice`] with a standard deviation, from one [`Measured`] for each of `t` and `p`.
/// The value has the same bits as the plain result; it is the chemical potential of water in ice Ih in J/kg, `g`. The `std_dev` is
/// calculated in `f64` with exact derivatives and rounded once. The warning `near_limit` names
/// `p` when `p - 2 std_dev` is below 0.
///
/// # Usage
///
/// Use it when `t` (degrees C; its `std_dev` is a temperature difference) and `p` (sea dbar) are
/// measured numbers.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`chem_potential_water_ice`]; [`UncertainError::Unavailable`] when
/// the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::{chem_potential_water_ice, chem_potential_water_ice_u};
/// use ricemath_teos10::uncertain::Measured;
/// let t = Measured::new(-10.0_f64, 0.1).unwrap();
/// let r = chem_potential_water_ice_u(t, Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), chem_potential_water_ice(-10.0_f64, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`chem_potential_water_ice_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`chem_potential_water_ice`]: the plain call.
///
/// # References
/// Same method and sources as `chem_potential_water_ice`.
pub fn chem_potential_water_ice_u<T: Float>(
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = chem_potential_water_ice(t.value(), p.value())?;
    finish_u(
        plain,
        [t.value(), p.value()],
        [t.std_dev(), p.std_dev()],
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::Chem, v[0], v[1]),
    )
}

/// Gives [`chem_potential_water_ice`] with its gradient for arrays of value and `std_dev` `[t, p]` and an optional
/// correlation matrix. The gradient holds both partial derivatives (per degree C and per dbar),
/// also of an exact input.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradient.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::chem_potential_water_ice_propagate;
/// let r = chem_potential_water_ice_propagate([-10.0_f64, 1000.0], [0.1, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[1].is_finite());
/// ```
///
/// # See also
///
/// - [`chem_potential_water_ice_u`]: one measured number for each input.
/// - [`chem_potential_water_ice`]: the plain call.
///
/// # References
/// Same method and sources as `chem_potential_water_ice`.
pub fn chem_potential_water_ice_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = chem_potential_water_ice(value[0], value[1])?;
    finish_propagate(
        plain,
        value,
        std_dev,
        correlation,
        [false, true],
        ["t", "p"],
        |v| expr_gradient(IceFn::Chem, v[0], v[1]),
    )
}

/// Gives [`pt0_from_t_ice`] with a standard deviation, from one [`Measured`] for each of `t`, `p`.
/// The value has the same bits as the plain result. The derivative is implicit: the root `x` of
/// `g_t(x, p_ref) = g_t(t, p)` is differentiated through that equation, not through the Newton
/// steps. The warning `near_limit` names `p` or `p_ref` when the value minus 2 `std_dev` is
/// below 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers (degrees C, sea dbar).
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`pt0_from_t_ice`]; [`UncertainError::Unavailable`] when
/// the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::{pt0_from_t_ice, pt0_from_t_ice_u};
/// use ricemath_teos10::uncertain::Measured;
/// let t = Measured::new(-10.0_f64, 0.1).unwrap();
/// let r = pt0_from_t_ice_u(t, Measured::exact(1000.0)).unwrap();
/// assert_eq!(r.value.to_bits(), pt0_from_t_ice(-10.0_f64, 1000.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`pt0_from_t_ice_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`pt0_from_t_ice`]: the plain call.
///
/// # References
/// Same method and sources as `pt0_from_t_ice`.
pub fn pt0_from_t_ice_u<T: Float>(
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = pt0_from_t_ice(t.value(), p.value())?;
    finish_u(
        plain,
        [t.value(), p.value()],
        [t.std_dev(), p.std_dev()],
        [false, true],
        ["t", "p"],
        |v| root_gradient(plain.to_f64(), v),
    )
}

/// Gives [`pt0_from_t_ice`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds every partial derivative, also of an exact input.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradient.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::pt0_from_t_ice_propagate;
/// let r = pt0_from_t_ice_propagate([-10.0_f64, 1000.0], [0.1, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`pt0_from_t_ice_u`]: one measured number for each input.
/// - [`pt0_from_t_ice`]: the plain call.
///
/// # References
/// Same method and sources as `pt0_from_t_ice`.
pub fn pt0_from_t_ice_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let plain = pt0_from_t_ice(value[0], value[1])?;
    finish_propagate(
        plain,
        value,
        std_dev,
        correlation,
        [false, true],
        ["t", "p"],
        |v| root_gradient(plain.to_f64(), v),
    )
}

/// Gives [`pt_from_t_ice`] with a standard deviation, from one [`Measured`] for each of `t`, `p`, `p_ref`.
/// The value has the same bits as the plain result. The derivative is implicit: the root `x` of
/// `g_t(x, p_ref) = g_t(t, p)` is differentiated through that equation, not through the Newton
/// steps. The warning `near_limit` names `p` or `p_ref` when the value minus 2 `std_dev` is
/// below 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers (degrees C, sea dbar).
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`pt_from_t_ice`]; [`UncertainError::Unavailable`] when
/// the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::{pt_from_t_ice, pt_from_t_ice_u};
/// use ricemath_teos10::uncertain::Measured;
/// let t = Measured::new(-10.0_f64, 0.1).unwrap();
/// let r = pt_from_t_ice_u(t, Measured::exact(1000.0), Measured::exact(0.0)).unwrap();
/// assert_eq!(r.value.to_bits(), pt_from_t_ice(-10.0_f64, 1000.0, 0.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`pt_from_t_ice_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`pt_from_t_ice`]: the plain call.
///
/// # References
/// Same method and sources as `pt_from_t_ice`.
pub fn pt_from_t_ice_u<T: Float>(
    t: Measured<T>,
    p: Measured<T>,
    p_ref: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = pt_from_t_ice(t.value(), p.value(), p_ref.value())?;
    finish_u(
        plain,
        [t.value(), p.value(), p_ref.value()],
        [t.std_dev(), p.std_dev(), p_ref.std_dev()],
        [false, true, true],
        ["t", "p", "p_ref"],
        |v| root_gradient(plain.to_f64(), v),
    )
}

/// Gives [`pt_from_t_ice`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds every partial derivative, also of an exact input.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradient.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::pt_from_t_ice_propagate;
/// let r = pt_from_t_ice_propagate([-10.0_f64, 1000.0, 0.0], [0.1, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`pt_from_t_ice_u`]: one measured number for each input.
/// - [`pt_from_t_ice`]: the plain call.
///
/// # References
/// Same method and sources as `pt_from_t_ice`.
pub fn pt_from_t_ice_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let plain = pt_from_t_ice(value[0], value[1], value[2])?;
    finish_propagate(
        plain,
        value,
        std_dev,
        correlation,
        [false, true, true],
        ["t", "p", "p_ref"],
        |v| root_gradient(plain.to_f64(), v),
    )
}

/// The gradient of the root `x` of `g_t(x, p) = g_t(pt0, 0)` (implicit function theorem):
/// `g_tt(x, p) dx = g_tt(pt0, 0) dpt0 - g_tp(x, p) dp`. The loop of the plain function is not used.
fn t_from_pt0_ice_gradient(v: [f64; 2], _need: [bool; 2]) -> Result<[f64; 2], UncertainError> {
    let [pt0, p] = v;
    let x = t_from_pt0_ice::<f64>(pt0, p)?;
    let denominator = gibbs_ice_order3(2, 0, x, p);
    Ok([
        gibbs_ice_order3(2, 0, pt0, 0.0) / denominator,
        -DBAR_TO_PA * gibbs_ice_order3(1, 1, x, p) / denominator,
    ])
}

/// Gives [`t_from_pt0_ice`] with a standard deviation, from one [`Measured`] for each of `pt0`, `p`.
/// The value has the same bits as the plain result: the in-situ temperature of ice Ih in degrees C from the potential temperature `pt0` (reference pressure 0). The `std_dev` is calculated in `f64`
/// with exact derivatives (the implicit derivative where the plain function iterates) and
/// rounded once. The warning `near_limit` names the first input whose value minus 2 `std_dev` is
/// below 0, for an input with that lower limit. At `sa = 0` the slope with respect to `sa` is
/// infinite: the result is an error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`t_from_pt0_ice`].
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`t_from_pt0_ice`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::{t_from_pt0_ice, t_from_pt0_ice_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = t_from_pt0_ice_u(Measured::new(-10.0_f64, 0.01).unwrap(), Measured::exact(1000.0_f64)).unwrap();
/// assert_eq!(r.value.to_bits(), t_from_pt0_ice(-10.0_f64, 1000.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`t_from_pt0_ice_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`t_from_pt0_ice`]: the plain call.
///
/// # References
/// Same method and sources as `t_from_pt0_ice`.
pub fn t_from_pt0_ice_u<T: Float>(
    pt0: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = t_from_pt0_ice(pt0.value(), p.value())?;
    u_call(
        plain,
        [pt0.value(), p.value()],
        [pt0.std_dev(), p.std_dev()],
        [false, true],
        ["pt0", "p"],
        t_from_pt0_ice_gradient,
    )
}

/// Gives [`t_from_pt0_ice`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input; the slope with respect to `sa` at `sa = 0` is infinite and gives an error.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradient.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the plain error as
/// [`UncertainError::Plain`] and [`UncertainError::Unavailable`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::t_from_pt0_ice_propagate;
/// let r = t_from_pt0_ice_propagate([-10.0_f64, 1000.0_f64], [0.01, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`t_from_pt0_ice_u`]: one measured number for each input.
/// - [`t_from_pt0_ice`]: the plain call.
///
/// # References
/// Same method and sources as `t_from_pt0_ice`.
pub fn t_from_pt0_ice_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [pt0, p] = value;
    let plain = t_from_pt0_ice(pt0, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [false, true],
        ["pt0", "p"],
        t_from_pt0_ice_gradient,
    )
}

#[cfg(test)]
mod tests {
    use super::Complex;

    #[test]
    fn complex_division_has_exact_real_and_imaginary_parts() {
        // (4 + 2i) / (2 + 4i) = 4/5 - 3i/5.
        let quotient = Complex::<f64>::pair((4.0, 2.0)).div(Complex::pair((2.0, 4.0)));
        assert_eq!(quotient.re.to_bits(), 0.8_f64.to_bits());
        assert_eq!(quotient.im.to_bits(), (-0.6_f64).to_bits());
        let quotient = Complex::<f32>::pair((4.0, 2.0)).div(Complex::pair((2.0, 4.0)));
        assert_eq!(quotient.re.to_bits(), 0.8_f32.to_bits());
        assert_eq!(quotient.im.to_bits(), (-0.6_f32).to_bits());
    }
}
