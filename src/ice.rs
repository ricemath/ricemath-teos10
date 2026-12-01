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

/// A temperature/pressure derivative of the specific Gibbs energy of ice Ih.
///
/// Evaluates `g = g0 - s0 TT tau + TT Re(r1 F(t1, tau) + r2 F(t2, tau))`
/// and its derivatives, using the basis defined in the module documentation.
/// `t` is finite in degrees C and `p` is finite sea pressure in dbar, at least zero.
/// `nt + np <= 2`; the result has units J/kg divided by K^nt Pa^np.
/// Fixtures cover temperatures -30 to 0 degrees C and pressures 0 to 10000 dbar.
///
/// # Errors
///
/// [`Error::InvalidInput`] for an invalid `"order"`, `"t"` or `"p"`, checked in
/// that order; [`Error::NoValue`] when the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_teos10::ice::gibbs_ice;
/// let volume = gibbs_ice(0, 1, 0.0_f64, 0.0).unwrap();
/// assert!((0.001..0.0012).contains(&volume)); // m^3/kg
/// ```
pub fn gibbs_ice<T: Float>(nt: u32, np: u32, t: T, p: T) -> Result<T, Error> {
    if nt > 2 || np > 2 || nt + np > 2 {
        return Err(invalid("order", "nt + np must be at most 2"));
    }
    check_finite("t", t)?;
    check_non_negative("p", p)?;
    value(gibbs_ice_unchecked(nt, np, t, p))
}

/// The density of ice Ih, `rho = 1 / g_p`, in kg/m^3.
///
/// `t` is finite in degrees C; sea pressure `p` is finite and at least zero in dbar.
/// The Gibbs pressure derivative is per Pa. Fixtures cover -30 to 0 degrees C
/// and 0 to 10000 dbar.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `"t"` or `"p"`, checked in that order;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_teos10::ice::rho_ice;
/// let density = rho_ice(0.0_f64, 0.0).unwrap();
/// assert!((916.0..918.0).contains(&density)); // kg/m^3
/// ```
pub fn rho_ice<T: Float>(t: T, p: T) -> Result<T, Error> {
    check_finite("t", t)?;
    check_non_negative("p", p)?;
    value(T::ONE / gibbs_ice_unchecked(0, 1, t, p))
}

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

/// The specific entropy of ice Ih, `-g_t`.
///
/// `t` is finite in degrees C; sea pressure `p` is finite and at least zero in dbar.
/// The result is in J/(kg K). Fixtures cover -40 to 0 degrees C and 0 to 10000 dbar.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `"t"` or `"p"`, checked in that order;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::entropy_ice;
/// let v = entropy_ice(-10.0_f64, 1000.0).unwrap();
/// assert!(v < 0.0);
/// ```
pub fn entropy_ice<T: Float>(t: T, p: T) -> Result<T, Error> {
    check_inputs(t, p)?;
    value(-gibbs_ice_unchecked(1, 0, t, p))
}

/// The specific enthalpy of ice Ih, `g - (T0 + t) g_t`.
///
/// `t` is finite in degrees C; sea pressure `p` is finite and at least zero in dbar.
/// The result is in J/kg. Fixtures cover -40 to 0 degrees C and 0 to 10000 dbar.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `"t"` or `"p"`, checked in that order;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::enthalpy_ice;
/// let v = enthalpy_ice(-10.0_f64, 1000.0).unwrap();
/// assert!(v < 0.0);
/// ```
pub fn enthalpy_ice<T: Float>(t: T, p: T) -> Result<T, Error> {
    check_inputs(t, p)?;
    value(enthalpy_unchecked(t, p))
}

/// The specific internal energy of ice Ih, `h - (P0 + 10^4 p) g_p`.
///
/// `t` is finite in degrees C; sea pressure `p` is finite and at least zero in dbar.
/// The result is in J/kg. Fixtures cover -40 to 0 degrees C and 0 to 10000 dbar.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `"t"` or `"p"`, checked in that order;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::internal_energy_ice;
/// let v = internal_energy_ice(-10.0_f64, 1000.0).unwrap();
/// assert!(v < 0.0);
/// ```
pub fn internal_energy_ice<T: Float>(t: T, p: T) -> Result<T, Error> {
    check_inputs(t, p)?;
    let pressure = T::from_f64(P0) + T::from_f64(DBAR_TO_PA) * p;
    value(enthalpy_unchecked(t, p) - pressure * gibbs_ice_unchecked(0, 1, t, p))
}

/// The isobaric heat capacity of ice Ih, `-(T0 + t) g_tt`.
///
/// `t` is finite in degrees C; sea pressure `p` is finite and at least zero in dbar.
/// The result is in J/(kg K). Fixtures cover -40 to 0 degrees C and 0 to 10000 dbar.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `"t"` or `"p"`, checked in that order;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::cp_ice;
/// let v = cp_ice(-10.0_f64, 1000.0).unwrap();
/// assert!(v > 0.0);
/// ```
pub fn cp_ice<T: Float>(t: T, p: T) -> Result<T, Error> {
    check_inputs(t, p)?;
    value(-kelvin(t) * gibbs_ice_unchecked(2, 0, t, p))
}

/// The specific volume of ice Ih, `g_p`.
///
/// `t` is finite in degrees C; sea pressure `p` is finite and at least zero in dbar.
/// The result is in m^3/kg. Fixtures cover -40 to 0 degrees C and 0 to 10000 dbar.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `"t"` or `"p"`, checked in that order;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::specvol_ice;
/// let v = specvol_ice(-10.0_f64, 1000.0).unwrap();
/// assert!((0.001..0.0012).contains(&v));
/// ```
pub fn specvol_ice<T: Float>(t: T, p: T) -> Result<T, Error> {
    check_inputs(t, p)?;
    value(gibbs_ice_unchecked(0, 1, t, p))
}

/// The thermal expansion coefficient of ice Ih with respect to in-situ
/// temperature, `g_tp / g_p`.
///
/// `t` is finite in degrees C; sea pressure `p` is finite and at least zero in dbar.
/// The result is in 1/K. Fixtures cover -40 to 0 degrees C and 0 to 10000 dbar.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `"t"` or `"p"`, checked in that order;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::alpha_wrt_t_ice;
/// let v = alpha_wrt_t_ice(-10.0_f64, 1000.0).unwrap();
/// assert!(v > 0.0);
/// ```
pub fn alpha_wrt_t_ice<T: Float>(t: T, p: T) -> Result<T, Error> {
    check_inputs(t, p)?;
    value(gibbs_ice_unchecked(1, 1, t, p) / gibbs_ice_unchecked(0, 1, t, p))
}

/// The isothermal compressibility of ice Ih, `-g_pp / g_p`.
///
/// `t` is finite in degrees C; sea pressure `p` is finite and at least zero in dbar.
/// The result is in 1/Pa. Fixtures cover -40 to 0 degrees C and 0 to 10000 dbar.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `"t"` or `"p"`, checked in that order;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::kappa_t_ice;
/// let v = kappa_t_ice(-10.0_f64, 1000.0).unwrap();
/// assert!(v > 0.0);
/// ```
pub fn kappa_t_ice<T: Float>(t: T, p: T) -> Result<T, Error> {
    check_inputs(t, p)?;
    value(-gibbs_ice_unchecked(0, 2, t, p) / gibbs_ice_unchecked(0, 1, t, p))
}

/// The potential temperature of ice Ih at the sea pressure 0: the root `x` of
/// `g_t(x, 0) = g_t(t, p)`, by Newton steps from `t`.
///
/// `t` is finite in degrees C; sea pressure `p` is finite and at least zero in dbar.
/// The result is in degrees C. Fixtures cover -40 to 0 degrees C and 0 to 10000 dbar.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `"t"` or `"p"`, checked in that order;
/// [`Error::NoValue`] when the result is not finite;
/// [`Error::NoConvergence`] when the Newton iteration does not stop.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::ice::pt0_from_t_ice;
/// let v = pt0_from_t_ice(-10.0_f64, 1000.0).unwrap();
/// assert!(v < -10.0);
/// ```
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
