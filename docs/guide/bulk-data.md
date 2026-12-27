# Bulk data: one call for a whole column

A table of ocean data has many rows. You can call a function one time for each row. In Python
this loop costs much more than the formula. A **bulk call** runs the same function for all rows
in one call. Each row gives the same bits as the plain function. A bulk call is in Rust, in C,
in Python, in R, in MATLAB, in Go, in JavaScript (wasm), in Java, in C# and in Fortran. It has no formula of its own: each row uses the plain function of the same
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

## The call in the other languages

Each language below calls the C library one time for the whole column, or runs the loop inside
the wasm module. The table of functions, the status codes (0 for a good row, 1 to 3 for a bad
row) and the rule for a constant input (a column with 1 value is used for every row) are the
same as in Rust, C and Python. A bad row gives NaN, not an error.

### R

`teos10_bulk("rho", sa, ct, p)` takes numeric vectors and gives the values and the status
codes. A bad row gives `NA`. See `r/README.md`.

### MATLAB

`[values, status] = ricemath_teos10_bulk('rho', sa, ct, p)` takes vectors. See
[the MATLAB page](../matlab.md).

### Go

`teos10.Bulk(name, inputs, out, status)` takes `[][]float64` inputs and fills `out` and
`status` (an `[]int32`). It returns an error for a bad call and then writes nothing. See
[the Go page](../go.md).

### JavaScript (wasm)

`teos10.f64.bulk('rho', sa, ct, p)` takes a `Float64Array` for each input and returns
`{ values, status }` (a `Float64Array` and an `Int32Array`). The loop is inside the module.

```js
const { values, status } = teos10.f64.bulk('rho',
  Float64Array.of(35, 35, -1), Float64Array.of(10, -5, 10), Float64Array.of(0));
// status is [0, 0, 1]; values[2] is NaN; the constant column p is used for every row
```

### Java

`Bulk.call(name, double[][] inputs, double[] out, int[] status)` in the package
`com.ricemath.teos10`. See `java/README.md`.

### C#

`Bulk.Call(name, double[][] inputs, double[] result, int[] status)`. See `csharp/README.md`.

### Fortran

`code = teos10_bulk('rho', inputs, out, status)` with `use ricemath_teos10_bulk`. See
`fortran/README.md`.

### Not yet in Ada, Perl, COBOL and Excel

These languages have no bulk call yet. The bulk call is on their list of missing functions.
Use the plain function in a loop there.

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

## Statistics in the call (Rust)

`ricemath_teos10::bulk::call_batch_stats` fills a `BulkStatistics` while it calculates, so the
result column need not be stored. Pass `None` for `output` and `row_status`: the call uses a small
buffer on the stack and allocates nothing. The parts are optional: `summary`, `limits`,
`histogram` and `groups`. Give `first_row` for each chunk of a file, and the row numbers (and the
statistics) continue over the chunks. Join the `BulkStatistics` of four threads with
`RunningSummary::merge`; the count, the failed count, the smallest and the largest value with
their rows are equal to one call, and the mean and the variance can differ in the last bits.

The statistics describe the results of the formula, not the uncertainty of the inputs. A failed
row is counted and left out of the other statistics. With no valid row the mean and the standard
deviation are `None`. A percentile from a histogram is a range between two bin edges. The group
numbers are indexed by the row number of the whole file.

## Statistics in the call (Python)

`call_array` and `call_batch` take optional keywords: `summary=True`, `limits=[...]`,
`histogram=(low, high, bins)`, `groups=[...]` (the group number of each row of the whole file),
`values=False` (statistics only: no result array is made), `first_row=n` and `stats=` (a
`BulkStatistics` from an earlier chunk). The library calculates the statistics in the same pass,
never in a Python loop. The result is a small object with named fields: `summary` (`count`,
`failed`, `mean`, `variance`, `min_row`, `min_value`, `max_row`, `max_value`),
`limits`, `histogram` (`counts`, `below`, `above`, `quantile_bounds`) and `groups`. Join the objects
of four threads with `merge`. With no such keyword the return value is the same as before.

```python
import numpy as np
from pyrmathteos10 import _bulk

sa = np.linspace(30.0, 36.0, 1000)
sa[::100] = -5.0  # these rows fail
columns = [sa, np.full(1000, 10.0), np.zeros(1000)]

(result,), status, stats = _bulk.call_array(
    "rho", columns, summary=True, limits=[1025.0], histogram=(1020.0, 1030.0, 10)
)
assert stats.summary.failed == 10  # a failed row is counted and left out
assert stats.summary.count == 990
assert stats.summary.max_row == 999
low, high = stats.histogram.quantile_bounds(0.5)  # a range between two bin edges
assert low < high

only = _bulk.call_array("rho", columns, summary=True, values=False)[2]
assert only.summary == stats.summary  # no result array was made
```

The statistics describe the results of the formula, not the uncertainty of the inputs. A failed
row is counted and left out of the other statistics. With no valid row the mean, the variance and
the smallest and largest value are `None`. A percentile from a histogram is a range between two
bin edges. The test `python/tests/test_bulk_stats.py` runs the block above.

## Statistics in the call (R, MATLAB, Go, JavaScript, Java, C# and Fortran)

Each of these languages has the same statistics as Rust and Python: a summary, limits, a
histogram and groups. The library (the Rust core, through the C library or the wasm module)
calculates them in the same pass. The slow language never calculates a statistic. A call with no
statistics works as before. Each result has named fields and a merge function that joins two
parts of a split run.

| Language | Call | Merge |
| --- | --- | --- |
| R | `teos10_bulk(name, ..., stats = teos10_bulk_stats(...))` | `teos10_bulk_merge(a, b)` |
| MATLAB | `ricemath_teos10_bulk(name, inputs, stats)` | `ricemath_teos10_bulk_merge(a, b)` |
| Go | `cgo.BulkWithStats(name, inputs, out, status, opts)` | `s.Merge(other)` |
| JavaScript (wasm) | `f64.bulk(name, ...columns, options)` | `f64.mergeBulkStatistics(a, b)` |
| Java | `Bulk.callWithStats(name, inputs, out, status, options)` | `s.merge(other)` |
| C# | `Bulk.Call(name, inputs, result, status, statistics: stats)` | `stats.Merge(other)` |
| Fortran | `teos10_bulk(name, inputs, out, status, stats=stats)` | `teos10_bulk_stats_merge(a, b)` |

In JavaScript the last argument of `bulk` can be an options object. `statistics: true` asks for
the summary only; `statistics: { limits, histogram: { low, high, bins }, groups, groupCount,
firstRow }` asks for more; `values: false` stores no result column. The result has `values`,
`status` and `statistics` (`count`, `failed`, `mean`, `m2`, `variance`, `min`, `max`, `limits`,
`histogram`, `groups` and `nextRow`).

```js
const sp = Float64Array.of(35, 36, -1, 34);
const { statistics } = f64.bulk('sr_from_sp', sp, { statistics: { limits: [35.16] } });
// statistics.count is 3 and statistics.failed is 1: a failed row is left out of the rest
```

In Fortran make the statistics with `teos10_bulk_stats_init`, pass them as `stats=`, and read
the fields `summary` (`count`, `failed`, `mean`, `m2`, `min_row`, `min_value`, `max_row`,
`max_value`), `below` and `at_or_above` (one for each limit), `hist_counts`, `hist_below`,
`hist_above` and `groups`.

```fortran
call teos10_bulk_stats_init(stats, limits=[1027.0_c_double])
code = teos10_bulk('rho', inputs, out, status, stats=stats)
! stats%summary%failed rows are counted and left out of the other statistics
```

The tests `wasm/tests/bulk.mjs` and `fortran/test/bulk_stats.f90` run these forms. Ada, Perl,
COBOL and Excel have no bulk call: they list the statistics names as missing.

Sources: Welford, B. P. (1962), doi:10.1080/00401706.1962.10490022 (locator "missing", read:
none); Chan, T. F., Golub, G. H. and LeVeque, R. J. (1983), doi:10.1080/00031305.1983.10483115
(the merge of two parts; locator "missing", read: none).
