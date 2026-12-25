// Copyright (c) 2026 Kevin J. Rice
//! The pyo3 extension module `pyrmathteos10._native_pyo3` over the `ricemath-teos10` crate.
//!
//! It holds the exception classes of `pyrmathteos10._errors` with the same names, bases, fields
//! and status numbers; a core [`Error`] becomes the class the ctypes layer raises for its status.
//! It also holds every public function of the ctypes package (module `functions`), the class
//! `Profile`, the class `LibraryNotFoundError` and `__version__`.

mod bulk;
mod functions;
mod geo_frazil;
mod keep;

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};
use ricemath_teos10::Error;

/// The full name of the module; it is also the `__module__` of its classes.
const MODULE: &str = "pyrmathteos10._native_pyo3";
/// The low byte of a code is the status; the bits above it are the one-based input position.
const SHIFT: u32 = 8;
/// The C status `RM_TEOS10_UNKNOWN_ERROR` of a core error variant unknown to this version.
const UNKNOWN_ERROR: i32 = 6;

/// The C statuses of the core errors: status, class, second base in `builtins`, kind name.
const STATUSES: [(i32, &str, &str, &str); 3] = [
    (1, "InvalidInputError", "ValueError", "invalid_input"),
    (2, "NoValueError", "ArithmeticError", "no_value"),
    (3, "NoConvergenceError", "ArithmeticError", "no_convergence"),
];
/// The docstrings of the classes of [`STATUSES`], in the same order.
const DOCS: [&str; 3] = [
    "Kind 1: an input is outside the domain.",
    "Kind 2: the function has no value for the input.",
    "Kind 3: an iteration did not converge.",
];

/// Returns the code, the field and the reason of a core error, encoded as the C library does.
fn code_of(e: &Error, inputs: &[&str]) -> (i32, &'static str, &'static str) {
    match e {
        Error::InvalidInput { name, reason } => {
            let position = inputs.iter().position(|input| input == name);
            let one_based = position.and_then(|index| i32::try_from(index + 1).ok());
            let shifted = one_based.and_then(|n| n.checked_shl(SHIFT));
            (
                1 + shifted.filter(|s| *s >> SHIFT > 0).unwrap_or(0),
                name,
                reason,
            )
        }
        Error::NoValue { reason } => (2, "", reason),
        Error::NoConvergence { reason } => (3, "", reason),
        _ => (UNKNOWN_ERROR, "", ""),
    }
}

/// Returns the Python exception of a core error; `inputs` are the argument names in order.
///
/// A failed class lookup or instance build returns that Python error instead.
fn to_pyerr(py: Python<'_>, e: &Error, inputs: &[&str]) -> PyErr {
    let build = || -> PyResult<PyErr> {
        let (code, field, reason) = code_of(e, inputs);
        let (kind, position) = (code & 255, code >> SHIFT);
        let row = STATUSES.iter().find(|row| row.0 == kind);
        let (class, name) = row.map_or(("Teos10Error", "unknown_error"), |r| (r.1, r.3));
        let message = format!("{name} (code {code}): {field}: {reason}");
        let instance = py.import(MODULE)?.getattr(class)?.call1((message,))?;
        instance.setattr("code", code)?;
        instance.setattr("kind", kind)?;
        instance.setattr("kind_name", name)?;
        instance.setattr("position", (position > 0).then_some(position - 1))?;
        instance.setattr("field", field)?;
        instance.setattr("reason", reason)?;
        Ok(PyErr::from_value(instance))
    };
    build().unwrap_or_else(|err| err)
}

/// Raises the exception of a fixed core error of one status (a test hook of the mapping).
///
/// Status 1 is `InvalidInput` of `p` among `sa`, `t`, `p`; 2 is `NoValue`; 3 is `NoConvergence`.
#[pyfunction]
fn raise_for_status(py: Python<'_>, status: i32) -> PyResult<()> {
    let e = match status {
        1 => Error::InvalidInput {
            name: "p",
            reason: "sea pressure is negative",
        },
        2 => Error::NoValue {
            reason: "the result is not finite",
        },
        3 => Error::NoConvergence {
            reason: "the iteration did not meet its stop rule",
        },
        _ => {
            return Err(PyValueError::new_err(format!(
                "no core error has status {status}"
            )));
        }
    };
    Err(to_pyerr(py, &e, &["sa", "t", "p"]))
}

/// The module `pyrmathteos10._native_pyo3`: the exception classes and the status map `CLASSES`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3<'py>(m: &Bound<'py, PyModule>) -> PyResult<()> {
    let py = m.py();
    let builtins = py.import("builtins")?;
    let make_class = |name: &str, bases: Bound<'py, PyTuple>, doc: &str| {
        let namespace = PyDict::new(py);
        namespace.set_item("__module__", MODULE)?;
        namespace.set_item("__doc__", doc)?;
        builtins.getattr("type")?.call1((name, bases, namespace))
    };
    let doc = "An error code of the C library with the fields of its detail struct.";
    let base = make_class(
        "Teos10Error",
        PyTuple::new(py, [builtins.getattr("Exception")?])?,
        doc,
    )?;
    m.add("Teos10Error", &base)?;
    let classes = PyDict::new(py);
    for ((status, name, second, _), doc) in STATUSES.into_iter().zip(DOCS) {
        let bases = PyTuple::new(py, [base.clone(), builtins.getattr(second)?])?;
        let class = make_class(name, bases, doc)?;
        classes.set_item(status, &class)?;
        m.add(name, class)?;
    }
    m.add("CLASSES", classes)?;
    let doc = "The C library is in none of the three places that `load` searches.";
    let missing = PyTuple::new(py, [builtins.getattr("OSError")?])?;
    m.add(
        "LibraryNotFoundError",
        make_class("LibraryNotFoundError", missing, doc)?,
    )?;
    let fields = [
        ("n2", builtins.getattr("tuple")?),
        ("p_mid", builtins.getattr("tuple")?),
    ];
    let options = PyDict::new(py);
    options.set_item("frozen", true)?;
    let profile = py
        .import("dataclasses")?
        .getattr("make_dataclass")?
        .call(("Profile", fields), Some(&options))?;
    profile.setattr("__module__", MODULE)?;
    let doc = "Buoyancy frequency squared in 1/s^2 and midpoint sea pressure in dbar.";
    profile.setattr("__doc__", doc)?;
    m.add("Profile", profile)?;
    m.add("__version__", ricemath_teos10::VERSION)?;
    functions::register(m)?;
    bulk::register(m)?;
    m.add_function(wrap_pyfunction!(raise_for_status, m)?)
}
