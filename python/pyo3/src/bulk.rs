// Copyright (c) 2026 Kevin J. Rice
//! The bulk call `call_batch` of the compiled module: buffers in, buffers out, no GIL in the call.

use pyo3::buffer::PyBuffer;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use ricemath_teos10::bulk;

/// Returns the values of a float64 buffer.
fn column(py: Python<'_>, any: &Bound<'_, PyAny>) -> PyResult<Vec<f64>> {
    PyBuffer::<f64>::get(any)?.to_vec(py)
}

/// Runs function `function` (an id) for all rows of the buffers; checks the call before it writes.
#[pyfunction]
#[pyo3(signature = (function, inputs, outputs, status))]
fn call_batch(
    py: Python<'_>,
    function: u32,
    inputs: &Bound<'_, PyAny>,
    outputs: &Bound<'_, PyAny>,
    status: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let status_buffer = PyBuffer::<i32>::get(status)?;
    let rows = status_buffer.item_count();
    let ins = inputs
        .try_iter()?
        .map(|c| column(py, &c?))
        .collect::<PyResult<Vec<_>>>()?;
    let out_buffers = outputs
        .try_iter()?
        .map(|c| PyBuffer::<f64>::get(&c?))
        .collect::<PyResult<Vec<_>>>()?;
    let mut outs = vec![vec![0.0_f64; rows]; out_buffers.len()];
    let mut codes = vec![0_i32; rows];
    let result = py.detach(|| {
        let in_refs: Vec<&[f64]> = ins.iter().map(Vec::as_slice).collect();
        let mut out_refs: Vec<&mut [f64]> = outs.iter_mut().map(Vec::as_mut_slice).collect();
        bulk::call_batch(function, &in_refs, &mut out_refs, &mut codes)
    });
    result.map_err(|e| PyValueError::new_err(e.to_string()))?;
    for (buffer, values) in out_buffers.iter().zip(&outs) {
        buffer.copy_from_slice(py, values)?;
    }
    status_buffer.copy_from_slice(py, &codes)
}

/// Adds the bulk call to the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(call_batch, m)?)
}
