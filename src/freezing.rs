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
///
/// # References
/// Method: `docs/methods/freezing.md#t_freezing` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "equation (3.33.1), printed page 53"; read directly.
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
///
/// # References
/// Method: `docs/methods/freezing.md#ct_freezing` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "equation (3.33.1), printed page 53"; read directly.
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
///
/// # References
/// Method: `docs/methods/freezing.md#t_freezing_dsa` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "equation (3.33.4), printed page 54"; read directly.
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
///
/// # References
/// Method: `docs/methods/freezing.md#t_freezing_dp` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "equation (3.33.3), printed page 54"; read directly.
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
///
/// # References
/// Method: `docs/methods/freezing.md#latentheat_melting` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "equation (3.34.6), printed page 55"; read directly.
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
///
/// # References
/// Method: `docs/methods/freezing.md#sa_freezing_from_t` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "equation (3.33.1), printed page 53"; read directly.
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
///
/// # References
/// Method: `docs/methods/freezing.md#melting_ice_sa_ct_ratio` (kind: algorithm).
/// - formula: `McDougall`, T. J., Barker, P. M., Feistel, R., Galton-Fenzi, B. K. (2014), Melting of Ice and Sea Ice into Seawater and Frazil Ice Formation; locator "missing"; not read.
///
/// Status: the sources are not complete yet (no read source; the ratio formula of the melting of ice was not derived).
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
///
/// # References
/// Method: `docs/methods/freezing.md#melting_ice_equilibrium_sa_ct_ratio` (kind: algorithm).
/// - formula: `McDougall`, T. J., Barker, P. M., Feistel, R., Galton-Fenzi, B. K. (2014), Melting of Ice and Sea Ice into Seawater and Frazil Ice Formation; locator "missing"; not read.
///
/// Status: the sources are not complete yet (no read source; the ratio formula of the melting of ice was not derived).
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
///
/// # References
/// Method: `docs/methods/freezing.md#melting_ice_into_seawater` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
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
///
/// # References
/// Method: `docs/methods/freezing.md#ct_freezing_first_derivatives` (kind: algorithm).
/// - formula: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
///
/// Status: the sources are not complete yet (no read source; the chain rule through entropy conservation and potential enthalpy was not derived).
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
///
/// # References
/// Method: `docs/methods/freezing.md#sa_freezing_from_ct` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "equation (3.33.1), printed page 53"; read directly.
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
///
/// # References
/// Method: `docs/methods/freezing.md#pressure_freezing_ct` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "equation (3.33.1), printed page 53"; read directly.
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
///
/// # References
/// Method: `docs/methods/freezing.md#pot_enthalpy_ice_freezing` (kind: derived).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
pub fn pot_enthalpy_ice_freezing<T: Float>(sa: T, p: T) -> Result<T, Error> {
    check_non_negative("sa", sa)?;
    check_non_negative("p", p)?;
    enthalpy_ice(pt0_from_t_ice(t_freezing(sa, p)?, p)?, T::ZERO)
}

// ---- Uncertain forms (part 5): exact derivatives by the implicit function of the freezing point. ----

use crate::ct_props::{D, St, enthalpy_d, enthalpy_gradient, state_ct};
use crate::uncertain::{
    Measured, Propagated, Unavailable, Uncertain, UncertainError, check_correlation,
    check_std_devs, propagate_call, require_sa_slope, u_call,
};

/// The ice Gibbs derivative `(nt, np)` at the state, with its partial derivatives.
pub(crate) fn gi(s: &St, nt: u32, np: u32) -> D {
    let (t, p) = (s.t.v, s.p);
    let dt = gibbs_ice_unchecked(nt + 1, np, t, p);
    let dp = DBAR_TO_PA * gibbs_ice_unchecked(nt, np + 1, t, p);
    D {
        v: gibbs_ice_unchecked(nt, np, t, p),
        d: [dt * s.t.d[0], 0.0, dp + dt * s.t.d[2]],
    }
}

/// The two terms `F_t` and `F_p` of the freezing equation `F(sa, t, p) = 0`.
pub(crate) fn fterms(s: &St) -> (D, D) {
    let sa = D {
        v: s.sa,
        d: [1.0, 0.0, 0.0],
    };
    let mut d = s.g(0, 1, 0) - gi(s, 1, 0);
    let mut dp = s.g(0, 0, 1) - gi(s, 0, 1);
    if s.sa != 0.0 {
        d = d - sa * s.g(1, 1, 0);
        dp = dp - sa * s.g(1, 0, 1);
    }
    (d, dp)
}

/// The state on the freezing curve at `(sa, p)`: the base variables are `sa`, none, `p`. The
/// freezing temperature has the implicit derivative of `F = 0`, the potential temperature that of
/// the conservation of entropy. At `sa = 0` the slope with respect to `sa` is not given.
pub(crate) fn freeze_state(sa: f64, p: f64, need_sa: bool) -> Result<St, UncertainError> {
    if sa == 0.0 && need_sa {
        require_sa_slope(sa)?;
    }
    let tf = t_freezing::<f64>(sa, p)?;
    let mut s = St {
        sa,
        t: D::k(tf),
        p,
        pt: D::k(0.0),
        need_sa: sa > 0.0,
    };
    let (d, dp) = fterms(&s);
    let dtf_dsa = if sa > 0.0 {
        sa * gibbs_unchecked(2, 0, 0, sa, tf, p) / d.v
    } else {
        0.0
    };
    s.t = D {
        v: tf,
        d: [dtf_dsa, 0.0, -dp.v / d.v * DBAR_TO_PA],
    };
    finish_pt(s)
}

/// Sets the potential temperature of the state `s` (its `t` is set) with its partial derivatives.
pub(crate) fn finish_pt(mut s: St) -> Result<St, UncertainError> {
    let (sa, p, tv) = (s.sa, s.p, s.t.v);
    let pt = pt0_from_t::<f64>(sa, tv, p)?;
    let gt = s.g(0, 1, 0);
    let gtt = gibbs_unchecked(0, 2, 0, sa, pt, 0.0);
    let gst = if sa > 0.0 {
        gibbs_unchecked(1, 1, 0, sa, pt, 0.0)
    } else {
        0.0
    };
    s.pt = D {
        v: pt,
        d: [(gt.d[0] - gst) / gtt, gt.d[1] / gtt, gt.d[2] / gtt],
    };
    Ok(s)
}

fn pair(g: [f64; 3]) -> [f64; 2] {
    [g[0], g[2]]
}

fn t_freezing_gradient(v: [f64; 2], need: [bool; 2]) -> Result<[f64; 2], UncertainError> {
    Ok(pair(freeze_state(v[0], v[1], need[0])?.t.d))
}

/// The gradient `[sa, _, p]` of `ct_from_t` along the freezing state.
pub(crate) fn ct_of_state(s: &St) -> [f64; 3] {
    let a = T0 + s.pt.v;
    let gtt = gibbs_unchecked(0, 2, 0, s.sa, s.pt.v, 0.0);
    let gs = if s.sa > 0.0 {
        gibbs_unchecked(1, 0, 0, s.sa, s.pt.v, 0.0)
            - a * gibbs_unchecked(1, 1, 0, s.sa, s.pt.v, 0.0)
    } else {
        0.0
    };
    [
        (gs - a * gtt * s.pt.d[0]) / CP0,
        -a * gtt * s.pt.d[1] / CP0,
        -a * gtt * s.pt.d[2] / CP0,
    ]
}

fn ct_freezing_gradient(v: [f64; 2], need: [bool; 2]) -> Result<[f64; 2], UncertainError> {
    Ok(pair(ct_of_state(&freeze_state(v[0], v[1], need[0])?)))
}

fn t_freezing_dsa_gradient(v: [f64; 2], need: [bool; 2]) -> Result<[f64; 2], UncertainError> {
    let s = freeze_state(v[0], v[1], need[0])?;
    let (d, _) = fterms(&s);
    let sa = D {
        v: v[0],
        d: [1.0, 0.0, 0.0],
    };
    Ok(pair((sa * s.g(2, 0, 0) / d).d))
}

fn t_freezing_dp_gradient(v: [f64; 2], need: [bool; 2]) -> Result<[f64; 2], UncertainError> {
    let s = freeze_state(v[0], v[1], need[0])?;
    let (d, dp) = fterms(&s);
    Ok(pair((-dp / d).d))
}

fn latentheat_melting_gradient(v: [f64; 2], need: [bool; 2]) -> Result<[f64; 2], UncertainError> {
    let s = freeze_state(v[0], v[1], need[0])?;
    let (d, _) = fterms(&s);
    Ok(pair(((D::k(T0) + s.t) * -d).d))
}

/// The implicit derivative of the root `sa` of the equilibrium at `(t, p)`; `[t, p]`.
fn sa_freezing_from_t_gradient(v: [f64; 2], _need: [bool; 2]) -> Result<[f64; 2], UncertainError> {
    let [t, p] = v;
    let sa = sa_freezing_from_t::<f64>(t, p)?;
    if sa <= 0.0 {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "t: the slope of the salinity is infinite at the salinity 0",
        }));
    }
    let gss = gibbs_unchecked(2, 0, 0, sa, t, p);
    let d = gibbs_unchecked(0, 1, 0, sa, t, p)
        - sa * gibbs_unchecked(1, 1, 0, sa, t, p)
        - gibbs_ice_unchecked(1, 0, t, p);
    let dp = gibbs_unchecked(0, 0, 1, sa, t, p)
        - sa * gibbs_unchecked(1, 0, 1, sa, t, p)
        - gibbs_ice_unchecked(0, 1, t, p);
    Ok([d / (sa * gss), dp * DBAR_TO_PA / (sa * gss)])
}

/// The gradient `[sa, ct, p, t_ih]` of `melting_ice_sa_ct_ratio`.
fn melting_ratio_gradient(v: [f64; 4], _need: [bool; 4]) -> Result<[f64; 4], UncertainError> {
    let [sa, ct, p, t_ih] = v;
    let s = state_ct([sa, ct, p], [true; 3])?;
    let sa_d = D {
        v: sa,
        d: [1.0, 0.0, 0.0],
    };
    let h = enthalpy_d(&s);
    let h_ct = D::k(CP0) * (D::k(T0) + s.t) / s.big_pt();
    let h_sa = s.g(1, 0, 0) - (D::k(T0) + s.t) * s.g_surface_s() / s.big_pt();
    let (hice, hice_t, hice_p) = ice_enthalpy(t_ih, p)?;
    let h_ih = D {
        v: hice,
        d: [0.0, 0.0, hice_p],
    };
    let den = h - h_ih - sa_d * h_sa;
    let r = sa_d * h_ct / den;
    Ok([r.d[0], r.d[1], r.d[2], r.v * hice_t / den.v])
}

/// The ice enthalpy with its derivative with respect to `t_ih` and to `p` (per dbar).
fn ice_enthalpy(t: f64, p: f64) -> Result<(f64, f64, f64), UncertainError> {
    let h = enthalpy_ice::<f64>(t, p)?;
    let ht = -(T0 + t) * gibbs_ice_unchecked(2, 0, t, p);
    let hp =
        DBAR_TO_PA * (gibbs_ice_unchecked(0, 1, t, p) - (T0 + t) * gibbs_ice_unchecked(1, 1, t, p));
    Ok((h, ht, hp))
}

fn melting_equilibrium_gradient(v: [f64; 2], _need: [bool; 2]) -> Result<[f64; 2], UncertainError> {
    let [sa, p] = v;
    let s = freeze_state(sa, p, true)?;
    let ct_f = ct_freezing::<f64>(sa, p)?;
    let cg = ct_of_state(&s);
    let mg = melting_ratio_gradient([sa, ct_f, p, s.t.v], [true; 4])?;
    Ok([
        mg[0] + mg[1] * cg[0] + mg[3] * s.t.d[0],
        mg[2] + mg[1] * cg[2] + mg[3] * s.t.d[2],
    ])
}

/// The gradient `[sa, p]` of output `k` (0: `ct_freezing` by `sa`, 1: by `p`).
fn ct_freezing_first_gradient(
    v: [f64; 2],
    _need: [bool; 2],
    k: usize,
) -> Result<[f64; 2], UncertainError> {
    let [sa, p] = v;
    if sa <= 0.0 {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "sa: the slope of the derivative is infinite at sa = 0",
        }));
    }
    let s = freeze_state(sa, p, true)?;
    let (d, dpv) = fterms(&s);
    let sa_d = D {
        v: sa,
        d: [1.0, 0.0, 0.0],
    };
    let a = s.big_pt();
    let thermal = s.g(0, 2, 0);
    let dt_ds = sa_d * s.g(2, 0, 0) / d;
    let saline = s.g_surface_s() - a * s.g(1, 1, 0);
    let out = if k == 0 {
        (saline - a * thermal * dt_ds) / D::k(CP0)
    } else {
        -a * (s.g(0, 1, 1) + thermal * (-dpv / d)) / D::k(CP0)
    };
    Ok(pair(out.d))
}

/// The gradient `[sa, ct, p, w_ih, t_ih]` of output `k` of `melting_ice_into_seawater`.
fn melting_into_gradient(
    v: [f64; 5],
    _need: [bool; 5],
    k: usize,
) -> Result<[f64; 5], UncertainError> {
    let [sa, ct, p, w, t_ih] = v;
    let keep = 1.0 - w;
    let dsa_f = [keep, 0.0, 0.0, -sa, 0.0];
    if k == 0 {
        return Ok(dsa_f);
    }
    let ct_f = melting_ice_into_seawater::<f64>(sa, ct, p, w, t_ih)?.1;
    let hg = enthalpy_gradient([sa, ct, p], [true; 3])?;
    let fg = enthalpy_gradient([keep * sa, ct_f, p], [true; 3])?;
    let h = enthalpy::<f64>(sa, ct, p)?;
    let (hice, hice_t, hice_p) = ice_enthalpy(t_ih, p)?;
    let dh_f = [
        keep * hg[0],
        keep * hg[1],
        keep * hg[2] + w * hice_p,
        hice - h,
        w * hice_t,
    ];
    let mut out = [0.0; 5];
    for (i, ((o, dh), dsa)) in out.iter_mut().zip(dh_f).zip(dsa_f).enumerate() {
        let dp = if i == 2 { 1.0 } else { 0.0 };
        *o = (dh - fg[0] * dsa - fg[2] * dp) / fg[1];
    }
    Ok(out)
}

/// Gives [`melting_ice_into_seawater`] with a standard deviation for each of its 2 outputs
/// (`sa_f`, `ct_f`), from one [`Measured`] for each of `sa`, `ct`, `p`, `w_ih`, `t_ih`. Each value has
/// the same bits as the plain result. The `sa_f` slope is exact; the `ct_f` slope is the implicit
/// derivative of the enthalpy balance. The warning `near_limit` names the first input with a lower
/// limit 0 whose value minus 2 `std_dev` is below 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`melting_ice_into_seawater`].
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`melting_ice_into_seawater`] for the whole call;
/// each output is a `Result` of its own.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing::{melting_ice_into_seawater, melting_ice_into_seawater_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = melting_ice_into_seawater_u(
///     Measured::new(35.0_f64, 0.01).unwrap(),
///     Measured::exact(5.0),
///     Measured::exact(0.0),
///     Measured::exact(0.1),
///     Measured::exact(-10.0),
/// )
/// .unwrap();
/// let plain = melting_ice_into_seawater(35.0_f64, 5.0, 0.0, 0.1, -10.0).unwrap();
/// assert_eq!(r[0].unwrap().value.to_bits(), plain.0.to_bits());
/// assert!(r[1].unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`melting_ice_into_seawater_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`melting_ice_into_seawater`]: the plain call.
///
/// # References
/// Same method and sources as `melting_ice_into_seawater`.
pub fn melting_ice_into_seawater_u<T: Float>(
    sa: Measured<T>,
    ct: Measured<T>,
    p: Measured<T>,
    w_ih: Measured<T>,
    t_ih: Measured<T>,
) -> Result<[Result<Uncertain<T>, UncertainError>; 2], UncertainError> {
    let (a, b) = melting_ice_into_seawater(
        sa.value(),
        ct.value(),
        p.value(),
        w_ih.value(),
        t_ih.value(),
    )?;
    let mut idx = 0_usize;
    Ok([a, b].map(|pv| {
        let k = idx;
        idx = idx.wrapping_add(1);
        u_call(
            pv,
            [
                sa.value(),
                ct.value(),
                p.value(),
                w_ih.value(),
                t_ih.value(),
            ],
            [
                sa.std_dev(),
                ct.std_dev(),
                p.std_dev(),
                w_ih.std_dev(),
                t_ih.std_dev(),
            ],
            [true, false, true, true, false],
            ["sa", "ct", "p", "w_ih", "t_ih"],
            |v, need| melting_into_gradient(v, need, k),
        )
    }))
}

/// Gives [`melting_ice_into_seawater`] with the gradient of each output, for arrays of value and
/// `std_dev` and an optional correlation matrix. The gradient holds the partial derivative of
/// every input, also of an exact input.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradients.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] and the plain error as
/// [`UncertainError::Plain`], each for the whole call.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing::melting_ice_into_seawater_propagate;
/// let r = melting_ice_into_seawater_propagate(
///     [35.0_f64, 5.0, 0.0, 0.1, -10.0],
///     [0.01, 0.0, 0.0, 0.0, 0.0],
///     None,
/// )
/// .unwrap();
/// assert!(r[1].as_ref().unwrap().output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`melting_ice_into_seawater_u`]: one measured number for each input.
/// - [`melting_ice_into_seawater`]: the plain call.
///
/// # References
/// Same method and sources as `melting_ice_into_seawater`.
pub fn melting_ice_into_seawater_propagate<T: Float>(
    value: [T; 5],
    std_dev: [T; 5],
    correlation: Option<&[[T; 5]; 5]>,
) -> Result<[Result<Propagated<T, 5>, UncertainError>; 2], UncertainError> {
    let [sa, ct, p, w_ih, t_ih] = value;
    let (a, b) = melting_ice_into_seawater(sa, ct, p, w_ih, t_ih)?;
    let names = ["sa", "ct", "p", "w_ih", "t_ih"];
    check_std_devs(&std_dev, &names)?;
    if let Some(r) = correlation {
        check_correlation(r)?;
    }
    let mut idx = 0_usize;
    Ok([a, b].map(|pv| {
        let k = idx;
        idx = idx.wrapping_add(1);
        propagate_call(
            pv,
            value,
            std_dev,
            correlation,
            [true, false, true, true, false],
            names,
            |v, need| melting_into_gradient(v, need, k),
        )
    }))
}

/// Gives [`ct_freezing_first_derivatives`] with a standard deviation for each of its 2 outputs
/// (the derivative by `sa` and by `p`), from one [`Measured`] for each of `sa`, `p`. Each value has
/// the same bits as the plain result. At `sa = 0` the slope of both outputs is not finite, so
/// each output is `Err(UncertainError::Unavailable)` when an input has a `std_dev` above 0. The
/// warning `near_limit` names the first input with a lower limit 0 whose value minus 2 `std_dev`
/// is below 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`ct_freezing_first_derivatives`].
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`ct_freezing_first_derivatives`] for the whole
/// call; each output is a `Result` of its own.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing::{ct_freezing_first_derivatives, ct_freezing_first_derivatives_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = ct_freezing_first_derivatives_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(1000.0)).unwrap();
/// let plain = ct_freezing_first_derivatives(35.0_f64, 1000.0).unwrap();
/// assert_eq!(r[0].unwrap().value.to_bits(), plain[0].to_bits());
/// assert!(r[1].unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`ct_freezing_first_derivatives_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`ct_freezing_first_derivatives`]: the plain call.
///
/// # References
/// Same method and sources as `ct_freezing_first_derivatives`.
/// Status: the sources are not complete yet (same as `ct_freezing_first_derivatives`, which is incomplete).
pub fn ct_freezing_first_derivatives_u<T: Float>(
    sa: Measured<T>,
    p: Measured<T>,
) -> Result<[Result<Uncertain<T>, UncertainError>; 2], UncertainError> {
    let plain = ct_freezing_first_derivatives(sa.value(), p.value())?;
    let mut idx = 0_usize;
    Ok(plain.map(|pv| {
        let k = idx;
        idx = idx.wrapping_add(1);
        u_call(
            pv,
            [sa.value(), p.value()],
            [sa.std_dev(), p.std_dev()],
            [true, true],
            ["sa", "p"],
            |v, need| ct_freezing_first_gradient(v, need, k),
        )
    }))
}

/// Gives [`ct_freezing_first_derivatives`] with the gradient of each output, for arrays of value
/// and `std_dev` and an optional correlation matrix. The gradient holds the partial derivative of
/// every input, also of an exact input. At `sa = 0` each output is unavailable.
///
/// # Usage
///
/// Use it when inputs come as arrays with a correlation matrix and you need the gradients.
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] and the plain error as
/// [`UncertainError::Plain`], each for the whole call.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing::ct_freezing_first_derivatives_propagate;
/// let r = ct_freezing_first_derivatives_propagate([35.0_f64, 1000.0], [0.01, 0.0], None).unwrap();
/// assert!(r[0].as_ref().unwrap().output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`ct_freezing_first_derivatives_u`]: one measured number for each input.
/// - [`ct_freezing_first_derivatives`]: the plain call.
///
/// # References
/// Same method and sources as `ct_freezing_first_derivatives`.
/// Status: the sources are not complete yet (same as `ct_freezing_first_derivatives`, which is incomplete).
pub fn ct_freezing_first_derivatives_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<[Result<Propagated<T, 2>, UncertainError>; 2], UncertainError> {
    let [sa, p] = value;
    let plain = ct_freezing_first_derivatives(sa, p)?;
    check_std_devs(&std_dev, &["sa", "p"])?;
    if let Some(r) = correlation {
        check_correlation(r)?;
    }
    let mut idx = 0_usize;
    Ok(plain.map(|pv| {
        let k = idx;
        idx = idx.wrapping_add(1);
        propagate_call(
            pv,
            value,
            std_dev,
            correlation,
            [true, true],
            ["sa", "p"],
            |v, need| ct_freezing_first_gradient(v, need, k),
        )
    }))
}

/// Gives [`t_freezing`] with a standard deviation, from one [`Measured`] for each of `sa`, `p`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. At `sa = 0` the result is an error when `sa` has a `std_dev` above 0 (this form does not give the one-sided slope).
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`t_freezing`]. The result is in degrees C.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`t_freezing`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing::{t_freezing, t_freezing_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = t_freezing_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(1000.0_f64)).unwrap();
/// assert_eq!(r.value.to_bits(), t_freezing(35.0_f64, 1000.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`t_freezing_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`t_freezing`]: the plain call.
///
/// # References
/// Same method and sources as `t_freezing`.
pub fn t_freezing_u<T: Float>(
    sa: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = t_freezing(sa.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), p.value()],
        [sa.std_dev(), p.std_dev()],
        [true, true],
        ["sa", "p"],
        t_freezing_gradient,
    )
}

/// Gives [`t_freezing`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite gives [`UncertainError::Unavailable`].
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
/// use ricemath_teos10::freezing::t_freezing_propagate;
/// let r = t_freezing_propagate([35.0_f64, 1000.0_f64], [0.01, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`t_freezing_u`]: one measured number for each input.
/// - [`t_freezing`]: the plain call.
///
/// # References
/// Same method and sources as `t_freezing`.
pub fn t_freezing_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [sa, p] = value;
    let plain = t_freezing(sa, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, true],
        ["sa", "p"],
        t_freezing_gradient,
    )
}

/// Gives [`ct_freezing`] with a standard deviation, from one [`Measured`] for each of `sa`, `p`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. At `sa = 0` the result is an error when `sa` has a `std_dev` above 0 (this form does not give the one-sided slope).
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`ct_freezing`]. The result is in degrees C.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`ct_freezing`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing::{ct_freezing, ct_freezing_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = ct_freezing_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(1000.0_f64)).unwrap();
/// assert_eq!(r.value.to_bits(), ct_freezing(35.0_f64, 1000.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`ct_freezing_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`ct_freezing`]: the plain call.
///
/// # References
/// Same method and sources as `ct_freezing`.
pub fn ct_freezing_u<T: Float>(
    sa: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = ct_freezing(sa.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), p.value()],
        [sa.std_dev(), p.std_dev()],
        [true, true],
        ["sa", "p"],
        ct_freezing_gradient,
    )
}

/// Gives [`ct_freezing`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite gives [`UncertainError::Unavailable`].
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
/// use ricemath_teos10::freezing::ct_freezing_propagate;
/// let r = ct_freezing_propagate([35.0_f64, 1000.0_f64], [0.01, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`ct_freezing_u`]: one measured number for each input.
/// - [`ct_freezing`]: the plain call.
///
/// # References
/// Same method and sources as `ct_freezing`.
pub fn ct_freezing_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [sa, p] = value;
    let plain = ct_freezing(sa, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, true],
        ["sa", "p"],
        ct_freezing_gradient,
    )
}

/// Gives [`t_freezing_dsa`] with a standard deviation, from one [`Measured`] for each of `sa`, `p`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. At `sa = 0` the result is an error when `sa` has a `std_dev` above 0 (this form does not give the one-sided slope).
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`t_freezing_dsa`]. The result is in K per g/kg.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`t_freezing_dsa`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing::{t_freezing_dsa, t_freezing_dsa_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = t_freezing_dsa_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(1000.0_f64)).unwrap();
/// assert_eq!(r.value.to_bits(), t_freezing_dsa(35.0_f64, 1000.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`t_freezing_dsa_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`t_freezing_dsa`]: the plain call.
///
/// # References
/// Same method and sources as `t_freezing_dsa`.
pub fn t_freezing_dsa_u<T: Float>(
    sa: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = t_freezing_dsa(sa.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), p.value()],
        [sa.std_dev(), p.std_dev()],
        [true, true],
        ["sa", "p"],
        t_freezing_dsa_gradient,
    )
}

/// Gives [`t_freezing_dsa`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite gives [`UncertainError::Unavailable`].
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
/// use ricemath_teos10::freezing::t_freezing_dsa_propagate;
/// let r = t_freezing_dsa_propagate([35.0_f64, 1000.0_f64], [0.01, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`t_freezing_dsa_u`]: one measured number for each input.
/// - [`t_freezing_dsa`]: the plain call.
///
/// # References
/// Same method and sources as `t_freezing_dsa`.
pub fn t_freezing_dsa_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [sa, p] = value;
    let plain = t_freezing_dsa(sa, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, true],
        ["sa", "p"],
        t_freezing_dsa_gradient,
    )
}

/// Gives [`t_freezing_dp`] with a standard deviation, from one [`Measured`] for each of `sa`, `p`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. At `sa = 0` the result is an error when `sa` has a `std_dev` above 0 (this form does not give the one-sided slope).
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`t_freezing_dp`]. The result is in K/Pa.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`t_freezing_dp`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing::{t_freezing_dp, t_freezing_dp_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = t_freezing_dp_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(1000.0_f64)).unwrap();
/// assert_eq!(r.value.to_bits(), t_freezing_dp(35.0_f64, 1000.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`t_freezing_dp_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`t_freezing_dp`]: the plain call.
///
/// # References
/// Same method and sources as `t_freezing_dp`.
pub fn t_freezing_dp_u<T: Float>(
    sa: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = t_freezing_dp(sa.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), p.value()],
        [sa.std_dev(), p.std_dev()],
        [true, true],
        ["sa", "p"],
        t_freezing_dp_gradient,
    )
}

/// Gives [`t_freezing_dp`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite gives [`UncertainError::Unavailable`].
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
/// use ricemath_teos10::freezing::t_freezing_dp_propagate;
/// let r = t_freezing_dp_propagate([35.0_f64, 1000.0_f64], [0.01, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`t_freezing_dp_u`]: one measured number for each input.
/// - [`t_freezing_dp`]: the plain call.
///
/// # References
/// Same method and sources as `t_freezing_dp`.
pub fn t_freezing_dp_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [sa, p] = value;
    let plain = t_freezing_dp(sa, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, true],
        ["sa", "p"],
        t_freezing_dp_gradient,
    )
}

/// Gives [`latentheat_melting`] with a standard deviation, from one [`Measured`] for each of `sa`, `p`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. At `sa = 0` the result is an error when `sa` has a `std_dev` above 0 (this form does not give the one-sided slope).
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`latentheat_melting`]. The result is in J/kg.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`latentheat_melting`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing::{latentheat_melting, latentheat_melting_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = latentheat_melting_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(1000.0_f64)).unwrap();
/// assert_eq!(r.value.to_bits(), latentheat_melting(35.0_f64, 1000.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`latentheat_melting_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`latentheat_melting`]: the plain call.
///
/// # References
/// Same method and sources as `latentheat_melting`.
pub fn latentheat_melting_u<T: Float>(
    sa: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = latentheat_melting(sa.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), p.value()],
        [sa.std_dev(), p.std_dev()],
        [true, true],
        ["sa", "p"],
        latentheat_melting_gradient,
    )
}

/// Gives [`latentheat_melting`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite gives [`UncertainError::Unavailable`].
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
/// use ricemath_teos10::freezing::latentheat_melting_propagate;
/// let r = latentheat_melting_propagate([35.0_f64, 1000.0_f64], [0.01, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`latentheat_melting_u`]: one measured number for each input.
/// - [`latentheat_melting`]: the plain call.
///
/// # References
/// Same method and sources as `latentheat_melting`.
pub fn latentheat_melting_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [sa, p] = value;
    let plain = latentheat_melting(sa, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, true],
        ["sa", "p"],
        latentheat_melting_gradient,
    )
}

/// Gives [`sa_freezing_from_t`] with a standard deviation, from one [`Measured`] for each of `t`, `p`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. The slope is the implicit derivative of the equilibrium equation. At the root `sa = 0` the slope is infinite: the result is an error when an input has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`sa_freezing_from_t`]. The result is in g/kg.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`sa_freezing_from_t`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing::{sa_freezing_from_t, sa_freezing_from_t_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = sa_freezing_from_t_u(Measured::new(-2.0_f64, 0.01).unwrap(), Measured::exact(0.0_f64)).unwrap();
/// assert_eq!(r.value.to_bits(), sa_freezing_from_t(-2.0_f64, 0.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`sa_freezing_from_t_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`sa_freezing_from_t`]: the plain call.
///
/// # References
/// Same method and sources as `sa_freezing_from_t`.
pub fn sa_freezing_from_t_u<T: Float>(
    t: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = sa_freezing_from_t(t.value(), p.value())?;
    u_call(
        plain,
        [t.value(), p.value()],
        [t.std_dev(), p.std_dev()],
        [false, true],
        ["t", "p"],
        sa_freezing_from_t_gradient,
    )
}

/// Gives [`sa_freezing_from_t`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite gives [`UncertainError::Unavailable`].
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
/// use ricemath_teos10::freezing::sa_freezing_from_t_propagate;
/// let r = sa_freezing_from_t_propagate([-2.0_f64, 0.0_f64], [0.01, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`sa_freezing_from_t_u`]: one measured number for each input.
/// - [`sa_freezing_from_t`]: the plain call.
///
/// # References
/// Same method and sources as `sa_freezing_from_t`.
pub fn sa_freezing_from_t_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [t, p] = value;
    let plain = sa_freezing_from_t(t, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [false, true],
        ["t", "p"],
        sa_freezing_from_t_gradient,
    )
}

/// Gives [`melting_ice_sa_ct_ratio`] with a standard deviation, from one [`Measured`] for each of `sa`, `ct`, `p`, `t_ih`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. At `sa = 0` the result is an error when `sa` has a `std_dev` above 0 (this form does not give the one-sided slope).
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`melting_ice_sa_ct_ratio`]. The result is in g/kg per K.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`melting_ice_sa_ct_ratio`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing::{melting_ice_sa_ct_ratio, melting_ice_sa_ct_ratio_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = melting_ice_sa_ct_ratio_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(0.0_f64), Measured::exact(0.0_f64), Measured::exact(-10.0_f64)).unwrap();
/// assert_eq!(r.value.to_bits(), melting_ice_sa_ct_ratio(35.0_f64, 0.0_f64, 0.0_f64, -10.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`melting_ice_sa_ct_ratio_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`melting_ice_sa_ct_ratio`]: the plain call.
///
/// # References
/// Same method and sources as `melting_ice_sa_ct_ratio`.
/// Status: the sources are not complete yet (same as `melting_ice_sa_ct_ratio`, which is incomplete).
pub fn melting_ice_sa_ct_ratio_u<T: Float>(
    sa: Measured<T>,
    ct: Measured<T>,
    p: Measured<T>,
    t_ih: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = melting_ice_sa_ct_ratio(sa.value(), ct.value(), p.value(), t_ih.value())?;
    u_call(
        plain,
        [sa.value(), ct.value(), p.value(), t_ih.value()],
        [sa.std_dev(), ct.std_dev(), p.std_dev(), t_ih.std_dev()],
        [true, false, true, false],
        ["sa", "ct", "p", "t_ih"],
        melting_ratio_gradient,
    )
}

/// Gives [`melting_ice_sa_ct_ratio`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite gives [`UncertainError::Unavailable`].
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
/// use ricemath_teos10::freezing::melting_ice_sa_ct_ratio_propagate;
/// let r = melting_ice_sa_ct_ratio_propagate([35.0_f64, 0.0_f64, 0.0_f64, -10.0_f64], [0.01, 0.0, 0.0, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`melting_ice_sa_ct_ratio_u`]: one measured number for each input.
/// - [`melting_ice_sa_ct_ratio`]: the plain call.
///
/// # References
/// Same method and sources as `melting_ice_sa_ct_ratio`.
/// Status: the sources are not complete yet (same as `melting_ice_sa_ct_ratio`, which is incomplete).
pub fn melting_ice_sa_ct_ratio_propagate<T: Float>(
    value: [T; 4],
    std_dev: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [sa, ct, p, t_ih] = value;
    let plain = melting_ice_sa_ct_ratio(sa, ct, p, t_ih)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false, true, false],
        ["sa", "ct", "p", "t_ih"],
        melting_ratio_gradient,
    )
}

/// Gives [`melting_ice_equilibrium_sa_ct_ratio`] with a standard deviation, from one [`Measured`] for each of `sa`, `p`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input with a lower limit 0 whose value minus 2
/// `std_dev` is below 0. At `sa = 0` the result is an error when `sa` has a `std_dev` above 0 (this form does not give the one-sided slope).
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`melting_ice_equilibrium_sa_ct_ratio`]. The result is in g/kg per K.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`melting_ice_equilibrium_sa_ct_ratio`]; [`UncertainError::Unavailable`] when
/// the slope is infinite or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing::{melting_ice_equilibrium_sa_ct_ratio, melting_ice_equilibrium_sa_ct_ratio_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = melting_ice_equilibrium_sa_ct_ratio_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(0.0_f64)).unwrap();
/// assert_eq!(r.value.to_bits(), melting_ice_equilibrium_sa_ct_ratio(35.0_f64, 0.0_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`melting_ice_equilibrium_sa_ct_ratio_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`melting_ice_equilibrium_sa_ct_ratio`]: the plain call.
///
/// # References
/// Same method and sources as `melting_ice_equilibrium_sa_ct_ratio`.
/// Status: the sources are not complete yet (same as `melting_ice_equilibrium_sa_ct_ratio`, which is incomplete).
pub fn melting_ice_equilibrium_sa_ct_ratio_u<T: Float>(
    sa: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = melting_ice_equilibrium_sa_ct_ratio(sa.value(), p.value())?;
    u_call(
        plain,
        [sa.value(), p.value()],
        [sa.std_dev(), p.std_dev()],
        [true, true],
        ["sa", "p"],
        melting_equilibrium_gradient,
    )
}

/// Gives [`melting_ice_equilibrium_sa_ct_ratio`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite gives [`UncertainError::Unavailable`].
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
/// use ricemath_teos10::freezing::melting_ice_equilibrium_sa_ct_ratio_propagate;
/// let r = melting_ice_equilibrium_sa_ct_ratio_propagate([35.0_f64, 0.0_f64], [0.01, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`melting_ice_equilibrium_sa_ct_ratio_u`]: one measured number for each input.
/// - [`melting_ice_equilibrium_sa_ct_ratio`]: the plain call.
///
/// # References
/// Same method and sources as `melting_ice_equilibrium_sa_ct_ratio`.
/// Status: the sources are not complete yet (same as `melting_ice_equilibrium_sa_ct_ratio`, which is incomplete).
pub fn melting_ice_equilibrium_sa_ct_ratio_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [sa, p] = value;
    let plain = melting_ice_equilibrium_sa_ct_ratio(sa, p)?;
    propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, true],
        ["sa", "p"],
        melting_equilibrium_gradient,
    )
}

// ---- Uncertain forms (part 6): inverse freezing functions and the ice enthalpy at freezing. ----

use crate::uncertain::{corner_p, corner_u, std_from_gradient};

/// The gradient of `sa_freezing_from_ct` over `[ct, p]`, or (`pressure` true) of
/// `pressure_freezing_ct` over `[sa, ct]`: the implicit derivative of `ct_freezing`.
fn inverse_gradient(v: [f64; 2], pressure: bool) -> Result<[f64; 2], UncertainError> {
    if pressure {
        let [sa, ct] = v;
        let p = pressure_freezing_ct::<f64>(sa, ct)?;
        let [cs, cp] = ct_freezing_first_derivatives::<f64>(sa, p)?;
        let cpd = cp * DBAR_TO_PA;
        return Ok([-cs / cpd, 1.0 / cpd]);
    }
    let [ct, p] = v;
    let sa = sa_freezing_from_ct::<f64>(ct, p)?;
    let [cs, cp] = ct_freezing_first_derivatives::<f64>(sa, p)?;
    Ok([1.0 / cs, -cp * DBAR_TO_PA / cs])
}

/// The decision of the clamp of the inverse freezing functions at `sa = 0` (or, with `pressure`,
/// at `p = 0`): the margin `ct - limit` with its standard deviation, and the step of the value
/// across the 64-epsilon slack.
fn clamp_near(
    v: [f64; 2],
    u: [f64; 2],
    r: Option<&[[f64; 2]; 2]>,
    pressure: bool,
) -> (Option<&'static str>, f64) {
    let (sa, p, ct) = if pressure {
        (v[0], 0.0, v[1])
    } else {
        (0.0, v[1], v[0])
    };
    let (Ok(limit), Ok([cs, cp])) = (
        ct_freezing::<f64>(sa, p),
        ct_freezing_first_derivatives::<f64>(sa, p),
    ) else {
        return (None, 0.0);
    };
    let (grad, slope) = if pressure {
        ([-cs, 1.0], cp * DBAR_TO_PA)
    } else {
        ([1.0, -cp * DBAR_TO_PA], cs)
    };
    let margin = ct - limit;
    if margin.abs() <= 2.0 * std_from_gradient(&grad, &u, r) {
        let slack = 64.0 * f64::EPSILON * (T0 + limit.abs());
        (Some("ct"), slack / slope.abs())
    } else {
        (None, 0.0)
    }
}

/// The gradient `[sa, p]` of the potential enthalpy of ice at the freezing point.
pub(crate) fn pot_enthalpy_ice_freezing_gradient(
    v: [f64; 2],
    need: [bool; 2],
    _u: [f64; 2],
    _r: Option<&[[f64; 2]; 2]>,
) -> Result<[f64; 2], UncertainError> {
    let s = freeze_state(v[0], v[1], need[0])?;
    let (t, p) = (s.t.v, s.p);
    let pt0 = pt0_from_t_ice::<f64>(t, p)?;
    let gtt0 = gibbs_ice_unchecked(2, 0, pt0, 0.0);
    let gtt = gibbs_ice_unchecked(2, 0, t, p);
    let gtp = DBAR_TO_PA * gibbs_ice_unchecked(1, 1, t, p);
    let hice_t = -(T0 + pt0) * gtt0;
    Ok([
        hice_t * gtt * s.t.d[0] / gtt0,
        hice_t * (gtt * s.t.d[2] + gtp) / gtt0,
    ])
}

/// Gives [`sa_freezing_from_ct`] with a standard deviation, from one [`Measured`] for each of `ct`, `p`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input whose nominal value +/- 2 `std_dev`
/// leaves its range or reaches a corner. Near the clamp to `sa = 0` the result is a corner: the warning names `ct` and the step is added.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`sa_freezing_from_ct`]. The result is in g/kg.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`sa_freezing_from_ct`]; [`UncertainError::Unavailable`] when
/// the slope is infinite, has no single value, or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing::{sa_freezing_from_ct, sa_freezing_from_ct_u};
/// use ricemath_teos10::uncertain::Measured;
/// let ct = ricemath_teos10::freezing::ct_freezing(20.0_f64, 500.0).unwrap();
/// let r = sa_freezing_from_ct_u(Measured::new(ct, 0.01).unwrap(), Measured::exact(500.0_f64)).unwrap();
/// assert_eq!(r.value.to_bits(), sa_freezing_from_ct(ct, 500.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`sa_freezing_from_ct_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`sa_freezing_from_ct`]: the plain call.
///
/// # References
/// Same method and sources as `sa_freezing_from_ct`.
pub fn sa_freezing_from_ct_u<T: Float>(
    ct: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = sa_freezing_from_ct(ct.value(), p.value())?;
    let vf = [ct.value(), p.value()].map(Float::to_f64);
    let uf = [ct.std_dev(), p.std_dev()].map(Float::to_f64);
    let rfr: Option<&[[f64; 2]; 2]> = None;
    let r = u_call(
        plain,
        [ct.value(), p.value()],
        [ct.std_dev(), p.std_dev()],
        [false, true],
        ["ct", "p"],
        |v, _| inverse_gradient(v, false),
    )?;
    let (near, step) = if uf.iter().all(|&x| x == 0.0) {
        (None, 0.0)
    } else {
        clamp_near(vf, uf, rfr, false)
    };
    Ok(corner_u(r, near, step))
}

/// Gives [`sa_freezing_from_ct`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite or has no single value gives
/// [`UncertainError::Unavailable`]. Near the clamp to `sa = 0` the result is a corner: the warning names `ct` and the step is added.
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
/// use ricemath_teos10::freezing::sa_freezing_from_ct_propagate;
/// let r = sa_freezing_from_ct_propagate([-1.2_f64, 500.0], [0.01, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`sa_freezing_from_ct_u`]: one measured number for each input.
/// - [`sa_freezing_from_ct`]: the plain call.
///
/// # References
/// Same method and sources as `sa_freezing_from_ct`.
pub fn sa_freezing_from_ct_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [ct, p] = value;
    let plain = sa_freezing_from_ct(ct, p)?;
    let vf = value.map(Float::to_f64);
    let uf = std_dev.map(Float::to_f64);
    let rf = correlation.map(|r| r.map(|row| row.map(Float::to_f64)));
    let rfr = rf.as_ref();
    let r = propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [false, true],
        ["ct", "p"],
        |v, _| inverse_gradient(v, false),
    )?;
    let (near, step) = if uf.iter().all(|&x| x == 0.0) {
        (None, 0.0)
    } else {
        clamp_near(vf, uf, rfr, false)
    };
    Ok(corner_p(r, near, step))
}

/// Gives [`pressure_freezing_ct`] with a standard deviation, from one [`Measured`] for each of `sa`, `ct`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input whose nominal value +/- 2 `std_dev`
/// leaves its range or reaches a corner. Near the clamp to `p = 0` the result is a corner: the warning names `ct` and the step is added.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`pressure_freezing_ct`]. The result is in dbar.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`pressure_freezing_ct`]; [`UncertainError::Unavailable`] when
/// the slope is infinite, has no single value, or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing::{pressure_freezing_ct, pressure_freezing_ct_u};
/// use ricemath_teos10::uncertain::Measured;
/// let ct = ricemath_teos10::freezing::ct_freezing(20.0_f64, 500.0).unwrap();
/// let r = pressure_freezing_ct_u(Measured::exact(20.0_f64), Measured::new(ct, 0.01).unwrap()).unwrap();
/// assert_eq!(r.value.to_bits(), pressure_freezing_ct(20.0, ct).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`pressure_freezing_ct_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`pressure_freezing_ct`]: the plain call.
///
/// # References
/// Same method and sources as `pressure_freezing_ct`.
pub fn pressure_freezing_ct_u<T: Float>(
    sa: Measured<T>,
    ct: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = pressure_freezing_ct(sa.value(), ct.value())?;
    let vf = [sa.value(), ct.value()].map(Float::to_f64);
    let uf = [sa.std_dev(), ct.std_dev()].map(Float::to_f64);
    let rfr: Option<&[[f64; 2]; 2]> = None;
    let r = u_call(
        plain,
        [sa.value(), ct.value()],
        [sa.std_dev(), ct.std_dev()],
        [true, false],
        ["sa", "ct"],
        |v, _| inverse_gradient(v, true),
    )?;
    let (near, step) = if uf.iter().all(|&x| x == 0.0) {
        (None, 0.0)
    } else {
        clamp_near(vf, uf, rfr, true)
    };
    Ok(corner_u(r, near, step))
}

/// Gives [`pressure_freezing_ct`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite or has no single value gives
/// [`UncertainError::Unavailable`]. Near the clamp to `p = 0` the result is a corner: the warning names `ct` and the step is added.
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
/// use ricemath_teos10::freezing::pressure_freezing_ct_propagate;
/// let r = pressure_freezing_ct_propagate([20.0_f64, -1.2], [0.0, 0.01], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`pressure_freezing_ct_u`]: one measured number for each input.
/// - [`pressure_freezing_ct`]: the plain call.
///
/// # References
/// Same method and sources as `pressure_freezing_ct`.
pub fn pressure_freezing_ct_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [sa, ct] = value;
    let plain = pressure_freezing_ct(sa, ct)?;
    let vf = value.map(Float::to_f64);
    let uf = std_dev.map(Float::to_f64);
    let rf = correlation.map(|r| r.map(|row| row.map(Float::to_f64)));
    let rfr = rf.as_ref();
    let r = propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, false],
        ["sa", "ct"],
        |v, _| inverse_gradient(v, true),
    )?;
    let (near, step) = if uf.iter().all(|&x| x == 0.0) {
        (None, 0.0)
    } else {
        clamp_near(vf, uf, rfr, true)
    };
    Ok(corner_p(r, near, step))
}

/// Gives [`pot_enthalpy_ice_freezing`] with a standard deviation, from one [`Measured`] for each of `sa`, `p`.
/// The value has the same bits as the plain result. The `std_dev` is calculated in `f64` with
/// exact derivatives (the implicit derivative where the plain function iterates) and rounded
/// once. The warning `near_limit` names the first input whose nominal value +/- 2 `std_dev`
/// leaves its range or reaches a corner. At `sa = 0` the result is an error when `sa` has a `std_dev` above 0.
///
/// # Usage
///
/// Use it when the inputs are measured numbers, in the order of [`pot_enthalpy_ice_freezing`]. The result is in J/kg.
///
/// # Errors
///
/// [`UncertainError::Plain`] with the error of [`pot_enthalpy_ice_freezing`]; [`UncertainError::Unavailable`] when
/// the slope is infinite, has no single value, or the standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::freezing::{pot_enthalpy_ice_freezing, pot_enthalpy_ice_freezing_u};
/// use ricemath_teos10::uncertain::Measured;
/// let r = pot_enthalpy_ice_freezing_u(Measured::new(35.0_f64, 0.01).unwrap(), Measured::exact(500.0)).unwrap();
/// assert_eq!(r.value.to_bits(), pot_enthalpy_ice_freezing(35.0_f64, 500.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`pot_enthalpy_ice_freezing_propagate`]: arrays, a correlation matrix and the gradient.
/// - [`pot_enthalpy_ice_freezing`]: the plain call.
///
/// # References
/// Same method and sources as `pot_enthalpy_ice_freezing`.
pub fn pot_enthalpy_ice_freezing_u<T: Float>(
    sa: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = pot_enthalpy_ice_freezing(sa.value(), p.value())?;
    let uf = [sa.std_dev(), p.std_dev()].map(Float::to_f64);
    let rfr: Option<&[[f64; 2]; 2]> = None;
    let r = u_call(
        plain,
        [sa.value(), p.value()],
        [sa.std_dev(), p.std_dev()],
        [true, true],
        ["sa", "p"],
        |v, need| pot_enthalpy_ice_freezing_gradient(v, need, uf, rfr),
    )?;
    let (near, step) = (None::<&'static str>, 0.0_f64);
    Ok(corner_u(r, near, step))
}

/// Gives [`pot_enthalpy_ice_freezing`] with its gradient for arrays of value and `std_dev` and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an
/// exact input. A slope that is infinite or has no single value gives
/// [`UncertainError::Unavailable`]. At `sa = 0` the result is an error when `sa` has a `std_dev` above 0.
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
/// use ricemath_teos10::freezing::pot_enthalpy_ice_freezing_propagate;
/// let r = pot_enthalpy_ice_freezing_propagate([35.0_f64, 500.0], [0.01, 0.0], None).unwrap();
/// assert!(r.output.std_dev > 0.0);
/// assert!(r.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`pot_enthalpy_ice_freezing_u`]: one measured number for each input.
/// - [`pot_enthalpy_ice_freezing`]: the plain call.
///
/// # References
/// Same method and sources as `pot_enthalpy_ice_freezing`.
pub fn pot_enthalpy_ice_freezing_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [sa, p] = value;
    let plain = pot_enthalpy_ice_freezing(sa, p)?;
    let uf = std_dev.map(Float::to_f64);
    let rf = correlation.map(|r| r.map(|row| row.map(Float::to_f64)));
    let rfr = rf.as_ref();
    let r = propagate_call(
        plain,
        value,
        std_dev,
        correlation,
        [true, true],
        ["sa", "p"],
        |v, need| pot_enthalpy_ice_freezing_gradient(v, need, uf, rfr),
    )?;
    let (near, step) = (None::<&'static str>, 0.0_f64);
    Ok(corner_p(r, near, step))
}

#[rustfmt::skip]
#[path = "generated/freezing.rs"]
mod forms;
pub use forms::*;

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
