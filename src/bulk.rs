//! Bulk calls: one function over a whole column of data, by function id.
//!
//! The table lists the public functions whose inputs and results are all real numbers. Each
//! entry has an id (its place in the table), a name, its input names and its result names.
//! [`call_batch`] runs one function over columns of `f64`; [`call_batch_f32`] does the same in
//! `f32`. Each row has the bits of the plain function. An input of length 1 is used for every
//! row. No allocation is used.
//!
//! # Row status codes
//!
//! A bad row does not stop the call. Its results are NaN and its status is not 0.
//!
//! | Code | Name | Meaning |
//! |---|---|---|
//! | 0 | [`STATUS_OK`] | The row has its value. |
//! | 1 | [`STATUS_INVALID_INPUT`] | An input is NaN, infinite or out of its domain ([`Error::InvalidInput`]). |
//! | 2 | [`STATUS_NO_VALUE`] | The inputs are valid but there is no finite value ([`Error::NoValue`]). |
//! | 3 | [`STATUS_NO_CONVERGENCE`] | The iteration did not converge ([`Error::NoConvergence`]). |
//!
//! An error of the call itself ([`BulkError`]) is found before any value or status is written.
//!
//! # References
//!
//! A bulk call has no formula of its own. Each row uses the plain function of the same name.
//! The sources of each plain function are in its own `# References` part and in its spec file
//! under `spec/`. The sources of the bulk table are in `spec/bulk/bulk.yaml`.
//!
//! ```
//! use ricemath_teos10::bulk::{call_batch, function_id, STATUS_OK};
//! let id = function_id("rho").unwrap();
//! let (sa, ct, p) = ([35.0, 35.0], [10.0, -5.0], [0.0]);
//! let mut out = [0.0; 2];
//! let mut st = [0; 2];
//! call_batch(id, &[&sa, &ct, &p], &mut [&mut out], &mut st).unwrap();
//! assert_eq!(st[0], STATUS_OK);
//! assert_eq!(out[0], ricemath_teos10::rho(35.0, 10.0, 0.0).unwrap());
//! ```

use core::fmt;

pub use num_core::bulk::{BulkStatistics, Groups, Histogram, LimitCount, RunningSummary};

use crate::error::Error;
use crate::float::Float;
use crate::{
    chemical, conservative, ct_props, density, energy, freezing, freezing_air, geostrophy,
};
use crate::{ice, potential, salinity, stability};

/// The status of a row with its value.
pub const STATUS_OK: i32 = 0;
/// The status of a row with [`Error::InvalidInput`].
pub const STATUS_INVALID_INPUT: i32 = 1;
/// The status of a row with [`Error::NoValue`].
pub const STATUS_NO_VALUE: i32 = 2;
/// The status of a row with [`Error::NoConvergence`].
pub const STATUS_NO_CONVERGENCE: i32 = 3;

/// Why a bulk call did not run. Nothing is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BulkError {
    /// The function id is not in the table.
    UnknownFunction,
    /// The number of input columns is not the number of inputs of the function.
    InputCount {
        /// The number of inputs of the function.
        expected: usize,
        /// The number of columns given.
        found: usize,
    },
    /// The number of output columns is not the number of results of the function.
    OutputCount {
        /// The number of results of the function.
        expected: usize,
        /// The number of columns given.
        found: usize,
    },
    /// A column has a length that is not the number of rows (the length of `row_status`), and
    /// an input column does not have length 1.
    LengthMismatch {
        /// The number of rows.
        expected: usize,
        /// The length of the column that differs.
        found: usize,
    },
    /// The statistics part refused the call (a group number, a missing group row).
    Statistics(num_core::bulk::BulkError),
}

impl fmt::Display for BulkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownFunction => write!(f, "unknown function id"),
            Self::InputCount { expected, found } => {
                write!(f, "{found} input columns, the function has {expected}")
            }
            Self::OutputCount { expected, found } => {
                write!(f, "{found} output columns, the function has {expected}")
            }
            Self::LengthMismatch { expected, found } => {
                write!(f, "column length {found} differs from {expected} rows")
            }
            Self::Statistics(e) => write!(f, "statistics: {e}"),
        }
    }
}

impl core::error::Error for BulkError {}

/// The description of a function of the bulk table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionInfo {
    /// The id: the place of the function in the table.
    pub id: u32,
    /// The name of the plain function.
    pub name: &'static str,
    /// The names of the inputs, in call order.
    pub inputs: &'static [&'static str],
    /// The names of the results, in output order.
    pub outputs: &'static [&'static str],
}

/// The result of a plain function.
type Res<T> = Result<T, Error>;

/// The plain function of an entry, for one float type.
#[derive(Clone, Copy)]
enum Plain<T: Float> {
    P1(fn(T) -> Res<T>),
    P2(fn(T, T) -> Res<T>),
    P3(fn(T, T, T) -> Res<T>),
    P4(fn(T, T, T, T) -> Res<T>),
    P6(fn(T, T, T, T, T, T) -> Res<T>),
    P7(fn(T, T, T, T, T, T, T) -> Res<T>),
}

/// One row of the table.
struct Entry {
    name: &'static str,
    inputs: &'static [&'static str],
    f64_fn: Plain<f64>,
    f32_fn: Plain<f32>,
}

macro_rules! e {
    ($m:ident::$f:ident, 1, [$($i:expr),*]) => {
        Entry { name: stringify!($f), inputs: &[$($i),*],
            f64_fn: Plain::P1($m::$f::<f64>), f32_fn: Plain::P1($m::$f::<f32>) }
    };
    ($m:ident::$f:ident, 2, [$($i:expr),*]) => {
        Entry { name: stringify!($f), inputs: &[$($i),*],
            f64_fn: Plain::P2($m::$f::<f64>), f32_fn: Plain::P2($m::$f::<f32>) }
    };
    ($m:ident::$f:ident, 3, [$($i:expr),*]) => {
        Entry { name: stringify!($f), inputs: &[$($i),*],
            f64_fn: Plain::P3($m::$f::<f64>), f32_fn: Plain::P3($m::$f::<f32>) }
    };
    ($m:ident::$f:ident, 4, [$($i:expr),*]) => {
        Entry { name: stringify!($f), inputs: &[$($i),*],
            f64_fn: Plain::P4($m::$f::<f64>), f32_fn: Plain::P4($m::$f::<f32>) }
    };
    ($m:ident::$f:ident, 6, [$($i:expr),*]) => {
        Entry { name: stringify!($f), inputs: &[$($i),*],
            f64_fn: Plain::P6($m::$f::<f64>), f32_fn: Plain::P6($m::$f::<f32>) }
    };
    ($m:ident::$f:ident, 7, [$($i:expr),*]) => {
        Entry { name: stringify!($f), inputs: &[$($i),*],
            f64_fn: Plain::P7($m::$f::<f64>), f32_fn: Plain::P7($m::$f::<f32>) }
    };
}

/// The result names of every function of the table.
const RESULT: &[&str] = &["result"];

/// The table. The id of a function is its index. New functions go at the end.
static TABLE: &[Entry] = &[
    e!(chemical::chem_potential_water_t, 3, ["sa", "t", "p"]),
    e!(chemical::chem_potential_relative_t, 3, ["sa", "t", "p"]),
    e!(chemical::dilution_coefficient_t, 3, ["sa", "t", "p"]),
    e!(conservative::entropy_from_pt, 2, ["sa", "pt"]),
    e!(conservative::pt_from_entropy, 2, ["sa", "entropy"]),
    e!(conservative::entropy_from_ct, 2, ["sa", "ct"]),
    e!(conservative::ct_from_entropy, 2, ["sa", "entropy"]),
    e!(conservative::pot_enthalpy_from_pt, 2, ["sa", "pt"]),
    e!(conservative::ct_from_pt, 2, ["sa", "pt"]),
    e!(conservative::pt_from_ct, 2, ["sa", "ct"]),
    e!(conservative::ct_from_t, 3, ["sa", "t", "p"]),
    e!(conservative::t_from_ct, 3, ["sa", "ct", "p"]),
    e!(conservative::ct_from_enthalpy, 3, ["sa", "h", "p"]),
    e!(ct_props::rho, 3, ["sa", "ct", "p"]),
    e!(ct_props::specvol, 3, ["sa", "ct", "p"]),
    e!(ct_props::alpha, 3, ["sa", "ct", "p"]),
    e!(ct_props::beta, 3, ["sa", "ct", "p"]),
    e!(ct_props::sound_speed, 3, ["sa", "ct", "p"]),
    e!(ct_props::sigma0, 2, ["sa", "ct"]),
    e!(ct_props::sigma1, 2, ["sa", "ct"]),
    e!(ct_props::sigma2, 2, ["sa", "ct"]),
    e!(ct_props::sigma3, 2, ["sa", "ct"]),
    e!(ct_props::sigma4, 2, ["sa", "ct"]),
    e!(ct_props::enthalpy, 3, ["sa", "ct", "p"]),
    e!(ct_props::internal_energy, 3, ["sa", "ct", "p"]),
    e!(ct_props::kappa, 3, ["sa", "ct", "p"]),
    e!(ct_props::alpha_on_beta, 3, ["sa", "ct", "p"]),
    e!(ct_props::specvol_anom_standard, 3, ["sa", "ct", "p"]),
    e!(ct_props::dynamic_enthalpy, 3, ["sa", "ct", "p"]),
    e!(ct_props::sa_from_rho, 3, ["rho", "ct", "p"]),
    e!(ct_props::ct_maxdensity, 2, ["sa", "p"]),
    e!(density::rho_t, 3, ["sa", "t", "p"]),
    e!(density::specvol_t, 3, ["sa", "t", "p"]),
    e!(density::alpha_wrt_t, 3, ["sa", "t", "p"]),
    e!(density::beta_const_t, 3, ["sa", "t", "p"]),
    e!(density::kappa_t, 3, ["sa", "t", "p"]),
    e!(density::kappa_const_t, 3, ["sa", "t", "p"]),
    e!(density::sound_speed_t, 3, ["sa", "t", "p"]),
    e!(energy::entropy_t, 3, ["sa", "t", "p"]),
    e!(energy::enthalpy_t, 3, ["sa", "t", "p"]),
    e!(energy::internal_energy_t, 3, ["sa", "t", "p"]),
    e!(energy::cp_t, 3, ["sa", "t", "p"]),
    e!(freezing::t_freezing, 2, ["sa", "p"]),
    e!(freezing::ct_freezing, 2, ["sa", "p"]),
    e!(freezing::t_freezing_dsa, 2, ["sa", "p"]),
    e!(freezing::t_freezing_dp, 2, ["sa", "p"]),
    e!(freezing::latentheat_melting, 2, ["sa", "p"]),
    e!(freezing::sa_freezing_from_t, 2, ["t", "p"]),
    e!(
        freezing::melting_ice_sa_ct_ratio,
        4,
        ["sa", "ct", "p", "t_ih"]
    ),
    e!(
        freezing::melting_ice_equilibrium_sa_ct_ratio,
        2,
        ["sa", "p"]
    ),
    e!(freezing::sa_freezing_from_ct, 2, ["ct", "p"]),
    e!(freezing::pressure_freezing_ct, 2, ["sa", "ct"]),
    e!(freezing::pot_enthalpy_ice_freezing, 2, ["sa", "p"]),
    e!(
        freezing_air::t_freezing_air,
        3,
        ["sa", "p", "saturation_fraction"]
    ),
    e!(
        freezing_air::ct_freezing_air,
        3,
        ["sa", "p", "saturation_fraction"]
    ),
    e!(geostrophy::coriolis, 1, ["lat"]),
    e!(
        geostrophy::geostrophic_velocity,
        4,
        ["strf_a", "strf_b", "distance", "lat"]
    ),
    e!(ice::rho_ice, 2, ["t", "p"]),
    e!(ice::entropy_ice, 2, ["t", "p"]),
    e!(ice::enthalpy_ice, 2, ["t", "p"]),
    e!(ice::internal_energy_ice, 2, ["t", "p"]),
    e!(ice::cp_ice, 2, ["t", "p"]),
    e!(ice::specvol_ice, 2, ["t", "p"]),
    e!(ice::alpha_wrt_t_ice, 2, ["t", "p"]),
    e!(ice::kappa_t_ice, 2, ["t", "p"]),
    e!(ice::pt0_from_t_ice, 2, ["t", "p"]),
    e!(ice::kappa_ice, 2, ["t", "p"]),
    e!(ice::sound_speed_ice, 2, ["t", "p"]),
    e!(ice::adiabatic_lapse_rate_ice, 2, ["t", "p"]),
    e!(ice::pressure_coefficient_ice, 2, ["t", "p"]),
    e!(ice::helmholtz_energy_ice, 2, ["t", "p"]),
    e!(ice::chem_potential_water_ice, 2, ["t", "p"]),
    e!(ice::pt_from_t_ice, 3, ["t", "p", "p_ref"]),
    e!(ice::t_from_pt0_ice, 2, ["pt0", "p"]),
    e!(potential::pt_from_t, 4, ["sa", "t", "p", "p_ref"]),
    e!(potential::pt0_from_t, 3, ["sa", "t", "p"]),
    e!(salinity::sr_from_sp, 1, ["sp"]),
    e!(salinity::sp_from_sr, 1, ["sr"]),
    e!(salinity::sa_from_sp, 2, ["sp", "delta_sa"]),
    e!(salinity::sp_from_sa, 2, ["sa", "delta_sa"]),
    e!(
        stability::n_squared,
        7,
        ["sa1", "ct1", "p1", "sa2", "ct2", "p2", "grav"]
    ),
    e!(
        stability::turner_angle,
        6,
        ["sa1", "ct1", "p1", "sa2", "ct2", "p2"]
    ),
    e!(
        stability::stability_ratio,
        6,
        ["sa1", "ct1", "p1", "sa2", "ct2", "p2"]
    ),
    e!(stability::grav, 2, ["lat", "z"]),
];

/// The status code of an error.
///
/// # Usage
///
/// Use this to learn the code that a bad row gets in `row_status`.
///
/// # Errors
///
/// This function does not fail.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::bulk::{status_code, STATUS_NO_VALUE};
/// let e = ricemath_teos10::Error::NoValue { reason: "x" };
/// assert_eq!(status_code(&e), STATUS_NO_VALUE);
/// ```
///
/// # References
/// Method: `docs/methods/bulk.md#status_code` (kind: definition).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
///
/// # See also
///
/// - [`call_batch`]: the call that writes the codes; for the plain functions see [`crate::rho`].
#[must_use]
pub fn status_code(e: &Error) -> i32 {
    match e {
        Error::InvalidInput { .. } => STATUS_INVALID_INPUT,
        Error::NoValue { .. } => STATUS_NO_VALUE,
        Error::NoConvergence { .. } => STATUS_NO_CONVERGENCE,
    }
}

/// The number of functions in the table.
///
/// # Usage
///
/// Use this with [`function_info`] to list the table. The ids are `0` up to the count.
///
/// # Errors
///
/// This function does not fail.
///
/// # Examples
///
/// ```
/// assert!(ricemath_teos10::bulk::function_count() > 0);
/// ```
///
/// # References
/// Method: `docs/methods/bulk.md#function_count` (kind: definition).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
///
/// # See also
///
/// - [`function_info`]: the entry of an id; for the plain functions see [`crate::rho`].
#[must_use]
pub fn function_count() -> u32 {
    u32::try_from(TABLE.len()).unwrap_or(u32::MAX)
}

/// The description of the function with id `id`, or `None`.
///
/// # Usage
///
/// Use this to learn the name, the inputs and the results of a function of the table.
///
/// # Errors
///
/// This function does not fail; an unknown id gives `None`.
///
/// # Examples
///
/// ```
/// let info = ricemath_teos10::bulk::function_info(0).unwrap();
/// assert!(!info.name.is_empty());
/// assert!(ricemath_teos10::bulk::function_info(u32::MAX).is_none());
/// ```
///
/// # References
/// Method: `docs/methods/bulk.md#function_info` (kind: definition).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
///
/// # See also
///
/// - [`function_id`]: the id of a name; for the plain functions see [`crate::rho`].
#[must_use]
pub fn function_info(id: u32) -> Option<FunctionInfo> {
    TABLE.get(id as usize).map(|e| FunctionInfo {
        id,
        name: e.name,
        inputs: e.inputs,
        outputs: RESULT,
    })
}

/// The id of the function called `name`, or `None`.
///
/// # Usage
///
/// Use this to find the id of a plain function by its name.
///
/// # Errors
///
/// This function does not fail; an unknown name gives `None`.
///
/// # Examples
///
/// ```
/// assert!(ricemath_teos10::bulk::function_id("rho").is_some());
/// assert!(ricemath_teos10::bulk::function_id("nope").is_none());
/// ```
///
/// # References
/// Method: `docs/methods/bulk.md#function_id` (kind: definition).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
///
/// # See also
///
/// - [`call_batch`]: the call that uses the id; for the plain functions see [`crate::rho`].
#[must_use]
pub fn function_id(name: &str) -> Option<u32> {
    TABLE
        .iter()
        .position(|e| e.name == name)
        .and_then(|i| u32::try_from(i).ok())
}

/// Checks the call and returns the number of rows.
fn check<T>(
    e: &Entry,
    inputs: &[&[T]],
    outputs: &[&mut [T]],
    rows: usize,
) -> Result<(), BulkError> {
    if inputs.len() != e.inputs.len() {
        return Err(BulkError::InputCount {
            expected: e.inputs.len(),
            found: inputs.len(),
        });
    }
    if outputs.len() != RESULT.len() {
        return Err(BulkError::OutputCount {
            expected: RESULT.len(),
            found: outputs.len(),
        });
    }
    for o in outputs {
        if o.len() != rows {
            return Err(BulkError::LengthMismatch {
                expected: rows,
                found: o.len(),
            });
        }
    }
    for i in inputs {
        if i.len() != rows && i.len() != 1 {
            return Err(BulkError::LengthMismatch {
                expected: rows,
                found: i.len(),
            });
        }
    }
    Ok(())
}

/// The value of input `k` at row `i`; a column of length 1 is used for every row.
fn at<T: Float>(inputs: &[&[T]], k: usize, i: usize) -> T {
    let Some(col) = inputs.get(k) else {
        return T::NAN;
    };
    let j = if col.len() == 1 { 0 } else { i };
    col.get(j).copied().unwrap_or(T::NAN)
}

/// Runs the rows. The call is checked before.
fn run<T: Float>(p: Plain<T>, inputs: &[&[T]], out: &mut [T], status: &mut [i32]) {
    for (i, (o, s)) in out.iter_mut().zip(status.iter_mut()).enumerate() {
        let a = |k: usize| at(inputs, k, i);
        let r = match p {
            Plain::P1(f) => f(a(0)),
            Plain::P2(f) => f(a(0), a(1)),
            Plain::P3(f) => f(a(0), a(1), a(2)),
            Plain::P4(f) => f(a(0), a(1), a(2), a(3)),
            Plain::P6(f) => f(a(0), a(1), a(2), a(3), a(4), a(5)),
            Plain::P7(f) => f(a(0), a(1), a(2), a(3), a(4), a(5), a(6)),
        };
        match r {
            Ok(v) => {
                *o = v;
                *s = STATUS_OK;
            }
            Err(e) => {
                *o = T::NAN;
                *s = status_code(&e);
            }
        }
    }
}

/// Calls the function `function` of the table for each row, in `f64`.
///
/// # Usage
///
/// Use this to call one function for a whole column. Row `i` of `outputs[0]` is the plain
/// function at row `i` of the inputs, with its bits. An input of length 1 is used for every
/// row. The number of rows is the length of `row_status`. A bad row has NaN results and a
/// status that is not 0 (see the module doc for the codes); the other rows are not changed.
///
/// # Errors
///
/// [`BulkError`] when the id is unknown, or the number or the lengths of the columns are wrong.
/// The call is checked first: no output value and no status is written.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::bulk::{call_batch, function_id};
/// let id = function_id("sr_from_sp").unwrap();
/// let mut out = [0.0; 2];
/// let mut st = [0; 2];
/// call_batch(id, &[&[35.0, -1.0]], &mut [&mut out], &mut st).unwrap();
/// assert_eq!(st[0], 0);
/// assert!(out[1].is_nan() && st[1] != 0);
/// ```
///
/// # References
/// Method: `docs/methods/bulk.md#call_batch` (kind: definition).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
///
/// # See also
///
/// - [`call_batch_f32`]: the same call in `f32`; for the plain functions see [`crate::rho`].
pub fn call_batch(
    function: u32,
    inputs: &[&[f64]],
    outputs: &mut [&mut [f64]],
    row_status: &mut [i32],
) -> Result<(), BulkError> {
    let e = TABLE
        .get(function as usize)
        .ok_or(BulkError::UnknownFunction)?;
    check(e, inputs, outputs, row_status.len())?;
    let [out] = outputs else {
        return Err(BulkError::OutputCount {
            expected: 1,
            found: 0,
        });
    };
    run(e.f64_fn, inputs, out, row_status);
    Ok(())
}

/// Calls the function `function` of the table for each row, in `f32`.
///
/// # Usage
///
/// Use this as [`call_batch`] for columns of `f32`. Each row has the bits of the plain
/// function with `T = f32`.
///
/// # Errors
///
/// [`BulkError`] as for [`call_batch`]; nothing is written.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::bulk::{call_batch_f32, function_id};
/// let id = function_id("sr_from_sp").unwrap();
/// let mut out = [0.0_f32; 1];
/// let mut st = [0; 1];
/// call_batch_f32(id, &[&[35.0_f32]], &mut [&mut out], &mut st).unwrap();
/// assert_eq!(st[0], 0);
/// ```
///
/// # References
/// Method: `docs/methods/bulk.md#call_batch_f32` (kind: definition).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
///
/// # See also
///
/// - [`call_batch`]: the same call in `f64`; for the plain functions see [`crate::rho`].
pub fn call_batch_f32(
    function: u32,
    inputs: &[&[f32]],
    outputs: &mut [&mut [f32]],
    row_status: &mut [i32],
) -> Result<(), BulkError> {
    let e = TABLE
        .get(function as usize)
        .ok_or(BulkError::UnknownFunction)?;
    check(e, inputs, outputs, row_status.len())?;
    let [out] = outputs else {
        return Err(BulkError::OutputCount {
            expected: 1,
            found: 0,
        });
    };
    run(e.f32_fn, inputs, out, row_status);
    Ok(())
}

/// The rows that one pass of [`call_batch_stats`] holds on the stack when no column is stored.
const STACK_ROWS: usize = 256;
/// The most inputs that any function of the table has.
const MAX_INPUTS: usize = 7;

/// Calls the function `function` for `rows` rows and fills `stats` in the same pass.
///
/// # Usage
///
/// Use this when only an answer about the results is wanted (mean, largest value and its row,
/// rows above a limit, a histogram, a summary for each group). `output` and `row_status` are
/// optional: with `None` the call keeps the rows in a small buffer on the stack, so there is no
/// allocation and nothing for the caller to store. `first_row` is the row number of row 0 in
/// the whole file: a file in chunks gives each chunk its first row, so the rows of the smallest
/// and the largest value are rows of the file, and the same `stats` continues over the chunks.
/// Two `stats` filled apart (for example by four threads) join with `RunningSummary::merge`.
/// The group numbers `ids` are indexed by the row number of the whole file.
///
/// A failed row (status not 0, or a result that is not finite) is counted as failed and left
/// out of every other statistic. With stored columns the results and statuses are exactly those
/// of [`call_batch`]. Each row uses the plain function; for example see [`crate::rho`].
///
/// The statistics describe the results of the formula for these rows. They are not the
/// uncertainty of the inputs. A percentile from a histogram is a range between two bin edges.
///
/// # Errors
///
/// [`BulkError`] as for [`call_batch`], with `rows` as the number of rows, and
/// `BulkError::Statistics` for a bad group number or a group list that is too short for the
/// rows. The call is checked first: nothing is written and nothing is recorded.
///
/// # Examples
///
/// ```
/// use ricemath_teos10::bulk::{call_batch_stats, function_id, BulkStatistics, RunningSummary};
/// let id = function_id("sr_from_sp").unwrap();
/// let mut sum = RunningSummary::new();
/// let mut stats = BulkStatistics { summary: Some(&mut sum), ..Default::default() };
/// call_batch_stats(id, &[&[35.0, -1.0, 34.0]], 3, None, None, 10, &mut stats).unwrap();
/// assert_eq!((sum.count(), sum.failed()), (2, 1));
/// ```
///
/// # References
/// Method: `docs/methods/bulk.md#call_batch_stats` (kind: definition).
/// - see-also: IOC, SCOR, IAPSO (2010), The international thermodynamic equation of seawater - 2010: Calculation and use of thermodynamic properties (the TEOS-10 manual); locator "missing"; not read.
///
/// # See also
///
/// - [`call_batch`]: the call that stores every result.
pub fn call_batch_stats(
    function: u32,
    inputs: &[&[f64]],
    rows: usize,
    output: Option<&mut [f64]>,
    row_status: Option<&mut [i32]>,
    first_row: u64,
    stats: &mut BulkStatistics<'_, '_>,
) -> Result<(), BulkError> {
    let e = TABLE
        .get(function as usize)
        .ok_or(BulkError::UnknownFunction)?;
    if inputs.len() != e.inputs.len() || inputs.len() > MAX_INPUTS {
        return Err(BulkError::InputCount {
            expected: e.inputs.len(),
            found: inputs.len(),
        });
    }
    for i in inputs {
        if i.len() != rows && i.len() != 1 {
            return Err(BulkError::LengthMismatch {
                expected: rows,
                found: i.len(),
            });
        }
    }
    if let Some(o) = &output {
        if o.len() != rows {
            return Err(BulkError::LengthMismatch {
                expected: rows,
                found: o.len(),
            });
        }
    }
    if let Some(s) = &row_status {
        if s.len() != rows {
            return Err(BulkError::LengthMismatch {
                expected: rows,
                found: s.len(),
            });
        }
    }
    stats.check().map_err(BulkError::Statistics)?;
    if let Some(g) = &stats.groups {
        let end = u64::try_from(rows)
            .ok()
            .and_then(|r| first_row.checked_add(r));
        let have = u64::try_from(g.ids.len()).unwrap_or(u64::MAX);
        if end.is_none_or(|end| end > have) {
            return Err(BulkError::Statistics(
                num_core::bulk::BulkError::RowOutOfRange { row: have },
            ));
        }
    }
    let mut out_rest = output;
    let mut st_rest = row_status;
    let mut out_buf = [0.0_f64; STACK_ROWS];
    let mut st_buf = [0_i32; STACK_ROWS];
    let mut start = 0_usize;
    while start < rows {
        let n = (rows - start).min(STACK_ROWS);
        let mut cols: [&[f64]; MAX_INPUTS] = [&[]; MAX_INPUTS];
        for (slot, col) in cols.iter_mut().zip(inputs) {
            *slot = if col.len() == 1 {
                col
            } else {
                col.get(start..start + n).unwrap_or(&[])
            };
        }
        let cols = cols.get(..inputs.len()).unwrap_or(&[]);
        let out_chunk: &mut [f64] = match out_rest.as_deref_mut() {
            Some(o) => o.get_mut(start..start + n).unwrap_or(&mut []),
            None => out_buf.get_mut(..n).unwrap_or(&mut []),
        };
        let st_chunk: &mut [i32] = match st_rest.as_deref_mut() {
            Some(s) => s.get_mut(start..start + n).unwrap_or(&mut []),
            None => st_buf.get_mut(..n).unwrap_or(&mut []),
        };
        run(e.f64_fn, cols, out_chunk, st_chunk);
        for (k, (v, s)) in out_chunk.iter().zip(st_chunk.iter()).enumerate() {
            let value = if *s == STATUS_OK { Some(*v) } else { None };
            let row = first_row + (start + k) as u64;
            stats.record(row, value).map_err(BulkError::Statistics)?;
        }
        start += n;
    }
    Ok(())
}
