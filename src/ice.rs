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

/// The temperature basis F and its first two derivatives with respect to tau.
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
        _ => one.div(a).add(one.div(b)).sub(one.div(tk).scale(T::TWO)),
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
        _ => thermal.re / tt,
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
pub fn gibbs_ice<T: Float>(nt: u32, np: u32, t: T, p: T) -> Result<T, Error> {
    if nt > 2 || np > 2 || nt + np > 2 {
        return Err(invalid("order", "nt + np must be at most 2"));
    }
    check_finite("t", t)?;
    check_non_negative("p", p)?;
    value(gibbs_ice_unchecked(nt, np, t, p))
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
pub fn t_from_pt0_ice<T: Float>(pt0: T, p: T) -> Result<T, Error> {
    check_inputs(pt0, p)?;
    pt_from_t_ice(pt0, T::ZERO, p)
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
