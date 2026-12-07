// Copyright (c) 2026 Kevin J. Rice
//! The pyo3 extension module `pyrmteos10._native_pyo3` over the `ricemath-teos10` crate.
//!
//! The module holds the exception classes of `pyrmteos10._errors` with the same names, base
//! classes, instance fields and status numbers. A core [`Error`] becomes the class that the
//! ctypes layer raises for the C status of the same error.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};
use ricemath_teos10::Error;

/// The full name of the module; it is also the `__module__` of its classes.
const MODULE: &str = "pyrmteos10._native_pyo3";

/// The status of a core `Error::InvalidInput` (the C status `RM_TEOS10_INVALID_INPUT`).
const INVALID_INPUT: i32 = 1;
/// The status of a core `Error::NoValue` (the C status `RM_TEOS10_NO_VALUE`).
const NO_VALUE: i32 = 2;
/// The status of a core `Error::NoConvergence` (the C status `RM_TEOS10_NO_CONVERGENCE`).
const NO_CONVERGENCE: i32 = 3;
/// The status of a core error variant unknown to this version (`RM_TEOS10_UNKNOWN_ERROR`).
const UNKNOWN_ERROR: i32 = 6;

/// The low byte of a code is the status; the bits above it are the one-based input position.
const KIND_MASK: i32 = 255;
/// The shift of the one-based input position in a code.
const SHIFT: u32 = 8;

/// The subclasses of `Teos10Error`: name, the second base in `builtins`, status, doc.
const SUBCLASSES: [(&str, &str, i32, &str); 3] = [
    (
        "InvalidInputError",
        "ValueError",
        INVALID_INPUT,
        "Kind 1: an input is outside the domain.",
    ),
    (
        "NoValueError",
        "ArithmeticError",
        NO_VALUE,
        "Kind 2: the function has no value for the input.",
    ),
    (
        "NoConvergenceError",
        "ArithmeticError",
        NO_CONVERGENCE,
        "Kind 3: an iteration did not converge.",
    ),
];

/// Returns the name of the status in the low byte of a code, as the C library names it.
fn kind_name(code: i32) -> &'static str {
    match code & KIND_MASK {
        0 => "ok",
        INVALID_INPUT => "invalid_input",
        NO_VALUE => "no_value",
        NO_CONVERGENCE => "no_convergence",
        4 => "null_pointer",
        5 => "panic",
        UNKNOWN_ERROR => "unknown_error",
        _ => "unknown",
    }
}

/// Returns the code, the field and the reason of a core error, encoded as the C library does.
fn code_of(e: &Error, inputs: &[&str]) -> (i32, &'static str, &'static str) {
    match e {
        Error::InvalidInput { name, reason } => {
            let position = inputs
                .iter()
                .position(|input| input == name)
                .and_then(|index| i32::try_from(index + 1).ok())
                .and_then(|one_based| one_based.checked_shl(SHIFT))
                .filter(|shifted| *shifted >> SHIFT > 0)
                .unwrap_or(0);
            (INVALID_INPUT + position, name, reason)
        }
        Error::NoValue { reason } => (NO_VALUE, "", reason),
        Error::NoConvergence { reason } => (NO_CONVERGENCE, "", reason),
        _ => (UNKNOWN_ERROR, "", ""),
    }
}

/// Returns the Python exception for a core error; `inputs` are the argument names in order.
///
/// # Errors
///
/// Returns the Python error of a failed class lookup or instance build instead.
fn to_pyerr(py: Python<'_>, e: &Error, inputs: &[&str]) -> PyErr {
    match build_error(py, e, inputs) {
        Ok(err) | Err(err) => err,
    }
}

/// Builds the instance of the exception class of a core error and sets its fields.
fn build_error(py: Python<'_>, e: &Error, inputs: &[&str]) -> PyResult<PyErr> {
    let (code, field, reason) = code_of(e, inputs);
    let module = py.import(MODULE)?;
    let classes = module.getattr("CLASSES")?;
    let class = match classes.get_item(code & KIND_MASK) {
        Ok(class) => class,
        Err(_) => module.getattr("Teos10Error")?,
    };
    let name = kind_name(code);
    let instance = class.call1((format!("{name} (code {code}): {field}: {reason}"),))?;
    instance.setattr("code", code)?;
    instance.setattr("kind", code & KIND_MASK)?;
    instance.setattr("kind_name", name)?;
    if code >> SHIFT == 0 {
        instance.setattr("position", py.None())?;
    } else {
        instance.setattr("position", (code >> SHIFT) - 1)?;
    }
    instance.setattr("field", field)?;
    instance.setattr("reason", reason)?;
    Ok(PyErr::from_value(instance))
}

/// Raises the exception of a fixed core error of one status (a test hook of the mapping).
///
/// Status 1 is `InvalidInput` of the argument `p` among `sa`, `t`, `p`; status 2 is `NoValue`;
/// status 3 is `NoConvergence`.
#[pyfunction]
#[pyo3(name = "_raise_for_status")]
fn raise_for_status(py: Python<'_>, status: i32) -> PyResult<()> {
    let e = match status {
        INVALID_INPUT => Error::InvalidInput {
            name: "p",
            reason: "sea pressure is negative",
        },
        NO_VALUE => Error::NoValue {
            reason: "the result is not finite",
        },
        NO_CONVERGENCE => Error::NoConvergence {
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

/// Makes a class with `builtins.type(name, bases, namespace)`.
fn make_class<'py>(
    py: Python<'py>,
    name: &str,
    bases: &Bound<'py, PyTuple>,
    doc: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let namespace = PyDict::new(py);
    namespace.set_item("__module__", MODULE)?;
    namespace.set_item("__doc__", doc)?;
    py.import("builtins")?
        .getattr("type")?
        .call1((name, bases, namespace))
}

/// The module `pyrmteos10._native_pyo3`: the exception classes and the status map `CLASSES`.
#[pymodule]
#[pyo3(name = "_native_pyo3")]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let builtins = py.import("builtins")?;
    let base = make_class(
        py,
        "Teos10Error",
        &PyTuple::new(py, [builtins.getattr("Exception")?])?,
        "An error code of the C library with the fields of its detail struct.",
    )?;
    m.add("Teos10Error", &base)?;
    let classes = PyDict::new(py);
    for (name, second, status, doc) in SUBCLASSES {
        let bases = PyTuple::new(py, [base.clone(), builtins.getattr(second)?])?;
        let class = make_class(py, name, &bases, doc)?;
        classes.set_item(status, &class)?;
        m.add(name, class)?;
    }
    m.add("CLASSES", classes)?;
    m.add_function(wrap_pyfunction!(raise_for_status, m)?)?;
    Ok(())
}
