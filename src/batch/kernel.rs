//! The lane kernels of the batch functions. This kernel is scalar: each lane calls the scalar
//! function, so each result has the bits of the scalar function.

use crate::error::Error;
use crate::float::Float;

/// The most lanes that one chunk holds. A chunk lives on the stack.
pub(super) const CHUNK: usize = 64;

/// The name of the kernel that runs the lanes.
pub(super) const NAME: &str = "scalar";

/// Runs `f` on each lane of one input slice, in chunks of at most [`CHUNK`] lanes.
pub(super) fn lanes1<T: Float>(
    a: &[T],
    out: &mut [Result<T, Error>],
    f: fn(T) -> Result<T, Error>,
) {
    for (ca, co) in a.chunks(CHUNK).zip(out.chunks_mut(CHUNK)) {
        for (x, o) in ca.iter().zip(co.iter_mut()) {
            *o = f(*x);
        }
    }
}

/// Runs `f` on each lane of two input slices, in chunks of at most [`CHUNK`] lanes.
pub(super) fn lanes2<T: Float>(
    a: &[T],
    b: &[T],
    out: &mut [Result<T, Error>],
    f: fn(T, T) -> Result<T, Error>,
) {
    let chunks = a
        .chunks(CHUNK)
        .zip(b.chunks(CHUNK))
        .zip(out.chunks_mut(CHUNK));
    for ((ca, cb), co) in chunks {
        for ((x, y), o) in ca.iter().zip(cb.iter()).zip(co.iter_mut()) {
            *o = f(*x, *y);
        }
    }
}
