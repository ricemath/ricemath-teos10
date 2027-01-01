# WebAssembly module and JavaScript wrapper
The `wasm/` crate exposes the thermodynamic functions listed in its function table through numbered plain C ABI calls in f64 and f32.
It has no imports, wasm-bindgen, wasm-pack or npm dependency; one instance serves one thread, allocates its lists, and traps on a Rust panic.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Crate wasm/: call exports for the listed functions | done |
| 2 | JavaScript wrapper wasm/js/ with types | done |
| 3 | Gate step: build, types check, fixture replay under Node with equal bits | done |
| 4 | Document, Node example, README | done |

## Install from npm

```sh
npm install @ricemath/teos10
```

Use Node 22 or later.
The package is an ES module only.
The npm page is https://www.npmjs.com/package/@ricemath/teos10.
The sources are at https://github.com/ricemath/ricemath-teos10.

## Build

From the repository root, the owner installs the target once (the gate does not
install it), then builds the release module:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown -p ricemath-teos10-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_teos10_wasm.wasm`.
No wasm-bindgen, wasm-pack or npm is needed.

## Module ABI
All addresses are u32 byte offsets into the exported linear `memory`; strings are static NUL-terminated UTF-8.
Export names below have the prefix `rm_teos10_wasm_`:

| Export | Parameters | Return |
|---|---|---|
| `args` | `count: u32` | u32 address of `count` zeroed f64 slots |
| `call` | `function: u32` | i32 status, f64 computation |
| `call_f32` | `function: u32` | i32 status, f32 computation |
| `result_ptr` | none | u32 address of f64 results |
| `result_len` | none | u32 number of results |
| `detail_ptr` | none | u32 address of the last detail |
| `function_count` | none | u32, 38 |
| `function_name` | `function: u32` | u32 name address; zero for unknown numbers |
| `kind_name` | `code: i32` | u32 error-kind name address |
| `version` | none | u32 core version string address |
Call `args(count)`, obtain a fresh memory view, and write the f64 arguments in table order, then call `call(number)` or `call_f32(number)`.
Read `result_len`, `result_ptr` and `detail_ptr` after the call; refresh memory views after any export that can allocate because memory can grow.
The next `args` invalidates the argument address; the next call invalidates result contents and replaces the detail. Do not free these addresses or write outside the argument slots.
For f32, floats are rounded to f32 before the core call, and results are widened exactly to f64. Orders remain integers from 0 to 255; other values give 100.
Profile arguments are `grav`, then `n` salinities, `n` CT values and `n` pressures; the length must be `1 + 3n`. Success returns `n - 1` N² values followed by `n - 1` midpoint pressures.
For `n < 2`, the core receives empty slices and returns the C-library error. Every failed call empties the result list; success resets every detail field to zero.
The detail uses the C library's 208-byte layout; numeric fields are valid only when their `set` bit is set (1 expected, 2 found, 4 index, 8 expected_value, 16 found_value). Currently all are unset and zero.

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
Status is `kind + 256 * (position + 1)` for a known zero-based C argument position, including derivative orders; otherwise it is the kind alone. Invalid Gibbs `order` and profile pair errors have no position.
Kinds are 0 `ok`, 1 `invalid_input`, 2 `no_value`, 3 `no_convergence`, 4 `null_pointer`, 5 `panic`, and 6 `unknown_error`, matching the C library. This boundary traps on panic and takes numeric addresses internally, so it does not generate kinds 4 or 5.
Kind 100 `bad_call` means an unknown function number, wrong argument count or malformed order; `field` is empty and `reason` describes the request error. Other details and kind names match the C library; unrecognized kinds are named `unknown`.
Argument units and validity are those of [the C API](c-api.md#names-arguments-and-units); scalar results below give their units.

| Number | Function | Arguments | Results |
|---|---|---|---|
| 0 | `sr_from_sp` | `sp` | g/kg |
| 1 | `sp_from_sr` | `sr` | dimensionless |
| 2 | `sa_from_sp` | `sp, delta_sa` | g/kg |
| 3 | `sp_from_sa` | `sa, delta_sa` | dimensionless |
| 4 | `pt_from_t` | `sa, t, p, p_ref` | °C at `p_ref` |
| 5 | `pt0_from_t` | `sa, t, p` | °C at 0 dbar |
| 6 | `rho_t` | `sa, t, p` | kg/m³ |
| 7 | `specvol_t` | `sa, t, p` | m³/kg |
| 8 | `alpha_wrt_t` | `sa, t, p` | 1/K |
| 9 | `beta_const_t` | `sa, t, p` | kg/g |
| 10 | `kappa_t` | `sa, t, p` | 1/Pa (isentropic) |
| 11 | `kappa_const_t` | `sa, t, p` | 1/Pa (isothermal) |
| 12 | `sound_speed_t` | `sa, t, p` | m/s |
| 13 | `gibbs` | `ns, nt, np, sa, t, p` | J/kg / ((g/kg)^ns K^nt Pa^np) |
| 14 | `pot_enthalpy_from_pt` | `sa, pt` | J/kg |
| 15 | `ct_from_pt` | `sa, pt` | °C |
| 16 | `pt_from_ct` | `sa, ct` | °C |
| 17 | `ct_from_t` | `sa, t, p` | °C |
| 18 | `t_from_ct` | `sa, ct, p` | °C |
| 19 | `rho` | `sa, ct, p` | kg/m³ |
| 20 | `specvol` | `sa, ct, p` | m³/kg |
| 21 | `alpha` | `sa, ct, p` | 1/K (with respect to CT) |
| 22 | `beta` | `sa, ct, p` | kg/g (at fixed CT) |
| 23 | `sound_speed` | `sa, ct, p` | m/s |
| 24 | `sigma0` | `sa, ct` | kg/m³ (density at 0 dbar minus 1000) |
| 25 | `entropy_t` | `sa, t, p` | J/(kg K) |
| 26 | `enthalpy_t` | `sa, t, p` | J/kg |
| 27 | `internal_energy_t` | `sa, t, p` | J/kg |
| 28 | `cp_t` | `sa, t, p` | J/(kg K) |
| 29 | `chem_potential_water_t` | `sa, t, p` | J/g |
| 30 | `chem_potential_relative_t` | `sa, t, p` | J/g |
| 31 | `dilution_coefficient_t` | `sa, t, p` | J/g |
| 32 | `t_freezing` | `sa, p` | °C (air-free) |
| 33 | `ct_freezing` | `sa, p` | °C (air-free CT) |
| 34 | `rho_ice` | `t, p` | kg/m³ |
| 35 | `n_squared` | `sa1, ct1, p1, sa2, ct2, p2, grav` | 1/s² |
| 36 | `gibbs_ice` | `nt, np, t, p` | J/kg / (K^nt Pa^np) |
| 37 | `n_squared_profile` | `grav, sa[n], ct[n], p[n]` | `n2[n-1], p_mid[n-1]` (1/s², dbar) |

## JavaScript wrapper

`wasm/js/teos10.js` is an ES module for Node 22 and browsers with handwritten
`teos10.d.ts` declarations. Its value exports are `KIND` (frozen status kinds),
`Teos10Error`, and `load`. The package has no dependencies. `await load()` with no
argument loads `teos10.wasm` next to `teos10.js` (Node reads the file; a browser
uses `fetch`); `wasm/build-npm.sh` builds and copies that file, which is not
committed. The caller can also supply an `ArrayBuffer`, typed array, or compiled
`WebAssembly.Module` to `await load(source)`. Instantiation uses no imports.
The returned object has exactly `version`, `exports` (the raw module exports),
`functionNames` (38 frozen names read from the module), `f64`, and `f32`.

Both `f64` and `f32` have the same 39 members below. Arguments follow C order,
with scalar arguments represented as JavaScript numbers. Units of inputs and
valid ranges are those in the C API. `call` accepts the snake_case module name
and returns a fresh `Float64Array` copy; named scalar methods return a number.
Profiles accept three equal-length arrays or typed arrays, with at least two
bottles, and return independent `Float64Array` values `n2` and `pMid`.
Each float input to `f32` is rounded to f32, and each result is an f32 value
represented exactly as a JavaScript number. Derivative orders remain integers.

| Member | Arguments | Result | Unit |
|---|---|---|---|
| `call` | `name, args` | `Float64Array` | As named function |
| `srFromSp` | `sp` | number | g/kg |
| `spFromSr` | `sr` | number | dimensionless |
| `saFromSp` | `sp, deltaSa` | number | g/kg |
| `spFromSa` | `sa, deltaSa` | number | dimensionless |
| `ptFromT` | `sa, t, p, pRef` | number | °C at `p_ref` |
| `pt0FromT` | `sa, t, p` | number | °C at 0 dbar |
| `rhoT` | `sa, t, p` | number | kg/m³ |
| `specvolT` | `sa, t, p` | number | m³/kg |
| `alphaWrtT` | `sa, t, p` | number | 1/K |
| `betaConstT` | `sa, t, p` | number | kg/g |
| `kappaT` | `sa, t, p` | number | 1/Pa (isentropic) |
| `kappaConstT` | `sa, t, p` | number | 1/Pa (isothermal) |
| `soundSpeedT` | `sa, t, p` | number | m/s |
| `gibbs` | `ns, nt, np, sa, t, p` | number | J/kg / ((g/kg)^ns K^nt Pa^np) |
| `potEnthalpyFromPt` | `sa, pt` | number | J/kg |
| `ctFromPt` | `sa, pt` | number | °C |
| `ptFromCt` | `sa, ct` | number | °C |
| `ctFromT` | `sa, t, p` | number | °C |
| `tFromCt` | `sa, ct, p` | number | °C |
| `rho` | `sa, ct, p` | number | kg/m³ |
| `specvol` | `sa, ct, p` | number | m³/kg |
| `alpha` | `sa, ct, p` | number | 1/K (with respect to CT) |
| `beta` | `sa, ct, p` | number | kg/g (at fixed CT) |
| `soundSpeed` | `sa, ct, p` | number | m/s |
| `sigma0` | `sa, ct` | number | kg/m³ (density at 0 dbar minus 1000) |
| `entropyT` | `sa, t, p` | number | J/(kg K) |
| `enthalpyT` | `sa, t, p` | number | J/kg |
| `internalEnergyT` | `sa, t, p` | number | J/kg |
| `cpT` | `sa, t, p` | number | J/(kg K) |
| `chemPotentialWaterT` | `sa, t, p` | number | J/g |
| `chemPotentialRelativeT` | `sa, t, p` | number | J/g |
| `dilutionCoefficientT` | `sa, t, p` | number | J/g |
| `tFreezing` | `sa, p` | number | °C (air-free) |
| `ctFreezing` | `sa, p` | number | °C (air-free CT) |
| `rhoIce` | `t, p` | number | kg/m³ |
| `nSquared` | `sa1, ct1, p1, sa2, ct2, p2, grav` | number | 1/s² |
| `gibbsIce` | `nt, np, t, p` | number | J/kg / (K^nt Pa^np) |
| `nSquaredProfile` | `sa, ct, p, grav` | `{ n2, pMid }` | 1/s², dbar |

A nonzero status throws `Teos10Error`. Its fields are `name` (`"Teos10Error"`),
`code` (returned status), `kind` (`code & 255`), `kindName` (module text),
`position` (`(code >> 8) - 1`, zero-based C position or -1), `field` (core
field or empty text), and `reason` (detail text). The message is
`kindName (code N)`, followed by `: field: reason` when present; empty parts
are omitted. Unknown names, wrong named argument counts, and unequal profile
lengths throw code 100 (`KIND.BAD_CALL`) before invoking the calculation.

## Use from Node

Run an ES module from the repository root with Node 22 or later:

```js
import { load } from './wasm/js/teos10.js';
import { readFileSync } from 'node:fs';
const m = await load(readFileSync('target/wasm32-unknown-unknown/release/ricemath_teos10_wasm.wasm'));
const sa = m.f64.saFromSp(35, 0);
console.log(m.f64.rhoT(sa, 10, 1000));
```

## Bulk call

**Statistics in the bulk call.** The last argument of `bulk` can be an options object: `teos10.f64.bulk(name, ...columns, { statistics: { limits: [35], histogram: { low, high, bins }, groups, groupCount, firstRow }, values })`. `statistics: true` asks for the summary only; `values: false` stores no result column. The module (the Rust core) calculates the statistics; no statistic is calculated in JavaScript. The result gets a `statistics` field: `count`, `failed`, `mean`, `m2`, `variance`, `min` and `max` (`{ row, value }` or `null`), `limits` (`limit`, `below`, `atOrAbove`), `histogram` (`low`, `high`, `below`, `above`, `counts`), `groups` and `nextRow` (use it as `firstRow` of the next chunk). A failed row is counted in `failed` and left out of the other statistics. `teos10.f64.mergeBulkStatistics(a, b)` joins two results of equal limits, edges and groups; a mismatch throws a `Teos10Error`. A call with no options object works as before. The module ABI adds `rm_teos10_wasm_stats_args`, `rm_teos10_wasm_bulk_call_stats`, `rm_teos10_wasm_stats_out_ptr`, `rm_teos10_wasm_stats_out_len`, `rm_teos10_wasm_stats_merge_args` and `rm_teos10_wasm_stats_merge`.

`teos10.f64.bulk(name, ...columns)` runs one function for a whole column in one call; the loop is inside the module. Each column is a `Float64Array`. A column of length 1 is used for every row. It returns `{ values, status }`: a `Float64Array` and an `Int32Array`. A good row has status 0 and the bits of the plain call. A bad row has NaN and status 1 to 3. A wrong name, column count or length throws a `Teos10Error` of kind `BAD_CALL` (or 7, 8 or 9 from the table). The module ABI has `rm_teos10_wasm_bulk_args`, `rm_teos10_wasm_bulk_call`, `rm_teos10_wasm_bulk_inputs`, `rm_teos10_wasm_bulk_out_ptr` and `rm_teos10_wasm_bulk_status_ptr`. See [the bulk guide](guide/bulk-data.md).

## Uncertainty

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-teos10/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side.

Plain calls do not change. A call with plain numbers gives the same number as before. This section is for people who measured their inputs and want to know how much the result can vary.

To add uncertainty, replace a number with a record `{ value, stdDev }`: the measured value and its standard deviation, in the unit of the value. A temperature has a standard deviation in kelvin, as a difference. Plain numbers and records can be mixed in one call, and a `stdDev` of 0 is an exact input. The plain call and the uncertain call side by side:

```js
import { load } from './wasm/js/teos10.js';
import { readFileSync } from 'node:fs';
const teos10 = await load(readFileSync("target/wasm32-unknown-unknown/release/ricemath_teos10_wasm.wasm"));
// Plain call: a number.
console.log(teos10.f64.rhoT(35, 10, 1000).toPrecision(10)); // prints: 1031.305621
// Uncertain call: the same function, with a record for each measured input.
const r = teos10.f64.rhoT({ value: 35, stdDev: 0.01 }, { value: 10, stdDev: 0.02 }, 1000);
console.log(r.value.toPrecision(10), r.stdDev.toPrecision(4)); // prints: 1031.305621 0.008586
console.log(r.gradient.map(g => g.toPrecision(4)).join(" ")); // prints: 0.7703 -0.1895 0.004434
```

The inputs count as independent. If two inputs are not independent, use the gradient `g` (the partial derivatives of the result, one for each input in the order of the plain function) and the correlation `r` of the two inputs: the variance of the result is the sum over i and j of `g[i] * g[j] * u[i] * u[j] * r[i][j]`, with `u` the standard deviations. For two inputs with a correlation of 0.5:

```js
const g = r.gradient;
const variance = (g[0] * 0.01) ** 2 + (g[1] * 0.02) ** 2 + 2 * 0.5 * g[0] * 0.01 * g[1] * 0.02;
console.log(Math.sqrt(variance).toPrecision(4)); // prints: 0.006672
```

The result has these fields:

- `value`: the same number, with the same bits, as the plain call.
- `stdDev`: the standard deviation of the result.
- `gradient`: the partial derivatives of the result.
- `warnings`: a list. The text `near_limit: sa` means that the value plus or minus 2 standard deviations of the input `sa` leaves its range. The result is complete and the function also calls `console.warn`. A value outside the range throws an error, as in the plain call.
- `unavailable`: maps an output name to the reason when that output has no standard deviation. That output is `null` and the other outputs are normal. If no output is left, the call throws `Teos10Error` with the kind `std_dev_unavailable`.

A function with several results (for example `ctFirstDerivatives`) gives lists in `value`, `stdDev` and `gradient`, one entry for each result. A `stdDev` that is negative, infinite or NaN throws `Teos10Error` with the field `stdDev`. An `Uncertain` object of another library throws an error, because its correlations would be lost: pass records. In TypeScript the plain signature of each function comes first and the signature with records follows.

## Rules

- One module instance is for one thread. Create a separate instance for each worker.
  The module has no imports.
- The `f32` object rounds each float input to f32 and returns f32 values represented
  exactly as JavaScript numbers. Use `f64` for double precision.
- Units follow [the C API](c-api.md#names-arguments-and-units): Absolute and Reference
  Salinity and salinity anomalies are in g/kg; Practical Salinity is dimensionless.
  Temperatures are in degrees C (ITS-90); sea pressure is in dbar (absolute pressure
  minus 10.1325 dbar). Density is in kg/m^3, specific energy in J/kg, sound speed in
  m/s, gravity in m/s^2, and buoyancy frequency squared in 1/s^2. Pressure derivatives
  are per Pa; the tables above give units for each result.
- The module covers the functions in its table in both precisions.
- A Rust panic traps as a `WebAssembly.RuntimeError`; a returned error status throws
  `Teos10Error` with the details described above.
- `wasm/js/` is the npm package `@ricemath/teos10` (`npm install @ricemath/teos10`).
  The workflow `.github/workflows/npm.yml` publishes it with npm trusted publishing
  (OIDC, no token secret) on a tag `npm-v*`. The package holds `teos10.js`,
  `teos10.d.ts`, `teos10.wasm`, `README.md`, `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
- A browser example page is not made yet.

## Tests and proof of equal bits

The gate step `WebAssembly: module builds; types check and fixture replay under Node,
same bits as the native build (f64 and f32)` builds the release module offline and
copies it to `target/wasm/ricemath_teos10_wasm.wasm`. It skips with a `SKIPPED:`
message if Node or the `wasm32-unknown-unknown` target is absent.

- `wasm/examples/fixture_results.rs` calls the native numbered API on every row
  of both fixture files and checks each success or expected error kind and field.
- `wasm/tests/check-types.mjs` compares JavaScript exports and declarations,
  both precision objects and their interface members, and package metadata.
- `wasm/tests/package.mjs` (`node --test`, not in the gate; CI runs it after the gate)
  runs `wasm/build-npm.sh`, packs the package with `npm pack`, checks the tarball
  file list, installs it in a temporary folder, and compares `load()` and
  `load(bytes)` results with a recorded `rho_t` row.
- `wasm/tests/replay.mjs` requires no module imports and compares raw ABI status,
  result counts and bits, and error fields against the native results. It also
  checks named wrappers, neighbouring profile pairs, errors, and the core version.

The native output in `target/wasm/fixture_results.tsv` contains tab-separated
`R`, precision (`f64` or `f32`), function, row id (`file:line`), arguments,
status code, results, and detail field. Arguments and results use comma-separated
16-digit f64 hexadecimal bit patterns; errors have `-` results, and empty detail
fields use `-`. The final line is `END 8268`. There are 4134 rows per precision,
covering all 37 scalar fixture functions; profiles have separate wrapper checks.

Successful checks print:

```text
types check: 3 exports, 6 declarations, 44 members match
wasm replay: 8268 fixture rows with equal bits (f64 4134, f32 4134), 22 wrapper checks
```

## Example

[`wasm/js/example.mjs`](../wasm/js/example.mjs) repeats the scalar calls of
[the C example](c-api.md#example), then prints both N² values and midpoint
pressures of a three-level profile and the details of an invalid salinity.
All printed numeric results come from the module. Scalars and profile values
use 15 significant digits; the f32 density uses 7.
After the gate has copied the release module to `target/wasm/`, run:

```sh
node wasm/js/example.mjs target/wasm/ricemath_teos10_wasm.wasm
```

The gate compares its output with this captured block:

<!-- expected output of wasm/js/example.mjs -->
```text
sa_from_sp: 35.1650400000000
rho_t: 1031.43276276798
ct_from_t: 9.86901688173201
rho: 1031.43276276798
t_freezing: -2.68330617581412
n_squared: 0.00000753080773326336
rho_t_f32: 1031.432
n2[0]: 0.00000788249014850127
n2[1]: 0.00000754148876566537
pMid[0]: 250.000000000000
pMid[1]: 750.000000000000
error: code=257 kind=1 kindName=invalid_input position=0 field=sa
```
