# C library

`capi/` is a thin, stateless C layer over the Rust crate. It has no formulas of
its own: each f64 or f32 result has the bits of the corresponding Rust result.
The library is not published. Its generated C99 header is
[`capi/include/ricemath_teos10.h`](../capi/include/ricemath_teos10.h).

## Build and link

From the repository root, build the static and shared libraries:

```sh
cargo build --release -p ricemath-teos10-capi
```

On Linux, compile a program with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_teos10_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and set its search path when running:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_teos10_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

For a microcontroller with the Rust target installed, build without `std`:

```sh
cargo rustc --release -p ricemath-teos10-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The archive is under `target/thumbv7em-none-eabihf/release/`. It includes a panic
handler; firmware must link only one Rust static library. The firmware supplies
its own entry point and target linker configuration.

Generate the header with `python3 -I tools/gen_capi.py`. The gate checks it with
`--check`, builds the libraries, and compiles and runs the example below.

## Names, arguments and units

`rm_teos10_<function>` computes in f64 using C `double`; append `_f32` to compute
in f32 using C `float`, including the output. Floating arguments follow the Rust
function's order. For `gibbs` and `gibbs_ice`, derivative orders come first as
`uint32_t`. Scalar calls then take `out`, a pointer to one result. Every fallible
call takes `rm_teos10_error_detail *detail` last; `NULL` is allowed.

The table lists the original thermodynamic functions by Rust module. Names omit the
`rm_teos10_` prefix and optional `_f32` suffix; scalar arguments omit `out, detail`.
`sa`, `sr`, and `delta_sa` are in g/kg; `sp` is dimensionless Practical Salinity.
`t` is in-situ temperature, `ct` Conservative Temperature, and `pt` potential
temperature at zero sea pressure, all in degrees C (ITS-90). `p` and `p_ref` are
sea pressures in dbar (absolute pressure minus 10.1325 dbar). Derivatives with
respect to pressure use Pa. `grav` is caller-supplied gravity in m/s².

| Module | Function | Arguments | Result unit |
|---|---|---|---|
| salinity | `sr_from_sp` | `sp` | g/kg |
| salinity | `sp_from_sr` | `sr` | dimensionless |
| salinity | `sa_from_sp` | `sp, delta_sa` | g/kg |
| salinity | `sp_from_sa` | `sa, delta_sa` | dimensionless |
| potential | `pt_from_t` | `sa, t, p, p_ref` | °C at `p_ref` |
| potential | `pt0_from_t` | `sa, t, p` | °C at 0 dbar |
| density | `rho_t` | `sa, t, p` | kg/m³ |
| density | `specvol_t` | `sa, t, p` | m³/kg |
| density | `alpha_wrt_t` | `sa, t, p` | 1/K |
| density | `beta_const_t` | `sa, t, p` | kg/g |
| density | `kappa_t` | `sa, t, p` | 1/Pa (isentropic) |
| density | `kappa_const_t` | `sa, t, p` | 1/Pa (isothermal) |
| density | `sound_speed_t` | `sa, t, p` | m/s |
| gibbs | `gibbs` | `ns, nt, np, sa, t, p` | J/kg / ((g/kg)^ns K^nt Pa^np) |
| conservative | `pot_enthalpy_from_pt` | `sa, pt` | J/kg |
| conservative | `ct_from_pt` | `sa, pt` | °C |
| conservative | `pt_from_ct` | `sa, ct` | °C |
| conservative | `ct_from_t` | `sa, t, p` | °C |
| conservative | `t_from_ct` | `sa, ct, p` | °C |
| ct_props | `rho` | `sa, ct, p` | kg/m³ |
| ct_props | `specvol` | `sa, ct, p` | m³/kg |
| ct_props | `alpha` | `sa, ct, p` | 1/K (with respect to CT) |
| ct_props | `beta` | `sa, ct, p` | kg/g (at fixed CT) |
| ct_props | `sound_speed` | `sa, ct, p` | m/s |
| ct_props | `sigma0` | `sa, ct` | kg/m³ (density at 0 dbar minus 1000) |
| energy | `entropy_t` | `sa, t, p` | J/(kg K) |
| energy | `enthalpy_t` | `sa, t, p` | J/kg |
| energy | `internal_energy_t` | `sa, t, p` | J/kg |
| energy | `cp_t` | `sa, t, p` | J/(kg K) |
| chemical | `chem_potential_water_t` | `sa, t, p` | J/g |
| chemical | `chem_potential_relative_t` | `sa, t, p` | J/g |
| chemical | `dilution_coefficient_t` | `sa, t, p` | J/g |
| freezing | `t_freezing` | `sa, p` | °C (air-free) |
| freezing | `ct_freezing` | `sa, p` | °C (air-free CT) |
| ice | `rho_ice` | `t, p` | kg/m³ |
| ice | `gibbs_ice` | `nt, np, t, p` | J/kg / (K^nt Pa^np) |
| stability | `n_squared` | `sa1, ct1, p1, sa2, ct2, p2, grav` | 1/s² |
| stability | `n_squared_profile` | `sa, ct, p, n, grav, n2, p_mid, detail` | `n2`: 1/s²; `p_mid`: dbar |

Additional conservative functions use the same status, output and detail conventions:

| Function | Arguments | Result |
|---|---|---|
| `entropy_from_pt` | `sa, pt` | J/(kg K) |
| `pt_from_entropy` | `sa, entropy` | °C |
| `entropy_from_ct` | `sa, ct` | J/(kg K) |
| `ct_from_entropy` | `sa, entropy` | °C |
| `ct_from_enthalpy` | `sa, h, p` | °C; `h` in J/kg |
| `ct_first_derivatives` | `sa, pt` | `[CT_SA, CT_pt]`, per g/kg and K |
| `ct_first_derivatives_wrt_t` | `sa, t, p` | `[CT_SA, CT_t, CT_p]`, per g/kg, K and Pa |
| `pt_first_derivatives` | `sa, ct` | `[pt_SA, pt_CT]`, per g/kg and K |

The three derivative calls take `out` pointing to two or three consecutive values
in the listed order, with the same scalar type as the inputs. The entire result
is written only on success; on failure all output elements stay unchanged.
The buffer must be aligned, writable, and disjoint from `detail`.

For Gibbs derivatives, total order is at most two; all zero orders give Gibbs
energy. Input validity and physical ranges are those of the Rust functions.

## Profiles and pointer rules

`n_squared_profile` takes three input pointers (`sa`, `ct`, `p`) to `n` values,
where `n` is `size_t`, and two output pointers (`n2`, `p_mid`) to `n - 1` values.
Supply at least two bottles, in increasing pressure order. Temperatures are CT.
Each output pair is the two-bottle result and the arithmetic midpoint pressure.
If pair `i` fails, pairs before `i` remain written and subsequent pairs are
untouched. Pair errors encode the kind alone; the detail names the core pair
field (`sa1`, `ct1`, `p1`, `sa2`, `ct2`, `p2`, or `grav`).

All input and output array pointers must be non-null, even for `n < 2`; for
`n < 2` no array memory is accessed. Non-null pointers must have the correct
alignment, accessible length, and lifetime for the call. Output buffers must
not overlap another argument. The library checks null pointers, but cannot
check lengths, alignment, lifetime or overlap. Scalar `out` is written only on
success and stays unchanged on failure. Required null pointers return a
`null_pointer` code before input validation; `detail` is optional.

## Status codes

Every thermodynamic call returns `int32_t`: zero is success. An error with a
known C argument position is `kind + 256 * (position + 1)`, where positions are
zero-based and include derivative orders and output pointers. An error without
a C position gives the kind alone. The core field `order` for invalid Gibbs
orders is not a C argument, so it gives kind 1 alone.

| Kind | Name | Meaning |
|---|---|---|
| 0 | `ok` | Success |
| 1 | `invalid_input` | Core input validation failed |
| 2 | `no_value` | Core cannot produce a finite or defined value |
| 3 | `no_convergence` | Core iteration did not converge |
| 4 | `null_pointer` | A required pointer is null |
| 5 | `panic` | A Rust panic was caught at the boundary |
| 6 | `unknown_error` | A core error variant unknown to this layer |

`rm_teos10_error_kind(code)` returns the low byte (`code & 255`).
`rm_teos10_error_kind_name(code)` returns its static NUL-terminated name, or
`"unknown"` for an unrecognized kind. For a code with a position, decode it as
`code / 256 - 1`; for a kind alone that expression gives -1.
`rm_teos10_version()` returns the core version as a static NUL-terminated string.
These three helper functions have no `detail` argument. Do not free their strings.

## Caller-owned error details

Pass `NULL` to omit details, or a pointer to one writable, aligned
`rm_teos10_error_detail`. Its size is 208 bytes on every supported target:

| Member | C type | Byte offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`code` repeats the return code. The `set` bits say which numeric details are
valid: `RM_TEOS10_DETAIL_EXPECTED` (1), `RM_TEOS10_DETAIL_FOUND` (2),
`RM_TEOS10_DETAIL_INDEX` (4), `RM_TEOS10_DETAIL_EXPECTED_VALUE` (8), and
`RM_TEOS10_DETAIL_FOUND_VALUE` (16). No present error of this crate sets a bit;
these numeric fields are zero and do not describe a bound or index.

`field` is the core field name, whereas the code identifies the C argument
position. For example, `gibbs` may report field `order` without a position.
`reason` contains the core error text; boundary errors supply boundary text.
Both arrays contain NUL-terminated UTF-8, empty when no text applies, truncated
at a character boundary if needed. The whole struct is written once on every
outcome and is all zero on success. Use one struct for each call in progress;
it must not overlap another argument. The library retains no detail pointer.

With `std`, the boundary catches unwinding Rust panics and returns kind 5;
a build configured to abort cannot recover a panic. Without `std`, the embedded
panic handler loops. Core functions normally return errors. Calls hold no
shared mutable state and may run concurrently on any thread with independent
outputs and detail structs. The C boundary uses `unsafe` for pointer access;
the core Rust crate forbids unsafe code.

## Example

[`capi/examples/example.c`](../capi/examples/example.c) uses `SP = 35`,
`delta_sa = 0`, `t = 10` °C and `p = 1000` dbar, then shows one invalid input.
Build and run it from the repository root:

```sh
cc -std=c99 -I capi/include capi/examples/example.c target/release/libricemath_teos10_capi.a -ldl -lpthread -lm -o target/capi-example
./target/capi-example
```

The gate compares both the static and shared programs with this captured output:

<!-- expected output of capi/examples/example.c -->
```text
sa_from_sp: 35.16504
rho_t: 1031.43276276798
ct_from_t: 9.86901688173201
rho: 1031.43276276798
t_freezing: -2.68330617581425
n_squared: 7.53080773326336e-06
rho_t_f32: 1031.432
error: code=257 kind=1 name=invalid_input position=0 field=sa
```

## Additional CT, freezing and stability calls

Both precisions follow the existing status and detail conventions.

| Function | Arguments | Result |
|---|---|---|
| `sigma1` | `sa, ct` | Rust scalar result and units |
| `sigma2` | `sa, ct` | Rust scalar result and units |
| `sigma3` | `sa, ct` | Rust scalar result and units |
| `sigma4` | `sa, ct` | Rust scalar result and units |
| `enthalpy` | `sa, ct, p` | Rust scalar result and units |
| `internal_energy` | `sa, ct, p` | Rust scalar result and units |
| `kappa` | `sa, ct, p` | Rust scalar result and units |
| `alpha_on_beta` | `sa, ct, p` | Rust scalar result and units |
| `specvol_anom_standard` | `sa, ct, p` | Rust scalar result and units |
| `dynamic_enthalpy` | `sa, ct, p` | Rust scalar result and units |
| `sa_from_rho` | `rho, ct, p` | Rust scalar result and units |
| `ct_maxdensity` | `sa, p` | Rust scalar result and units |
| `t_freezing_dsa` | `sa, p` | Rust scalar result and units |
| `t_freezing_dp` | `sa, p` | Rust scalar result and units |
| `latentheat_melting` | `sa, p` | Rust scalar result and units |
| `sa_freezing_from_t` | `t, p` | Rust scalar result and units |
| `melting_ice_sa_ct_ratio` | `sa, ct, p, t_ih` | Rust scalar result and units |
| `melting_ice_equilibrium_sa_ct_ratio` | `sa, p` | Rust scalar result and units |
| `melting_ice_into_seawater` | `sa, ct, p, w_ih, t_ih` | two consecutive outputs in Rust order |
| `ct_freezing_first_derivatives` | `sa, p` | two consecutive outputs in Rust order |
| `sa_freezing_from_ct` | `ct, p` | Rust scalar result and units |
| `pressure_freezing_ct` | `sa, ct` | Rust scalar result and units |
| `pot_enthalpy_ice_freezing` | `sa, p` | Rust scalar result and units |
| `turner_angle` | `sa1, ct1, p1, sa2, ct2, p2` | Rust scalar result and units |
| `stability_ratio` | `sa1, ct1, p1, sa2, ct2, p2` | Rust scalar result and units |
| `turner_profile` | `sa, ct, p, tu, rsubrho, p_mid` | profile output pointers, each n - 1 long |
| `grav` | `lat, z` | Rust scalar result and units |

`turner_profile` takes `sa, ct, p, n, tu, rsubrho, p_mid, detail`.
Its pointer rules and partial writes follow `n_squared_profile`; no gravity argument is needed.
