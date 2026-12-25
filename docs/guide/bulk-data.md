# Bulk data: one call for a whole column

A table of ocean data has many rows. You can call a function one time for each row. In Python
this loop costs much more than the formula. A **bulk call** runs the same function for all rows
in one call. Each row gives the same bits as the plain function. A bulk call is in Rust, in C
and in Python. It has no formula of its own: each row uses the plain function of the same
name, so the sources of a bulk call are the sources of that function. See
[the function pages](../pages/functions.md) and the "Sources" line of the function.

The speed is in [the benchmarks](../benchmarks.md). The facts for the website are in
[bulk-facts.json](../bulk-facts.json).

## The call

- Rust: `ricemath_teos10::bulk::call_batch(function, inputs, outputs, row_status)`. The id of a
  function comes from `function_id(name)`. `call_batch_f32` is the same call in `f32`.
- C: `rm_teos10_bulk_call` (see [the C page](../c-api.md)).
- Python: `call_batch(function, inputs, outputs, status)` works on `array.array` and on any
  buffer, with no NumPy. `call_array(name, inputs)` takes lists, NumPy arrays and pandas columns
  and gives `(results, status)`. It needs NumPy: without NumPy it raises an `ImportError` that
  names the extra to install.

The number of rows is the length of `row_status`. Each input is a column with that many values,
or a column with 1 value that is used for every row.

## One column

```rust
use ricemath_teos10::bulk::{call_batch, function_id};
let id = function_id("rho").unwrap();
let sa = [35.0, 34.5, 34.0];
let ct = [10.0, 8.0, 5.0];
let p = [0.0, 500.0, 1000.0];
let mut density = [0.0; 3];
let mut status = [0; 3];
call_batch(id, &[&sa, &ct, &p], &mut [&mut density], &mut status).unwrap();
for i in 0..3 {
    let plain = ricemath_teos10::rho(sa[i], ct[i], p[i]).unwrap();
    assert_eq!(density[i].to_bits(), plain.to_bits());
    assert_eq!(status[i], 0);
}
```

## One constant input

An input with one value is used for every row. Here the temperature and the pressure are
constants:

```rust
use ricemath_teos10::bulk::{call_batch, function_id};
let id = function_id("rho").unwrap();
let sa = [35.0, 34.5, 34.0];
let mut density = [0.0; 3];
let mut status = [0; 3];
// The two inputs of length 1 are used for every row.
call_batch(
    id,
    &[&sa, &[10.0], &[0.0]],
    &mut [&mut density],
    &mut status,
)
.unwrap();
let plain = ricemath_teos10::rho::<f64>(34.5, 10.0, 0.0).unwrap();
assert_eq!(density[1].to_bits(), plain.to_bits());
```

## Failed rows

A bad row does not stop the call. Its result is NaN and its status is not 0. The status of a
good row is 0. The other rows have the bits of the plain call.

```rust
use ricemath_teos10::bulk::{call_batch, function_id};
let id = function_id("rho").unwrap();
let sa = [35.0, -1.0, 34.0]; // a salinity below 0 is not valid
let mut density = [0.0; 3];
let mut status = [0; 3];
call_batch(
    id,
    &[&sa, &[10.0], &[0.0]],
    &mut [&mut density],
    &mut status,
)
.unwrap();
assert!(density[1].is_nan());
assert_ne!(status[1], 0);
assert_eq!(status[0], 0);
assert_eq!(status[2], 0);
```

A call with a wrong number of columns, or columns of wrong lengths, gives an error and writes
nothing.

## Chunks of a large file

A file with many millions of rows does not need to fit in memory. Read it in chunks, call the
function for each chunk, and write the chunk. The result is the same as one call for all rows:

```rust
use ricemath_teos10::bulk::{call_batch, function_id};
let id = function_id("rho").unwrap();
let sa: [f64; 10] = [30.0, 31.0, 32.0, 33.0, 34.0, 35.0, 36.0, 37.0, 38.0, 39.0];
let mut whole = [0.0; 10];
let mut status = [0; 10];
call_batch(id, &[&sa, &[10.0], &[0.0]], &mut [&mut whole], &mut status).unwrap();
// Read and write the column in chunks of 4 rows (the last chunk has 2).
let mut parts = [0.0; 10];
let mut part_status = [0; 10];
for ((sa, out), st) in sa
    .chunks(4)
    .zip(parts.chunks_mut(4))
    .zip(part_status.chunks_mut(4))
{
    call_batch(id, &[sa, &[10.0], &[0.0]], &mut [out], st).unwrap();
}
assert!(
    parts
        .iter()
        .zip(&whole)
        .all(|(a, b)| a.to_bits() == b.to_bits())
);
```

## Threads

The columns are plain slices, so you can cut the rows into parts and call each part on its own
thread. Each thread writes its own part of the output. The joined result is the same as one
call. In Python the C library runs without the GIL, so Python threads also work.

```rust
use ricemath_teos10::bulk::{call_batch, function_id};
let id = function_id("rho").unwrap();
let sa: Vec<f64> = (0..100).map(|i| 30.0 + f64::from(i) * 0.1).collect();
let mut whole = vec![0.0; 100];
let mut status = vec![0; 100];
call_batch(id, &[&sa, &[10.0], &[0.0]], &mut [&mut whole], &mut status).unwrap();
// Four threads, 25 rows each. Each thread owns its part of the output.
let mut joined = vec![0.0; 100];
let mut joined_status = vec![0; 100];
std::thread::scope(|scope| {
    for ((sa, out), st) in sa
        .chunks(25)
        .zip(joined.chunks_mut(25))
        .zip(joined_status.chunks_mut(25))
    {
        scope.spawn(move || {
            call_batch(id, &[sa, &[10.0], &[0.0]], &mut [out], st).unwrap();
        });
    }
});
assert!(
    joined
        .iter()
        .zip(&whole)
        .all(|(a, b)| a.to_bits() == b.to_bits())
);
```

## Python without NumPy

```python
import array
from pyrmathteos10 import _bulk

sa = array.array("d", [35.0, 34.5])
out = array.array("d", bytes(16))
status = array.array("i", bytes(8))
_bulk.call_batch("rho", [sa, array.array("d", [10.0]), array.array("d", [0.0])], [out], status)
```

The Python tests in `python/tests/test_bulk.py` run this form, the NumPy form and the
`ImportError`.
