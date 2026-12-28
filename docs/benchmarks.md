# Batch benchmarks

Processor family: Intel Core i7, 11th generation (i7-11850H), x86-64, AVX2.
Compiler: `rustc 1.100.0 (0ef1bc386 2026-11-09)`.
Measured on 2026-12-15 UTC with Cargo's default release benchmark profile.
No target CPU flags were set. The SIMD build selected `avx2`.

Each value is the median of seven samples, in nanoseconds per element.
Lower values are better. Each sample repeats the full array at least 20 times.
A calibration increases the repeat count for short samples.
Allocation and bit checks are outside the timer. Inputs and outputs use `black_box`.
Inputs cycle from 0.25 to 40.0. Salinity anomalies cycle from 0 to 0.006 g/kg.
All lanes are valid. The benchmark checks each output against the scalar result.
The scalar loop writes the same result type as the batch call.
These measurements include dispatch and output writes. Cache and clock changes affect them.

| Function | Type | Elements | Scalar loop ns/element | SIMD batch before ns/element | SIMD batch after ns/element |
|---|---|---|---|---|---|
| `sr_from_sp_batch` | f32 | 64 | 10.115 | 81.123 | 2.133 |
| `sp_from_sr_batch` | f32 | 64 | 10.212 | 23.893 | 2.499 |
| `sa_from_sp_batch` | f32 | 64 | 11.294 | 29.852 | 2.430 |
| `sr_from_sp_batch` | f32 | 1000 | 11.577 | 23.485 | 1.979 |
| `sp_from_sr_batch` | f32 | 1000 | 11.486 | 30.899 | 2.164 |
| `sa_from_sp_batch` | f32 | 1000 | 12.067 | 54.252 | 2.076 |
| `sr_from_sp_batch` | f32 | 100000 | 12.160 | 41.337 | 2.744 |
| `sp_from_sr_batch` | f32 | 100000 | 12.068 | 30.432 | 2.672 |
| `sa_from_sp_batch` | f32 | 100000 | 12.204 | 127.482 | 2.827 |
| `sr_from_sp_batch` | f64 | 64 | 7.432 | 5.996 | 2.770 |
| `sp_from_sr_batch` | f64 | 64 | 7.987 | 7.150 | 3.262 |
| `sa_from_sp_batch` | f64 | 64 | 10.271 | 7.532 | 3.137 |
| `sr_from_sp_batch` | f64 | 1000 | 7.618 | 5.726 | 2.371 |
| `sp_from_sr_batch` | f64 | 1000 | 7.575 | 6.276 | 2.794 |
| `sa_from_sp_batch` | f64 | 1000 | 10.157 | 22.761 | 2.747 |
| `sr_from_sp_batch` | f64 | 100000 | 7.749 | 17.942 | 3.135 |
| `sp_from_sr_batch` | f64 | 100000 | 7.927 | 6.163 | 3.238 |
| `sa_from_sp_batch` | f64 | 100000 | 9.561 | 57.755 | 3.411 |

The scalar columns come from the build without `simd`.
The SIMD column comes from the build with `simd`.
The forced fallback run also selected `scalar` and passed the bit checks.
It is a separate check and is not a table column.
Re-measured on 2026-12-27 UTC on the same machine (8 cores, shared, load average above 100).
Each "after" value and each loop value is the median of five runs of the benchmark command.
The "before" column is the SIMD column of the run of 2026-12-15 above and is not re-measured.
Cause: the old kernel was cause (a)/(b) of the task text. Each group of lanes went through
`T::from_f64(x.to_f64())`, small arrays and a check of its own before and after the arithmetic,
and the result array passed through memory. The new AVX2 path has one kernel for f32 and one
for f64, each with `#[target_feature(enable = "avx2")]` and the full loop inside it. It loads
the slices directly, checks a whole group with vector compares and one mask, and calls the scalar
function only for a group with an invalid lane and for the tail. The bits of each result are those
of the scalar function (no fused multiply-add, same order). All three kernels
(`sr_from_sp_batch`, `sp_from_sr_batch`, `sa_from_sp_batch`) keep their AVX2 path for f32 and f64:
each is faster than the scalar loop at 64, 1000 and 100000 elements, so no kernel was removed.
These are AVX2 measurements. NEON speed was not measured; the NEON kernel is not changed.

Run these commands from the repository root. Each run prints its selected kernel.
The first run measures the scalar loop and scalar batch.
The second checks scalar fallback with the feature on.
The third measures the scalar loop and selected SIMD batch.
Check for `avx2` or `neon` in the third run before calling it a SIMD measurement.
A processor without support prints `scalar`.

```sh
nice -n 10 cargo bench --offline --locked -j 2 --bench batch -- --test --ignored --nocapture
RM_TEOS10_FORCE_SCALAR=1 nice -n 10 cargo bench --offline --locked -j 2 --bench batch --features simd -- --test --ignored --nocapture
nice -n 10 cargo bench --offline --locked -j 2 --bench batch --features simd -- --test --ignored --nocapture
```

The benchmark uses the stable test harness. It needs no benchmark dependency.
The timing test is ignored in normal test runs. The `--test` flag selects it in benchmark mode.
Check the table format and README instructions without timing:

```sh
nice -n 10 cargo test --offline --locked -j 2 --bench batch
```

## Plain scalar calls

Time per call of the three most used scalar functions at the current head, f64.
Command: `cargo test --offline --release --bench plain_calls -- --nocapture`.
Method: seven samples of 20000 calls each over cycling inputs (salinity 30 to 40 g/kg,
temperature 0.5 to 20 degrees C, pressure 0 to 3900 dbar); the value is the median sample in
nanoseconds per call. Inputs and outputs use `black_box`. The compiler is `rustc 1.100.1`
(release profile, no target CPU flags). Cache and clock changes affect the values.

| Function | f64 ns/call |
|---|---|
| rho | 17223 |
| ct_from_t | 8795 |
| sa_from_sp | 9.2 |

## Bulk calls

A bulk call runs one function for all rows of a column in one call
(see [the bulk guide](guide/bulk-data.md)). Measured on 2026-12-25 UTC, release build, no
target CPU flags. Each value is the median of five samples, in nanoseconds per row. Python loop:
the plain Python function called for each row. Python bulk: one `call_batch` call on
`array.array` data. Rust loop: the plain Rust function for each row. Rust bulk: one
`call_batch` call. `rho` is a costly function, so the loop overhead is small against the formula.
`sa_from_sp` is a cheap function, so the Python loop spends its time on the call, not on the
formula. Cache and clock changes affect the values.

| Function | Rows | Python loop ns/row | Python bulk ns/row | Rust loop ns/row | Rust bulk ns/row |
|---|---|---|---|---|---|
| `rho` | 1000 | 42126.8 | 26525.5 | 31805.9 | 21186.9 |
| `rho` | 100000 | 30482.7 | 19046.5 | 21484.2 | 23786.2 |
| `sa_from_sp` | 1000 | 5957.3 | 87.2 | 7.5 | 12.0 |
| `sa_from_sp` | 100000 | 6696.0 | 10.2 | 6.2 | 9.6 |

Command, from the repository root (the Rust numbers come from `cargo test --release --bench bulk_calls`;
`tools/bench_bulk.py` reads that output and writes `docs/bulk-facts.json`):

```sh
cargo build --offline --locked --release -p ricemath-teos10-capi
mkdir -p target/bulk
cargo test --offline --locked --release --bench bulk_calls -- --nocapture > target/bulk/rust.txt
RICEMATH_TEOS10_LIB=target/release/libricemath_teos10_capi.so \
  python3 -I tools/bench_bulk.py target/bulk/rust.txt
```
