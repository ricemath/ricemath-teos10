//! Numbers with an uncertainty: the types of the `_u` and `_propagate` functions.
//!
//! The plain functions do not use this module. A `_u` function takes one [`Measured`] for each
//! real input and gives an [`Uncertain`] result. The output variance is
//! `sum_ij g_i g_j u_i u_j r_ij` (g the partial derivatives, u the standard deviations, r the
//! correlation matrix, the identity when none is given).

use core::fmt;

use crate::error::Error;
use crate::float::Float;

/// A measured number: a value and its standard deviation (the unit of the value; for a
/// temperature a difference).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// Makes a measured number. The value is not checked here: the function that receives it
    /// checks the range.
    ///
    /// # Errors
    ///
    /// [`UncertainError::BadStdDev`] when `std_dev` is negative, infinite or NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_teos10::uncertain::Measured;
    /// assert!(Measured::new(35.0_f64, 0.1).is_ok());
    /// assert!(Measured::new(35.0_f64, -0.1).is_err());
    /// ```
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if std_dev.is_finite() && std_dev >= T::ZERO {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// Makes an exact number (std_dev 0).
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }

    /// The value.
    #[must_use]
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation.
    #[must_use]
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a [`Warning`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// Nominal value +/- 2 standard deviations of an input leaves its range, or is near a corner.
    NearLimit,
}

/// A warning with the input that causes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            WarningKind::NearLimit => write!(f, "near_limit: {}", self.input),
        }
    }
}

/// A result with its standard deviation and an optional warning.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Uncertain<T> {
    /// The value; the same bits as the plain result.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// The warning, if any.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// An output that has no correct +/-, with the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// Why.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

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
            Self::BadStdDev { input } if input.is_empty() => {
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

/// Refuses a matrix that is not symmetric, has a diagonal other than 1, or is not positive
/// semidefinite (Cholesky check with the tolerance 1e-10).
pub(crate) fn check_correlation<T: Float, const N: usize>(
    r: &[[T; N]; N],
) -> Result<(), UncertainError> {
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    let mut a = [[0.0_f64; N]; N];
    for i in 0..N {
        for j in 0..N {
            let v = r[i][j].to_f64();
            if !v.is_finite() {
                return bad("has an entry that is not finite");
            }
            a[i][j] = v;
        }
    }
    for i in 0..N {
        if (a[i][i] - 1.0).abs() > 1e-12 {
            return bad("has a diagonal other than 1");
        }
        for j in 0..i {
            if (a[i][j] - a[j][i]).abs() > 1e-12 {
                return bad("is not symmetric");
            }
        }
    }
    // A pivot below -tol is refused; a pivot near 0 needs a zero column below it.
    let tol = 1e-10;
    let mut l = [[0.0_f64; N]; N];
    for j in 0..N {
        let mut d = a[j][j];
        for k in 0..j {
            d -= l[j][k] * l[j][k];
        }
        if d < -tol {
            return bad("is not positive semidefinite");
        }
        let piv = if d > tol { libm::sqrt(d) } else { 0.0 };
        l[j][j] = piv;
        for i in (j + 1)..N {
            let mut s = a[i][j];
            for k in 0..j {
                s -= l[i][k] * l[j][k];
            }
            if piv == 0.0 {
                if s.abs() > tol {
                    return bad("is not positive semidefinite");
                }
            } else {
                l[i][j] = s / piv;
            }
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
    for i in 0..N {
        for j in 0..N {
            let rij = match r {
                Some(m) => m[i][j],
                None if i == j => 1.0,
                None => 0.0,
            };
            var += g[i] * g[j] * u[i] * u[j] * rij;
        }
    }
    if var > 0.0 { libm::sqrt(var) } else { 0.0 }
}
