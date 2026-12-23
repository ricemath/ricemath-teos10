//! The freezing temperature of seawater (air-free) and its Conservative Temperature.
//!
//! Row `FREEZING`. Spec: `spec/freezing.yaml`; replay and property tests: `tests/freezing.rs`.
//!
//! Public functions (the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn t_freezing<T: Float>(sa: T, p: T) -> Result<T, Error>
//! pub fn ct_freezing<T: Float>(sa: T, p: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (arguments `a1 = sa`, `a2 = p`).
//!
//! Inputs: `sa` by `crate::error::check_non_negative("sa", sa)`, then `p` by
//! `check_non_negative("p", p)`. Each result goes through `crate::error::value`.
//!
//! Method: at the freezing temperature the chemical potential of water in seawater equals the
//! Gibbs energy of ice Ih. With `g`, `g_s`, `g_t`, `g_st` from `crate::gibbs::gibbs_unchecked`
//! and `gi`, `gi_t` from `crate::ice::gibbs_ice_unchecked`:
//!
//! ```text
//! t_freezing:  root of r(x) = g(sa, x, p) - sa * g_s(sa, x, p) - gi(x, p),
//!              r'(x) = g_t(sa, x, p) - sa * g_st(sa, x, p) - gi_t(x, p),
//!              by crate::solve::newton from x0 = 0; at sa = 0 the terms with g_s and g_st
//!              are left out (their product with sa is 0, and g_s is not finite at sa = 0)
//! ct_freezing = crate::conservative::ct_from_t(sa, t_freezing(sa, p), p)
//! ```
//!
//! The water is air-free: the air saturation term of other TEOS-10 tools is not in 0.1
//! (`PLAN.md`). Fixture rows: `k = 32`.
//!
//! For the freezing residual, the defining ice Gibbs expression is evaluated with
//! two-component arithmetic: its large energy terms cancel near freezing. The
//! shared ice evaluator supplies the slope; the seawater evaluations are unchanged.

use crate::conservative::{ct_from_t, pt_from_ct, t_from_ct};
use crate::constants::{CP0, DBAR_TO_PA, T0};
use crate::ct_props::enthalpy;
use crate::error::{Error, check_finite, check_non_negative, check_positive, invalid, value};
use crate::float::Float;
use crate::generated::ice::{ICE_G0, ICE_R1, ICE_R2, ICE_S0, ICE_T1, ICE_T2};
use crate::gibbs::gibbs_unchecked;
use crate::ice::{enthalpy_ice, gibbs_ice_unchecked, pt0_from_t_ice};
use crate::potential::pt0_from_t;
use crate::solve::newton;

/// A two-component sum keeps the large ice energy terms through cancellation.
#[derive(Clone, Copy)]
struct EnergySum {
    hi: f64,
    lo: f64,
}

impl EnergySum {
    fn real(hi: f64) -> Self {
        Self { hi, lo: 0.0 }
    }

    fn add(self, rhs: Self) -> Self {
        let sum = self.hi + rhs.hi;
        let part = sum - self.hi;
        let error = (self.hi - (sum - part)) + (rhs.hi - part) + self.lo + rhs.lo;
        let hi = sum + error;
        Self {
            hi,
            lo: error - (hi - sum),
        }
    }

    fn neg(self) -> Self {
        Self {
            hi: -self.hi,
            lo: -self.lo,
        }
    }

    fn sub(self, rhs: Self) -> Self {
        self.add(rhs.neg())
    }

    fn mul(self, rhs: Self) -> Self {
        let product = self.hi * rhs.hi;
        let error = libm::fma(self.hi, rhs.hi, -product)
            + self.hi * rhs.lo
            + self.lo * rhs.hi
            + self.lo * rhs.lo;
        Self::real(product).add(Self::real(error))
    }

    fn div(self, rhs: Self) -> Self {
        let quotient = Self::real(self.hi / rhs.hi);
        let remainder = self.sub(quotient.mul(rhs));
        quotient.add(Self::real((remainder.hi + remainder.lo) / rhs.hi))
    }

    fn rounded(self) -> f64 {
        self.hi + self.lo
    }
}

/// Complex arithmetic for the ice value, retaining the low components until the end.
#[derive(Clone, Copy)]
struct IceEnergy {
    re: EnergySum,
    im: EnergySum,
}

impl IceEnergy {
    fn pair((re, im): (f64, f64)) -> Self {
        Self {
            re: EnergySum::real(re),
            im: EnergySum::real(im),
        }
    }

    fn add(self, rhs: Self) -> Self {
        Self {
            re: self.re.add(rhs.re),
            im: self.im.add(rhs.im),
        }
    }

    fn sub(self, rhs: Self) -> Self {
        Self {
            re: self.re.sub(rhs.re),
            im: self.im.sub(rhs.im),
        }
    }

    fn mul(self, rhs: Self) -> Self {
        Self {
            re: self.re.mul(rhs.re).sub(self.im.mul(rhs.im)),
            im: self.re.mul(rhs.im).add(self.im.mul(rhs.re)),
        }
    }

    fn scale(self, factor: EnergySum) -> Self {
        Self {
            re: self.re.mul(factor),
            im: self.im.mul(factor),
        }
    }

    fn ln(self) -> Self {
        // ln(z + dz) = ln(z) + dz/z to first order. The discarded term
        // is quadratic in the low components, below the retained precision.
        let norm = self.re.hi * self.re.hi + self.im.hi * self.im.hi;
        Self {
            re: EnergySum::real(libm::log(libm::hypot(self.re.hi, self.im.hi))).add(
                EnergySum::real((self.re.hi * self.re.lo + self.im.hi * self.im.lo) / norm),
            ),
            im: EnergySum::real(libm::atan2(self.im.hi, self.re.hi)).add(EnergySum::real(
                (self.re.hi * self.im.lo - self.im.hi * self.re.lo) / norm,
            )),
        }
    }
}

/// The ice temperature basis from `ice`'s module definition, with compensated arithmetic.
fn freezing_ice_basis(tk: (f64, f64), tau: EnergySum) -> IceEnergy {
    let tk = IceEnergy::pair(tk);
    let temperature = IceEnergy {
        re: tau,
        im: EnergySum::real(0.0),
    };
    let minus = tk.sub(temperature);
    let plus = tk.add(temperature);
    let norm = tk.re.mul(tk.re).add(tk.im.mul(tk.im));
    let square = tau.mul(tau);
    let quotient = IceEnergy {
        re: square.mul(tk.re).div(norm),
        im: square.mul(tk.im).div(norm).neg(),
    };
    minus
        .mul(minus.ln())
        .add(plus.mul(plus.ln()))
        .sub(tk.mul(tk.ln()).scale(EnergySum::real(2.0)))
        .sub(quotient)
}

/// Ice Gibbs energy for the freezing residual. Its large pressure, thermal and
/// entropy terms cancel, so retain their rounding remainders before subtraction.
/// The derivative still comes from the shared ice evaluator.
fn freezing_ice_value<T: Float>(t: T, p: T) -> T {
    let tt = EnergySum::real(273.16);
    let temperature = EnergySum::real(T0).add(EnergySum::real(t.to_f64()));
    let tau = temperature.div(tt);
    let d = EnergySum::real(p.to_f64())
        .mul(EnergySum::real(DBAR_TO_PA))
        .div(EnergySum::real(611.657));
    let mut pressure = EnergySum::real(0.0);
    for coefficient in ICE_G0.into_iter().rev() {
        pressure = pressure.mul(d).add(EnergySum::real(coefficient));
    }
    let [r20, r21, r22] = ICE_R2.map(IceEnergy::pair);
    let r2 = r22.scale(d).add(r21).scale(d).add(r20);
    let thermal = IceEnergy::pair(ICE_R1)
        .mul(freezing_ice_basis(ICE_T1, tau))
        .add(r2.mul(freezing_ice_basis(ICE_T2, tau)));
    T::from_f64(
        pressure
            .add(tt.mul(thermal.re))
            .sub(EnergySum::real(ICE_S0).mul(temperature))
            .rounded(),
    )
}

/// Gives the in-situ freezing temperature of air-free seawater, in degrees C (ITS-90): the
/// temperature at which seawater starts to freeze.
///
/// # Usage
///
/// Use for in-situ freezing temperature; [`ct_freezing`] returns Conservative Temperature (CT) instead.
/// `sa` is Absolute Salinity in g/kg; `p` is sea pressure in dbar.
/// Both must be finite and at least 0; fixtures cover SA 0 to 42 and p 0 to 10000.
/// Pure water (`sa = 0`) is supported. Do not pass absolute pressure or assume
/// an air-saturated freezing point: dissolved-air corrections are not included.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or negative `sa` or `p`, checked in that order.
/// [`Error::NoConvergence`] if a Newton step has zero slope or is nonfinite,
/// or if the iteration fails to stop within 50 steps.
/// [`Error::NoValue`] if the computed result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::t_freezing;
/// let freezing = t_freezing(35.0_f64, 0.0).unwrap();
/// assert!(freezing < t_freezing(0.0_f64, 0.0).unwrap());
/// ```
///
/// # How it fits
///
/// [`ct_freezing`] gives the same point as Conservative Temperature.
/// [`t_freezing_air`](crate::t_freezing_air) lowers it for dissolved air. Background:
/// [Freezing-point depression](https://en.wikipedia.org/wiki/Freezing-point_depression).
///
/// # See also
///
/// - [`ct_freezing`]: Conservative Temperature at freezing.
/// - [`crate::gibbs_ice`]: ice Gibbs energy used in the equilibrium.
///
/// # Specification
/// Spec `spec/freezing.yaml` range note (the function group): sa finite and >= 0; p finite and >= 0 (else `InvalidInput` with the name); fixtures: SA 0 to 42, p 0 to 10^4
/// Input units: `sa` g/kg; `p` sea dbar. Result units: degrees C (ITS-90).
/// Citations: IAPWS-08 (read: none; locator: "missing"); IAPWS-06 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: outer arithmetic and iterations use f32; delegated ice Gibbs derivatives and seawater enthalpy/internal energy use f64 followed by rounding to f32.
pub fn t_freezing<T: Float>(sa: T, p: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_non_negative("p", p)?;
    let root = newton(
        |x| {
            let mut water = gibbs_unchecked(0, 0, 0, sa, x, p);
            let mut slope = gibbs_unchecked(0, 1, 0, sa, x, p);
            if sa != T::ZERO {
                water = water - sa * gibbs_unchecked(1, 0, 0, sa, x, p);
                slope = slope - sa * gibbs_unchecked(1, 1, 0, sa, x, p);
            }
            Ok((
                water - freezing_ice_value(x, p),
                slope - gibbs_ice_unchecked(1, 0, x, p),
            ))
        },
        T::ZERO,
    )?;
    value(root)
}

/// Gives the Conservative Temperature at the freezing point of air-free seawater, in degrees C.
///
/// # Usage
///
/// Use for the Conservative Temperature (CT) freezing threshold;
/// [`t_freezing`] returns in-situ temperature.
/// `sa` is Absolute Salinity in g/kg; `p` is sea pressure in dbar.
/// Both must be finite and at least 0; fixtures cover SA 0 to 42 and p 0 to 10000.
/// Pure water (`sa = 0`) is supported. Do not pass absolute pressure or assume
/// an air-saturated freezing point: dissolved-air corrections are not included.
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite or negative `sa` or `p`, checked in that order.
/// [`Error::NoConvergence`] if a Newton step has zero slope or is nonfinite,
/// or if the iteration fails to stop within 50 steps.
/// [`Error::NoValue`] if the computed result is not finite.
/// Conversion through [`ct_from_t`] propagates [`Error::NoConvergence`] and
/// [`Error::NoValue`] from the potential-temperature calculation.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::{ct_freezing, t_freezing, ct_from_t};
/// let freezing_ct = ct_freezing(35.0_f64, 0.0).unwrap();
/// let freezing_t = t_freezing(35.0_f64, 0.0).unwrap();
/// assert_eq!(freezing_ct, ct_from_t(35.0_f64, freezing_t, 0.0).unwrap());
/// ```
///
/// # How it fits
///
/// [`t_freezing`] gives the in-situ value.
/// [`ct_freezing_air`](crate::ct_freezing_air) lowers the point for dissolved air. Background:
/// [Freezing-point depression](https://en.wikipedia.org/wiki/Freezing-point_depression).
///
/// # See also
///
/// - [`t_freezing`]: in-situ freezing temperature.
/// - [`ct_from_t`]: conversion from in-situ to Conservative Temperature.
///
/// # Specification
/// Spec `spec/freezing.yaml` range note (the function group): sa finite and >= 0; p finite and >= 0 (else `InvalidInput` with the name); fixtures: SA 0 to 42, p 0 to 10^4
/// Input units: `sa` g/kg; `p` sea dbar. Result units: degrees C (ITS-90).
/// Citations: IAPWS-08 (read: none; locator: "missing"); IAPWS-06 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: outer arithmetic and iterations use f32; delegated ice Gibbs derivatives and seawater enthalpy/internal energy use f64 followed by rounding to f32.
pub fn ct_freezing<T: Float>(sa: T, p: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_non_negative("p", p)?;
    let t = t_freezing(sa, p)?;
    value(ct_from_t(sa, t, p)?)
}

/// The Gibbs terms at the freezing state: `(tf, d, mu_p)` with
/// `d = g_t - sa g_st - gi_t` and `mu_p = g_p - sa g_sp - gi_p`.
fn freezing_terms<T: Float>(sa: T, p: T) -> Result<(T, T, T), Error> {
    let tf = t_freezing(sa, p)?;
    let mut d = gibbs_unchecked(0, 1, 0, sa, tf, p) - gibbs_ice_unchecked(1, 0, tf, p);
    let mut dp = gibbs_unchecked(0, 0, 1, sa, tf, p) - gibbs_ice_unchecked(0, 1, tf, p);
    if sa != T::ZERO {
        d = d - sa * gibbs_unchecked(1, 1, 0, sa, tf, p);
        dp = dp - sa * gibbs_unchecked(1, 0, 1, sa, tf, p);
    }
    Ok((tf, d, dp))
}

/// Derivative of the freezing temperature with respect to Absolute Salinity, K per (g/kg).
///
/// Evaluates `sa g_ss / D` at the freezing state, with `D = g_t - sa g_st - gi_t`.
/// `sa` must be finite and greater than zero; `p` finite and at least zero, in dbar.
/// Both are checked in argument order.
///
/// # Usage
///
/// Use to obtain freezing-point sensitivity to Absolute Salinity at positive salinity.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"sa"` or `"p"`; errors of [`t_freezing`] pass
/// through; [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing::t_freezing_dsa;
/// let d = t_freezing_dsa(35.0_f64, 0.0).unwrap();
/// assert!(d < -0.05 && d > -0.06);
/// ```
///
/// # See also
///
/// [`t_freezing`].
///
/// # Specification
/// Spec `spec/freezing2.yaml` range note (the function group): sa finite and > 0 for `t_freezing_dsa`, >= 0 for the others; p finite and >= 0; t finite; `NoValue` when t is above the freezing point of pure water; fixtures: SA 1 to 42, p 0 to 10^4
/// Input units: `sa` g/kg; `p` sea dbar. Result units: K/(g/kg).
/// Citations: IAPWS-08 (read: none; locator: "missing"); IAPWS-06 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: outer arithmetic and iterations use f32; delegated ice Gibbs derivatives and seawater enthalpy/internal energy use f64 followed by rounding to f32.
pub fn t_freezing_dsa<T: Float>(sa: T, p: T) -> Result<T, Error> {
    check_positive("sa", sa)?;
    check_non_negative("p", p)?;
    let (tf, d, _) = freezing_terms(sa, p)?;
    value(sa * gibbs_unchecked(2, 0, 0, sa, tf, p) / d)
}

/// Derivative of the freezing temperature with respect to sea pressure, K per Pa.
///
/// Evaluates `-(g_p - sa g_sp - gi_p) / D` at the freezing state. `sa` and `p` must be
/// finite and at least zero; `p` is in dbar. Both are checked in argument order.
///
/// # Usage
///
/// Use to obtain freezing-point sensitivity to pressure, per Pa.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"sa"` or `"p"`; errors of [`t_freezing`] pass
/// through; [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing::t_freezing_dp;
/// let d = t_freezing_dp(35.0_f64, 0.0).unwrap();
/// assert!(d < 0.0 && d > -1e-7);
/// ```
///
/// # See also
///
/// [`t_freezing`].
///
/// # Specification
/// Spec `spec/freezing2.yaml` range note (the function group): sa finite and > 0 for `t_freezing_dsa`, >= 0 for the others; p finite and >= 0; t finite; `NoValue` when t is above the freezing point of pure water; fixtures: SA 1 to 42, p 0 to 10^4
/// Input units: `sa` g/kg; `p` sea dbar. Result units: K/Pa.
/// Citations: IAPWS-08 (read: none; locator: "missing"); IAPWS-06 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: outer arithmetic and iterations use f32; delegated ice Gibbs derivatives and seawater enthalpy/internal energy use f64 followed by rounding to f32.
pub fn t_freezing_dp<T: Float>(sa: T, p: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_non_negative("p", p)?;
    let (_, d, dp) = freezing_terms(sa, p)?;
    value(-dp / d)
}

/// Latent heat of melting of ice into seawater at the freezing state, J/kg.
///
/// Evaluates `(T0 + tf) (sa g_st - g_t + gi_t)`. `sa` and `p` must be finite and at
/// least zero; `p` is in dbar. Both are checked in argument order.
///
/// # Usage
///
/// Use to obtain the heat needed to melt ice into seawater at its freezing point.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"sa"` or `"p"`; errors of [`t_freezing`] pass
/// through; [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing::latentheat_melting;
/// let l = latentheat_melting(35.0_f64, 0.0).unwrap();
/// assert!(l > 3.2e5 && l < 3.4e5);
/// ```
///
/// # See also
///
/// [`t_freezing`].
///
/// # Specification
/// Spec `spec/freezing2.yaml` range note (the function group): sa finite and > 0 for `t_freezing_dsa`, >= 0 for the others; p finite and >= 0; t finite; `NoValue` when t is above the freezing point of pure water; fixtures: SA 1 to 42, p 0 to 10^4
/// Input units: `sa` g/kg; `p` sea dbar. Result units: J/kg.
/// Citations: IAPWS-08 (read: none; locator: "missing"); IAPWS-06 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: outer arithmetic and iterations use f32; delegated ice Gibbs derivatives and seawater enthalpy/internal energy use f64 followed by rounding to f32.
pub fn latentheat_melting<T: Float>(sa: T, p: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_non_negative("p", p)?;
    let (tf, d, _) = freezing_terms(sa, p)?;
    value((T::from_f64(T0) + tf) * -d)
}

/// Absolute Salinity of seawater at its freezing point `t` and sea pressure `p`, g/kg.
///
/// Solves `g - s g_s - gi = 0` for `s` by Newton steps from 35.16504 g/kg, with slope
/// `-s g_ss`. `t` is in degrees C and must be finite; `p` is in dbar, finite and at least
/// zero. Both are checked in argument order.
///
/// # Usage
///
/// Use to infer Absolute Salinity from freezing temperature and sea pressure.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"t"` or `"p"`; [`Error::NoValue`] when `t` is above the
/// freezing point of pure water at `p`, or the root is not a finite value at least zero;
/// [`Error::NoConvergence`] if Newton iteration does not stop.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing::{sa_freezing_from_t, t_freezing};
/// let t = t_freezing(35.0_f64, 0.0).unwrap();
/// let sa = sa_freezing_from_t(t, 0.0).unwrap();
/// assert!((sa - 35.0).abs() < 1e-6);
/// ```
///
/// # See also
///
/// [`t_freezing`].
///
/// # Specification
/// Spec `spec/freezing2.yaml` range note (the function group): sa finite and > 0 for `t_freezing_dsa`, >= 0 for the others; p finite and >= 0; t finite; `NoValue` when t is above the freezing point of pure water; fixtures: SA 1 to 42, p 0 to 10^4
/// Input units: `t` degrees C (ITS-90); `p` sea dbar. Result units: g/kg.
/// Citations: IAPWS-08 (read: none; locator: "missing"); IAPWS-06 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: outer arithmetic and iterations use f32; delegated ice Gibbs derivatives and seawater enthalpy/internal energy use f64 followed by rounding to f32.
pub fn sa_freezing_from_t<T: Float>(t: T, p: T) -> Result<T, Error> {
    check_finite("t", t)?;
    check_non_negative("p", p)?;
    if t > t_freezing(T::ZERO, p)? {
        return Err(Error::NoValue {
            reason: "t is above the freezing point of pure water",
        });
    }
    let root = newton(
        |s| {
            let water = gibbs_unchecked(0, 0, 0, s, t, p) - s * gibbs_unchecked(1, 0, 0, s, t, p);
            Ok((
                water - gibbs_ice_unchecked(0, 0, t, p),
                -s * gibbs_unchecked(2, 0, 0, s, t, p),
            ))
        },
        T::from_f64(35.16504),
    )?;
    if root < T::ZERO {
        return Err(Error::NoValue {
            reason: "no salinity at least zero freezes at this temperature",
        });
    }
    value(root)
}

/// Enthalpy and its derivatives `(h, h_ct, h_sa)` at `(sa, ct, p)`; inputs already checked.
fn enthalpy_parts<T: Float>(sa: T, ct: T, p: T) -> Result<(T, T, T), Error> {
    let t = t_from_ct(sa, ct, p)?;
    let pt = pt_from_ct(sa, ct)?;
    let (t_abs, pt_abs) = (T::from_f64(T0) + t, T::from_f64(T0) + pt);
    let h = enthalpy(sa, ct, p)?;
    let h_ct = T::from_f64(CP0) * t_abs / pt_abs;
    let h_sa = gibbs_unchecked(1, 0, 0, sa, t, p)
        - t_abs * gibbs_unchecked(1, 0, 0, sa, pt, T::ZERO) / pt_abs;
    Ok((h, h_ct, h_sa))
}

/// Ratio `dSA/dCT` of seawater that takes in melting ice, in g/kg per degree C.
///
/// With `h = enthalpy(sa, ct, p)`, `h_ih = enthalpy_ice(t_ih, p)`, `h_ct = CP0 (T0 + t) / (T0 + pt)`
/// and `h_sa = g_s(sa, t, p) - (T0 + t) g_s(sa, pt, 0) / (T0 + pt)` the ratio is
/// `sa h_ct / (h - h_ih - sa h_sa)`. `sa` is Absolute Salinity in g/kg (finite, above 0), `ct`
/// and `t_ih` are in degrees C (finite) and `p` is sea pressure in dbar (finite, at least 0).
///
/// # Usage
///
/// Use to find how Absolute Salinity and Conservative Temperature change together when ice melts.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"sa"`, `"ct"`, `"p"` or `"t_ih"` (in that order);
/// [`Error::NoConvergence`] from the temperature inversions; [`Error::NoValue`] when the result
/// is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing::melting_ice_sa_ct_ratio;
/// let r = melting_ice_sa_ct_ratio(35.0_f64, 0.0, 0.0, -10.0).unwrap();
/// assert!(r > 0.0);
/// ```
///
/// # See also
///
/// [`melting_ice_equilibrium_sa_ct_ratio`], [`melting_ice_into_seawater`].
///
/// # Specification
/// Spec `spec/melting.yaml` range note (the function group): sa finite and > 0; ct and `t_ih` finite; p finite and >= 0; `w_ih` in [0, 1); fixtures: sa 5 to 40, p 0 to 4000, `w_ih` 0 to 0.1
/// Input units: `sa` g/kg; `ct` degrees C; `p` sea dbar; `t_ih` degrees C (ITS-90). Result units: g/kg per K.
/// Citations: `McDougall` (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, from its exact-route functions, run unmodified; its source and the source of GSW-C were not read").
/// f32: outer arithmetic and iterations use f32; delegated ice Gibbs derivatives and seawater enthalpy/internal energy use f64 followed by rounding to f32.
pub fn melting_ice_sa_ct_ratio<T: Float>(sa: T, ct: T, p: T, t_ih: T) -> Result<T, Error> {
    check_positive("sa", sa)?;
    check_finite("ct", ct)?;
    check_non_negative("p", p)?;
    check_finite("t_ih", t_ih)?;
    let (h, h_ct, h_sa) = enthalpy_parts(sa, ct, p)?;
    let h_ih = enthalpy_ice(t_ih, p)?;
    value(sa * h_ct / (h - h_ih - sa * h_sa))
}

/// The ratio `dSA/dCT` of melting ice at the freezing state of `(sa, p)`, g/kg per degree C.
///
/// [`melting_ice_sa_ct_ratio`] with `ct = ct_freezing(sa, p)` and `t_ih = t_freezing(sa, p)`.
/// `sa` is in g/kg (finite, above 0) and `p` in dbar (finite, at least 0).
///
/// # Usage
///
/// Use for ice in equilibrium with seawater.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"sa"` or `"p"`; the errors of [`t_freezing`] and
/// [`melting_ice_sa_ct_ratio`].
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing::melting_ice_equilibrium_sa_ct_ratio;
/// let r = melting_ice_equilibrium_sa_ct_ratio(35.0_f64, 0.0).unwrap();
/// assert!(r > 0.0);
/// ```
///
/// # See also
///
/// [`melting_ice_sa_ct_ratio`].
///
/// # Specification
/// Spec `spec/melting.yaml` range note (the function group): sa finite and > 0; ct and `t_ih` finite; p finite and >= 0; `w_ih` in [0, 1); fixtures: sa 5 to 40, p 0 to 4000, `w_ih` 0 to 0.1
/// Input units: `sa` g/kg; `p` sea dbar. Result units: g/kg per K.
/// Citations: `McDougall` (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, from its exact-route functions, run unmodified; its source and the source of GSW-C were not read").
/// f32: outer arithmetic and iterations use f32; delegated ice Gibbs derivatives and seawater enthalpy/internal energy use f64 followed by rounding to f32.
pub fn melting_ice_equilibrium_sa_ct_ratio<T: Float>(sa: T, p: T) -> Result<T, Error> {
    check_positive("sa", sa)?;
    check_non_negative("p", p)?;
    let t_f = t_freezing(sa, p)?;
    let ct_f = ct_from_t(sa, t_f, p)?;
    melting_ice_sa_ct_ratio(sa, ct_f, p, t_f)
}

/// Final `(SA, CT)` after ice of mass fraction `w_ih` melts into seawater `(sa, ct)` at `p`.
///
/// `sa_f = (1 - w_ih) sa` and `h_f = (1 - w_ih) h + w_ih h_ih`, with `h = enthalpy(sa, ct, p)`
/// and `h_ih = enthalpy_ice(t_ih, p)`. `ct_f` is the root of `enthalpy(sa_f, x, p) = h_f` by
/// Newton steps from `ct` with slope `h_ct`. `sa` is in g/kg (finite, above 0), `ct` and `t_ih`
/// in degrees C (finite), `p` in dbar (finite, at least 0) and `w_ih` in `[0, 1)`.
///
/// # Usage
///
/// Use to find the state of seawater after it melts a given mass fraction of ice.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"sa"`, `"ct"`, `"p"`, `"w_ih"` or `"t_ih"` (in that
/// order); [`Error::NoConvergence`]; [`Error::NoValue`] when a result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing::melting_ice_into_seawater;
/// let (sa, ct) = melting_ice_into_seawater(35.0_f64, 5.0, 0.0, 0.0, -10.0).unwrap();
/// assert!((sa - 35.0).abs() < 1e-12 && (ct - 5.0).abs() < 1e-9);
/// ```
///
/// # See also
///
/// [`melting_ice_sa_ct_ratio`].
///
/// # Specification
/// Spec `spec/melting.yaml` range note (the function group): sa finite and > 0; ct and `t_ih` finite; p finite and >= 0; `w_ih` in [0, 1); fixtures: sa 5 to 40, p 0 to 4000, `w_ih` 0 to 0.1
/// Input units: `sa` g/kg; `ct` degrees C; `p` sea dbar; `w_ih` mass fraction; `t_ih` degrees C (ITS-90). Result units: g/kg, degrees C.
/// Citations: `McDougall` (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, from its exact-route functions, run unmodified; its source and the source of GSW-C were not read").
/// f32: outer arithmetic and iterations use f32; delegated ice Gibbs derivatives and seawater enthalpy/internal energy use f64 followed by rounding to f32.
pub fn melting_ice_into_seawater<T: Float>(
    sa: T,
    ct: T,
    p: T,
    w_ih: T,
    t_ih: T,
) -> Result<(T, T), Error> {
    check_positive("sa", sa)?;
    check_finite("ct", ct)?;
    check_non_negative("p", p)?;
    if !(w_ih >= T::ZERO && w_ih < T::ONE) {
        return Err(invalid("w_ih", "must be at least 0 and below 1"));
    }
    check_finite("t_ih", t_ih)?;
    let keep = T::ONE - w_ih;
    let sa_f = keep * sa;
    let h_f = keep * enthalpy(sa, ct, p)? + w_ih * enthalpy_ice(t_ih, p)?;
    let ct_f = newton(
        |x| {
            let (h, h_ct, _) = enthalpy_parts(sa_f, x, p)?;
            Ok((h - h_f, h_ct))
        },
        ct,
    )?;
    Ok((value(sa_f)?, value(ct_f)?))
}

/// CT freezing sensitivities `[dCT/dSA, dCT/dp]`, per (g/kg) and per Pa.
///
/// # Usage
/// Use for air-free freezing sensitivities; finite `sa` (g/kg) and `p` (dbar) must be nonnegative.
/// The chain rule uses entropy conservation and potential enthalpy at zero pressure.
/// At pure water the logarithmic salinity terms cancel analytically.
/// # Errors
/// [`Error::InvalidInput`] names `sa`, then `p`; freezing and conversion errors propagate,
/// including [`Error::NoConvergence`]. [`Error::NoValue`] indicates a nonfinite result.
/// # Examples
/// ```
/// use ricemath_teos10::freezing::ct_freezing_first_derivatives;
/// let [ds, dp] = ct_freezing_first_derivatives(0.0_f64, 500.0).unwrap();
/// assert!(ds < 0.0 && dp < 0.0);
/// ```
/// # See also
/// [`ct_freezing`], [`t_freezing_dsa`], [`t_freezing_dp`].
///
/// # Specification
/// Spec `spec/freezing3.yaml` range note (the function group): sa and p finite nonnegative; ct finite; inverse boundary tolerance 64 EPSILON (T0 + `abs(CT_limit)`) returns zero; `NoValue` above that tolerance; fixtures SA 0 to 40, p 0 to 5000 dbar
/// Input units: `sa` g/kg; `p` sea dbar. Result units: K/(g/kg), K/Pa.
/// Citations: IAPWS-08 (read: none; locator: "missing"); IAPWS-06 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: outer arithmetic and iterations use f32; delegated ice Gibbs derivatives and seawater enthalpy/internal energy use f64 followed by rounding to f32.
pub fn ct_freezing_first_derivatives<T: Float>(sa: T, p: T) -> Result<[T; 2], Error> {
    check_non_negative("sa", sa)?;
    check_non_negative("p", p)?;
    let (t, d, _) = freezing_terms(sa, p)?;
    let pt = pt0_from_t(sa, t, p)?;
    let a = T::from_f64(T0) + pt;
    let thermal = gibbs_unchecked(0, 2, 0, sa, t, p);
    let (dt_ds, saline) = if sa == T::ZERO {
        use crate::float::powu;
        use crate::generated::coefficients::{SALINE, SFAC};
        let (mut dilution, mut regular) = (T::ZERO, T::ZERO);
        for &(i, j, k, c) in &SALINE {
            if i == 1 {
                dilution = dilution
                    + T::from_f64(c * SFAC * 0.5)
                        * powu(t * T::from_f64(0.025), j)
                        * powu(p * T::from_f64(1e-4), k);
            } else if i == 2 {
                regular = regular
                    + T::from_f64(c * SFAC)
                        * powu(pt * T::from_f64(0.025), j)
                        * if k == 0 { T::ONE } else { T::ZERO };
                if j > 0 {
                    regular = regular
                        - a * T::from_f64(c * SFAC * 0.025 * f64::from(j))
                            * powu(t * T::from_f64(0.025), j - 1)
                            * powu(p * T::from_f64(1e-4), k);
                }
            }
        }
        (dilution / d, regular)
    } else {
        (
            t_freezing_dsa(sa, p)?,
            gibbs_unchecked(1, 0, 0, sa, pt, T::ZERO) - a * gibbs_unchecked(1, 1, 0, sa, t, p),
        )
    };
    let ds = (saline - a * thermal * dt_ds) / T::from_f64(CP0);
    let dp = -a * (gibbs_unchecked(0, 1, 1, sa, t, p) + thermal * t_freezing_dp(sa, p)?)
        / T::from_f64(CP0);
    Ok([value(ds)?, value(dp)?])
}

/// Absolute Salinity at air-free CT freezing, g/kg.
/// # Usage
/// Use finite `ct` (degrees C) and finite nonnegative `p` (dbar). Newton starts at 35.16504 g/kg.
/// CT within `64 * EPSILON * (T0 + |CT_limit|)` of pure-water freezing returns zero salinity.
/// # Errors
/// [`Error::InvalidInput`] names `ct`, then `p`; [`Error::NoValue`] means CT exceeds
/// pure-water freezing or the root is negative; [`Error::NoConvergence`] means iteration failed.
/// # Examples
/// ```
/// use ricemath_teos10::freezing::{ct_freezing, sa_freezing_from_ct};
/// let ct = ct_freezing(20.0_f64, 500.0).unwrap();
/// assert!((sa_freezing_from_ct(ct, 500.0).unwrap() - 20.0).abs() < 1e-8);
/// ```
/// # See also
/// [`ct_freezing`], [`sa_freezing_from_t`].
///
/// # Specification
/// Spec `spec/freezing3.yaml` range note (the function group): sa and p finite nonnegative; ct finite; inverse boundary tolerance 64 EPSILON (T0 + `abs(CT_limit)`) returns zero; `NoValue` above that tolerance; fixtures SA 0 to 40, p 0 to 5000 dbar
/// Input units: `ct` degrees C; `p` sea dbar. Result units: g/kg.
/// Citations: IAPWS-08 (read: none; locator: "missing"); IAPWS-06 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: outer arithmetic and iterations use f32; delegated ice Gibbs derivatives and seawater enthalpy/internal energy use f64 followed by rounding to f32.
pub fn sa_freezing_from_ct<T: Float>(ct: T, p: T) -> Result<T, Error> {
    check_finite("ct", ct)?;
    check_non_negative("p", p)?;
    let limit = ct_freezing(T::ZERO, p)?;
    // The freezing equilibrium subtracts Gibbs energies on an absolute-temperature
    // scale, so its rounding error does not vanish when CT is near zero.
    let slack = T::from_f64(64.0) * T::EPSILON * (T::from_f64(T0) + limit.abs());
    if ct > limit + slack {
        return Err(Error::NoValue {
            reason: "ct is above pure-water freezing",
        });
    }
    if ct >= limit - slack {
        return Ok(T::ZERO);
    }
    let root = newton(
        |s: T| {
            let q = s.max(T::ZERO);
            let slope = ct_freezing_first_derivatives(q, p)?[0];
            Ok((ct_freezing(q, p)? - ct + (s - q) * slope, slope))
        },
        T::from_f64(35.16504),
    )?;
    if root < T::ZERO {
        return Err(Error::NoValue {
            reason: "negative freezing salinity",
        });
    }
    value(root)
}

/// Sea pressure at air-free CT freezing, dbar.
/// # Usage
/// Use finite nonnegative `sa` (g/kg) and finite `ct` (degrees C). Newton starts at zero dbar.
/// CT within `64 * EPSILON * (T0 + |CT_limit|)` of surface freezing returns zero pressure.
/// # Errors
/// [`Error::InvalidInput`] names `sa`, then `ct`; [`Error::NoValue`] means CT exceeds
/// surface freezing or the root is negative; [`Error::NoConvergence`] means iteration failed.
/// # Examples
/// ```
/// use ricemath_teos10::freezing::{ct_freezing, pressure_freezing_ct};
/// let ct = ct_freezing(20.0_f64, 500.0).unwrap();
/// assert!((pressure_freezing_ct(20.0, ct).unwrap() - 500.0).abs() < 1e-6);
/// ```
/// # See also
/// [`ct_freezing`], [`sa_freezing_from_ct`].
///
/// # Specification
/// Spec `spec/freezing3.yaml` range note (the function group): sa and p finite nonnegative; ct finite; inverse boundary tolerance 64 EPSILON (T0 + `abs(CT_limit)`) returns zero; `NoValue` above that tolerance; fixtures SA 0 to 40, p 0 to 5000 dbar
/// Input units: `sa` g/kg; `ct` degrees C. Result units: dbar.
/// Citations: IAPWS-08 (read: none; locator: "missing"); IAPWS-06 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: outer arithmetic and iterations use f32; delegated ice Gibbs derivatives and seawater enthalpy/internal energy use f64 followed by rounding to f32.
pub fn pressure_freezing_ct<T: Float>(sa: T, ct: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_finite("ct", ct)?;
    let limit = ct_freezing(sa, T::ZERO)?;
    // Include the absolute-temperature scale of the freezing equilibrium.
    let slack = T::from_f64(64.0) * T::EPSILON * (T::from_f64(T0) + limit.abs());
    if ct > limit + slack {
        return Err(Error::NoValue {
            reason: "ct is above surface freezing",
        });
    }
    if ct >= limit - slack {
        return Ok(T::ZERO);
    }
    // Solve in u = p / 1e4 so the Newton stop rule sees a unit-sized variable.
    let scale = T::from_f64(1e4);
    let root = newton(
        |u: T| {
            let q = u.max(T::ZERO);
            let slope = ct_freezing_first_derivatives(sa, q * scale)?[1] * scale * scale;
            Ok((ct_freezing(sa, q * scale)? - ct + (u - q) * slope, slope))
        },
        T::ZERO,
    )? * scale;
    if root < T::from_f64(-1e-6) {
        return Err(Error::NoValue {
            reason: "negative freezing pressure",
        });
    }
    let root = root.max(T::ZERO);
    value(root)
}

/// Potential enthalpy of ice at air-free seawater freezing, J/kg.
/// # Usage
/// Use finite nonnegative `sa` (g/kg) and `p` (dbar); ice is brought isentropically to zero dbar.
/// # Errors
/// [`Error::InvalidInput`] names `sa`, then `p`; freezing and ice conversion errors propagate,
/// including [`Error::NoConvergence`] and [`Error::NoValue`].
/// # Examples
/// ```
/// use ricemath_teos10::freezing::pot_enthalpy_ice_freezing;
/// assert!(pot_enthalpy_ice_freezing(35.0_f64, 500.0).unwrap() < -3e5);
/// ```
/// # See also
/// [`t_freezing`], [`pt0_from_t_ice`], [`enthalpy_ice`].
///
/// # Specification
/// Spec `spec/freezing3.yaml` range note (the function group): sa and p finite nonnegative; ct finite; inverse boundary tolerance 64 EPSILON (T0 + `abs(CT_limit)`) returns zero; `NoValue` above that tolerance; fixtures SA 0 to 40, p 0 to 5000 dbar
/// Input units: `sa` g/kg; `p` sea dbar. Result units: J/kg.
/// Citations: IAPWS-08 (read: none; locator: "missing"); IAPWS-06 (read: none; locator: "missing"); TEOS-10 manual (read: none; locator: "missing"); gsw (read: none; locator: "route X values only, run unmodified; its source and the source of GSW-C were not read").
/// f32: outer arithmetic and iterations use f32; delegated ice Gibbs derivatives and seawater enthalpy/internal energy use f64 followed by rounding to f32.
pub fn pot_enthalpy_ice_freezing<T: Float>(sa: T, p: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_non_negative("p", p)?;
    enthalpy_ice(pt0_from_t_ice(t_freezing(sa, p)?, p)?, T::ZERO)
}

#[cfg(test)]
mod tests {
    use super::{EnergySum, IceEnergy};

    fn pair(hi: f64, lo: f64) -> EnergySum {
        EnergySum { hi, lo }
    }

    fn bits(x: EnergySum) -> (u64, u64) {
        (x.hi.to_bits(), x.lo.to_bits())
    }

    #[test]
    fn add_moves_the_low_parts_into_the_high_part() {
        // 1 + 2^-52 is a double, so the exact sum has no low part.
        let eps = f64::EPSILON;
        let sum = pair(1.0, 0.0).add(pair(0.0, eps));
        assert_eq!(bits(sum), ((1.0 + eps).to_bits(), 0.0_f64.to_bits()));
    }

    #[test]
    fn rounded_adds_the_low_part() {
        // 1 - 2^-53 is a double; 1 + 2^-53 rounds to 1.
        let half = f64::EPSILON / 2.0;
        assert_eq!(pair(1.0, -half).rounded().to_bits(), (1.0 - half).to_bits());
    }

    #[test]
    fn mul_keeps_every_cross_term() {
        // (2 + 1)(4 + 3) = 21 exactly, so the low part is zero.
        let product = pair(2.0, 1.0).mul(pair(4.0, 3.0));
        assert_eq!(bits(product), (21.0_f64.to_bits(), 0.0_f64.to_bits()));
    }

    #[test]
    fn div_keeps_the_remainder_of_one_third() {
        // q = fl(1/3) gives 3q = 1 - 2^-54 exactly, so the low part is 2^-54 / 3.
        let third = pair(1.0, 0.0).div(pair(3.0, 0.0));
        assert_eq!(third.hi.to_bits(), (1.0_f64 / 3.0).to_bits());
        let rest = libm::fma(third.lo, 3.0, -f64::EPSILON / 4.0);
        assert!(rest.abs() <= f64::EPSILON * f64::EPSILON / 4.0, "{rest:e}");
    }

    #[test]
    fn div_adds_a_low_remainder_at_a_power_of_two() {
        // (1 + 2^-106) / (1 - 2^-53) = 1 + 2^-53 + 2^-105 + O(2^-159).
        // The remainder is the pair (2^-53, 2^-106): 2^-53 + 2^-106 is a tie that
        // rounds to 2^-53, while 2^-53 - 2^-106 is a double, so the sign of the low
        // remainder sets the low part of the quotient.
        let half = f64::EPSILON / 2.0;
        let tiny = half * half;
        let quotient = pair(1.0, tiny).div(pair(1.0, -half));
        assert_eq!(bits(quotient), (1.0_f64.to_bits(), half.to_bits()));
    }

    #[test]
    fn ln_adds_the_first_order_low_correction() {
        // z = 3 + 4i, dz = 1 + 2i: |z| = 5 and dz / z = (11 + 2i) / 25.
        let z = IceEnergy {
            re: pair(3.0, 1.0),
            im: pair(4.0, 2.0),
        };
        let ln = z.ln();
        let re = (ln.re.hi - libm::log(5.0)) + ln.re.lo;
        let im = (ln.im.hi - libm::atan2(4.0, 3.0)) + ln.im.lo;
        assert!((re - 0.44).abs() < 1e-14, "{re:e}");
        assert!((im - 0.08).abs() < 1e-14, "{im:e}");
    }
}
