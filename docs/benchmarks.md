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

| Function | Type | Elements | Scalar loop ns/element | Scalar batch ns/element | SIMD batch ns/element |
|---|---|---|---|---|---|
| `sr_from_sp_batch` | f32 | 64 | 9.824 | 7.686 | 81.123 |
| `sp_from_sr_batch` | f32 | 64 | 6.911 | 7.388 | 23.893 |
| `sa_from_sp_batch` | f32 | 64 | 7.443 | 8.006 | 29.852 |
| `sr_from_sp_batch` | f32 | 1000 | 7.096 | 7.987 | 23.485 |
| `sp_from_sr_batch` | f32 | 1000 | 9.385 | 8.631 | 30.899 |
| `sa_from_sp_batch` | f32 | 1000 | 7.997 | 8.889 | 54.252 |
| `sr_from_sp_batch` | f32 | 100000 | 7.884 | 7.702 | 41.337 |
| `sp_from_sr_batch` | f32 | 100000 | 7.745 | 7.562 | 30.432 |
| `sa_from_sp_batch` | f32 | 100000 | 10.936 | 8.494 | 127.482 |
| `sr_from_sp_batch` | f64 | 64 | 4.516 | 4.251 | 5.996 |
| `sp_from_sr_batch` | f64 | 64 | 3.991 | 3.688 | 7.150 |
| `sa_from_sp_batch` | f64 | 64 | 4.822 | 10.516 | 7.532 |
| `sr_from_sp_batch` | f64 | 1000 | 11.166 | 12.142 | 5.726 |
| `sp_from_sr_batch` | f64 | 1000 | 5.624 | 4.020 | 6.276 |
| `sa_from_sp_batch` | f64 | 1000 | 6.574 | 6.697 | 22.761 |
| `sr_from_sp_batch` | f64 | 100000 | 6.532 | 3.882 | 17.942 |
| `sp_from_sr_batch` | f64 | 100000 | 3.561 | 4.141 | 6.163 |
| `sa_from_sp_batch` | f64 | 100000 | 10.428 | 16.395 | 57.755 |

The scalar columns come from the build without `simd`.
The SIMD column comes from the build with `simd`.
The forced fallback run also selected `scalar` and passed the bit checks.
It is a separate check and is not a table column.
AVX2 was slower than scalar batch in all 18 rows of this run.
This run shows no SIMD speed gain. Do not assume that enabling the feature is faster.
The project gate ran during measurement. CPU load varied, and these timings are noisy.
Repeat the commands with low CPU load before making a performance decision.
These are AVX2 measurements. NEON speed was not measured.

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
