//! Numbers with an uncertainty: the types of the `_u` and `_propagate` functions.
//!
//! The plain functions do not use this module. A `_u` function takes one [`Measured`] for each
//! real input and gives an [`Uncertain`] result. The output variance is
//! `sum_ij g_i g_j u_i u_j r_ij` (g the partial derivatives, u the standard deviations, r the
//! correlation matrix, the identity when none is given).
//!
//! The types [`Measured`], [`Uncertain`], [`Warning`], [`WarningKind`], [`Unavailable`] and [`Field`]
//! are shared by the ricemath libraries: they are the types of `ricemath_core::measured`,
//! re-exported here. [`UncertainError`] stays local; `From` makes it from the shared error.

use core::fmt;

use num_core::measured::UncertainError as CoreError;

use crate::error::Error;
use crate::float::Float;

pub use num_core::Fraction;
pub use num_core::measured::{Field, Measured, Unavailable, Uncertain, Warning, WarningKind};

/// The error of an uncertain call.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN.
    BadStdDev {
        /// The input, or empty.
        input: &'static str,
    },
    /// The correlation matrix is not symmetric, has a diagonal other than 1, or is not positive
    /// semidefinite.
    BadCorrelation {
        /// Why.
        reason: &'static str,
    },
    /// The only output is unavailable.
    Unavailable(Unavailable),
    /// The plain call gave an error.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => write!(f, "{u}"),
            Self::Plain(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for UncertainError {}

impl From<CoreError> for UncertainError {
    fn from(e: CoreError) -> Self {
        match e {
            CoreError::BadStdDev { input } => Self::BadStdDev { input },
            CoreError::BadCorrelation { reason } => Self::BadCorrelation { reason },
            CoreError::Unavailable(u) => Self::Unavailable(u),
            // The shared enum is non-exhaustive; a later variant is not a standard deviation fault.
            _ => Self::BadStdDev { input: "" },
        }
    }
}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` form with one output.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Propagated<T, const N: usize> {
    /// The output.
    pub output: Uncertain<T>,
    /// The full partial derivatives, one for each input.
    pub gradient: [T; N],
}

/// Checks the standard deviations (names in order).
pub(crate) fn check_std_devs<T: Float, const N: usize>(
    std_dev: &[T; N],
    names: &[&'static str; N],
) -> Result<(), UncertainError> {
    for (u, name) in std_dev.iter().zip(names) {
        if !(u.is_finite() && *u >= T::ZERO) {
            return Err(UncertainError::BadStdDev { input: name });
        }
    }
    Ok(())
}

/// The entry `(i, j)` of a matrix, 0 when outside.
fn at<const N: usize>(a: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    a.get(i).and_then(|row| row.get(j)).copied().unwrap_or(0.0)
}

/// Refuses a matrix that is not symmetric, has a diagonal other than 1, or is not positive
/// semidefinite (Cholesky check with the tolerance 1e-10).
pub(crate) fn check_correlation<T: Float, const N: usize>(
    r: &[[T; N]; N],
) -> Result<(), UncertainError> {
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    let a = r.map(|row| row.map(Float::to_f64));
    if a.iter().flatten().any(|v| !v.is_finite()) {
        return bad("has an entry that is not finite");
    }
    for i in 0..N {
        if (at(&a, i, i) - 1.0).abs() > 1e-12 {
            return bad("has a diagonal other than 1");
        }
        for j in 0..i {
            if (at(&a, i, j) - at(&a, j, i)).abs() > 1e-12 {
                return bad("is not symmetric");
            }
        }
    }
    // A pivot below -tol is refused; a pivot near 0 needs a zero column below it.
    let tol = 1e-10;
    let mut l = [[0.0_f64; N]; N];
    for j in 0..N {
        let mut d = at(&a, j, j);
        for k in 0..j {
            d -= at(&l, j, k) * at(&l, j, k);
        }
        if d < -tol {
            return bad("is not positive semidefinite");
        }
        let piv = if d > tol { libm::sqrt(d) } else { 0.0 };
        for i in (j + 1)..N {
            let mut s = at(&a, i, j);
            for k in 0..j {
                s -= at(&l, i, k) * at(&l, j, k);
            }
            if piv == 0.0 {
                if s.abs() > tol {
                    return bad("is not positive semidefinite");
                }
            } else if let Some(e) = l.get_mut(i).and_then(|row| row.get_mut(j)) {
                *e = s / piv;
            }
        }
        if let Some(e) = l.get_mut(j).and_then(|row| row.get_mut(j)) {
            *e = piv;
        }
    }
    Ok(())
}

/// The standard deviation `sqrt(sum_ij g_i g_j u_i u_j r_ij)` in `f64`.
pub(crate) fn std_from_gradient<const N: usize>(
    g: &[f64; N],
    u: &[f64; N],
    r: Option<&[[f64; N]; N]>,
) -> f64 {
    let mut var = 0.0_f64;
    for (i, (gi, ui)) in g.iter().zip(u).enumerate() {
        for (j, (gj, uj)) in g.iter().zip(u).enumerate() {
            let rij = match r {
                Some(m) => at(m, i, j),
                None if i == j => 1.0,
                None => 0.0,
            };
            var += gi * gj * ui * uj * rij;
        }
    }
    if var > 0.0 { libm::sqrt(var) } else { 0.0 }
}

/// The error of a slope with respect to `sa` that is infinite at `sa = 0` (the edge of the range).
pub(crate) fn require_sa_slope(sa: f64) -> Result<(), UncertainError> {
    if sa <= 0.0 {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "sa: the slope with respect to sa is infinite at sa = 0",
        }));
    }
    Ok(())
}

/// The warning `near_limit` for the first input with a lower limit 0 whose value minus 2
/// standard deviations is below 0.
fn near_lower_zero<const N: usize>(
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
fn finite_or_unavailable(s: f64) -> Result<f64, UncertainError> {
    if s.is_finite() {
        Ok(s)
    } else {
        Err(UncertainError::Unavailable(Unavailable {
            reason: "the standard deviation is not finite",
        }))
    }
}

/// The body of a `_u` function with one output. `gradient(value, need)` gives the partial
/// derivatives in `f64`; `need[i]` is true when the input `i` has a `std_dev` above 0, and the
/// derivative of an input that is not needed may be left 0 (it is not used).
pub(crate) fn u_call<T: Float, const N: usize>(
    plain: T,
    value: [T; N],
    std_dev: [T; N],
    limited: [bool; N],
    names: [&'static str; N],
    gradient: impl Fn([f64; N], [bool; N]) -> Result<[f64; N], UncertainError>,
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
    let need = u.map(|x| x > 0.0);
    let g = gradient(v, need)?;
    let s = finite_or_unavailable(std_from_gradient(&g, &u, None))?;
    Ok(Uncertain {
        value: plain,
        std_dev: T::from_f64(s),
        warning: near_lower_zero(&v, &u, limited, names),
    })
}

/// The body of a `_propagate` function with one output: the gradient holds every input.
pub(crate) fn propagate_call<T: Float, const N: usize>(
    plain: T,
    value: [T; N],
    std_dev: [T; N],
    correlation: Option<&[[T; N]; N]>,
    limited: [bool; N],
    names: [&'static str; N],
    gradient: impl Fn([f64; N], [bool; N]) -> Result<[f64; N], UncertainError>,
) -> Result<Propagated<T, N>, UncertainError> {
    check_std_devs(&std_dev, &names)?;
    if let Some(r) = correlation {
        check_correlation(r)?;
    }
    let u = std_dev.map(Float::to_f64);
    let v = value.map(Float::to_f64);
    let g = gradient(v, [true; N])?;
    let r64 = correlation.map(|r| r.map(|row| row.map(Float::to_f64)));
    let s = finite_or_unavailable(std_from_gradient(&g, &u, r64.as_ref()))?;
    Ok(Propagated {
        output: Uncertain {
            value: plain,
            std_dev: T::from_f64(s),
            warning: near_lower_zero(&v, &u, limited, names),
        },
        gradient: g.map(T::from_f64),
    })
}

/// The first input whose nominal value plus 2 standard deviations passes its upper limit.
pub(crate) fn upper_near<const N: usize>(
    v: &[f64; N],
    u: &[f64; N],
    upper: [Option<f64>; N],
    names: [&'static str; N],
) -> Option<&'static str> {
    for (((x, s), lim), name) in v.iter().zip(u).zip(upper).zip(names) {
        if let Some(l) = lim {
            if x + 2.0 * s > l {
                return Some(name);
            }
        }
    }
    None
}

/// Adds the warning `near_limit` for a corner or an upper limit, and the step `s` of the value
/// across a corner: the result has `std_dev = u + s`.
pub(crate) fn corner_u<T: Float>(
    mut r: Uncertain<T>,
    near: Option<&'static str>,
    step: f64,
) -> Uncertain<T> {
    if let Some(input) = near {
        if r.warning.is_none() {
            r.warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input,
            });
        }
        let sd = r.std_dev.to_f64();
        if sd > 0.0 && step > 0.0 {
            r.std_dev = T::from_f64(sd + step);
        }
    }
    r
}

/// As [`corner_u`] for a `_propagate` result: the gradient is multiplied by `(u + s) / u`.
pub(crate) fn corner_p<T: Float, const N: usize>(
    mut r: Propagated<T, N>,
    near: Option<&'static str>,
    step: f64,
) -> Propagated<T, N> {
    let before = r.output.std_dev.to_f64();
    r.output = corner_u(r.output, near, step);
    let after = r.output.std_dev.to_f64();
    if before > 0.0 && after > before {
        let k = after / before;
        r.gradient = r.gradient.map(|g| T::from_f64(g.to_f64() * k));
    }
    r
}
