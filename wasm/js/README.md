# @ricemath/teos10, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-teos10/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-teos10/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-teos10/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-teos10/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-teos10/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-teos10/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-teos10/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-teos10/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-teos10/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-teos10/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-teos10/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-teos10/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-teos10/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-teos10/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-teos10/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-teos10/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-teos10/blob/main/cobol/README.md)

ricemath-teos10 is a library for people who work with seawater. It turns a few measurements into useful numbers. You give it the salt content, the temperature and the depth of the water. It tells you, for example, how heavy the water is, how fast sound travels in it and at what temperature it freezes. This package gives you the library in JavaScript and TypeScript. It runs in Node and in a browser. It has type declarations for TypeScript and it has no dependencies.

Every number comes from the packaged `teos10.wasm` file. That file is built from the Rust crate `ricemath-teos10`. The JavaScript code only loads the file and converts the calls.

## Install

```sh
npm install @ricemath/teos10
```

- Use Node 22 or later, or a browser that runs WebAssembly (all current browsers do).
- The package works on every platform that runs Node 22 or a current browser. It has no native code.
- The package is an ES module only. It has no dependencies.
- Latest release: 0.1.1 (2026-12-11) on npm.

The import line is:

```js
import { load } from "@ricemath/teos10";
```

## Quick start

A program that gets a result, in Node:

```js
import { load } from "@ricemath/teos10";

const teos10 = await load();
const sa = teos10.f64.saFromSp(35, 0);
console.log(sa.toPrecision(15)); // prints: 35.1650400000000
console.log(teos10.f64.rhoT(sa, 10, 1000).toPrecision(15)); // prints: 1031.43276276798
console.log(teos10.f64.tFreezing(sa, 1000).toPrecision(15)); // prints: -2.68330617581412
```

The call `load()` with no argument reads the `teos10.wasm` file of the package.
The functions take Absolute Salinity in g/kg, temperature in degrees C and sea pressure in dbar.

A program that shows an error. Absolute Salinity cannot be below 0, so the call throws `Teos10Error`:

```js
import { load, Teos10Error } from "@ricemath/teos10";

const teos10 = await load();
try {
  teos10.f64.rhoT(-1, 10, 1000);
} catch (error) {
  if (!(error instanceof Teos10Error)) throw error;
  console.log(error.kindName, error.code, error.field); // prints: invalid_input 257 sa
  console.log(error.message); // prints: invalid_input (code 257): sa: must be finite and at least 0
}
```

The same package in a browser. The call `load()` with no argument finds `teos10.wasm` next to `teos10.js`.
A browser loads that file with `fetch`.
A bundler can move the file.
Then fetch the file yourself and pass the bytes, or pass a compiled `WebAssembly.Module`:

```js
import { load } from "@ricemath/teos10";

const bytes = await (await fetch("/assets/teos10.wasm")).arrayBuffer();
const teos10 = await load(bytes);
// Or: const teos10 = await load(await WebAssembly.compile(bytes));
```

**Bulk call.** `teos10.f64.bulk(name, ...columns)` runs one function for a whole column in one call; the loop is inside the module. Each column is a `Float64Array`. A column of length 1 is used for every row. It returns `{ values, status }`: a `Float64Array` and an `Int32Array`. A good row has status 0 and the bits of the plain call. A bad row has NaN and status 1 to 3. A wrong name, column count or length throws a `Teos10Error` of kind `BAD_CALL` (or 7, 8 or 9 from the table). The module ABI has `rm_teos10_wasm_bulk_args`, `rm_teos10_wasm_bulk_call`, `rm_teos10_wasm_bulk_inputs`, `rm_teos10_wasm_bulk_out_ptr` and `rm_teos10_wasm_bulk_status_ptr`. See [the bulk guide](https://github.com/ricemath/ricemath-teos10/blob/main/docs/guide/bulk-data.md).

**Statistics in the bulk call.** The last argument of `bulk` can be an options object: `teos10.f64.bulk(name, ...columns, { statistics: { limits: [35], histogram: { low, high, bins }, groups, groupCount, firstRow }, values })`. `statistics: true` asks for the summary only; `values: false` stores no result column. The module (the Rust core) calculates the statistics; no statistic is calculated in JavaScript. The result gets a `statistics` field: `count`, `failed`, `mean`, `m2`, `variance`, `min` and `max` (`{ row, value }` or `null`), `limits` (`limit`, `below`, `atOrAbove`), `histogram` (`low`, `high`, `below`, `above`, `counts`), `groups` and `nextRow` (use it as `firstRow` of the next chunk). A failed row is counted in `failed` and left out of the other statistics. `teos10.f64.mergeBulkStatistics(a, b)` joins two results of equal limits, edges and groups; a mismatch throws a `Teos10Error`. A call with no options object works as before. The module ABI adds `rm_teos10_wasm_stats_args`, `rm_teos10_wasm_bulk_call_stats`, `rm_teos10_wasm_stats_out_ptr`, `rm_teos10_wasm_stats_out_len`, `rm_teos10_wasm_stats_merge_args` and `rm_teos10_wasm_stats_merge`.

## Uncertainty

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-teos10/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side.

Plain calls do not change. A call with plain numbers gives the same number as before. This section is for people who measured their inputs and want to know how much the result can vary.

To add uncertainty, replace a number with a record `{ value, stdDev }`: the measured value and its standard deviation, in the unit of the value. A temperature has a standard deviation in kelvin, as a difference. Plain numbers and records can be mixed in one call, and a `stdDev` of 0 is an exact input. The plain call and the uncertain call side by side:

```js
import { load } from "@ricemath/teos10";

const teos10 = await load();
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

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
The objects `f64` and `f32` have the same members.
The `f64` object calculates in double precision.
The `f32` object rounds each float input to f32 and gives f32 results.
Each section below shows the call on `f64` and the same call on `f32`.
In the sections, `teos10` is the object that `load()` returns, as in the Quick start.

Index of the functions of the library (the name in the section header is the Rust name; the JavaScript name is in the Call line):

- [`chem_potential_relative_t`](#chem_potential_relative_t)
- [`chem_potential_water_t`](#chem_potential_water_t)
- [`dilution_coefficient_t`](#dilution_coefficient_t)
- [`ct_from_pt`](#ct_from_pt)
- [`ct_from_t`](#ct_from_t)
- [`pot_enthalpy_from_pt`](#pot_enthalpy_from_pt)
- [`pt_from_ct`](#pt_from_ct)
- [`t_from_ct`](#t_from_ct)
- [`alpha`](#alpha)
- [`beta`](#beta)
- [`rho`](#rho)
- [`sigma0`](#sigma0)
- [`sound_speed`](#sound_speed)
- [`specvol`](#specvol)
- [`alpha_wrt_t`](#alpha_wrt_t)
- [`beta_const_t`](#beta_const_t)
- [`kappa_const_t`](#kappa_const_t)
- [`kappa_t`](#kappa_t)
- [`rho_t`](#rho_t)
- [`sound_speed_t`](#sound_speed_t)
- [`specvol_t`](#specvol_t)
- [`cp_t`](#cp_t)
- [`enthalpy_t`](#enthalpy_t)
- [`entropy_t`](#entropy_t)
- [`internal_energy_t`](#internal_energy_t)
- [`ct_freezing`](#ct_freezing)
- [`t_freezing`](#t_freezing)
- [`gibbs`](#gibbs)
- [`gibbs_ice`](#gibbs_ice)
- [`rho_ice`](#rho_ice)
- [`pt_from_t`](#pt_from_t)
- [`pt0_from_t`](#pt0_from_t)
- [`sa_from_sp`](#sa_from_sp)
- [`sp_from_sa`](#sp_from_sa)
- [`sp_from_sr`](#sp_from_sr)
- [`sr_from_sp`](#sr_from_sp)
- [`n_squared`](#n_squared)
- [`n_squared_profile`](#n_squared_profile)

Other members of `f64` and `f32` follow the sections of the functions: see [Other members](#other-members).

### `chem_potential_relative_t`

**In plain words:** Tells you the chemical potential of the salt relative to the water.

- **Call:** `teos10.f64.chemPotentialRelativeT(sa, t, p)`. The JavaScript name is `chemPotentialRelativeT`. Use `teos10.f32.chemPotentialRelativeT` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, more than 0. |
  | `t` | number | °C | In-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. Relative chemical potential in J/g.
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa` is 0 or below, or `p` is below 0; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.chemPotentialRelativeT` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.chemPotentialRelativeT(35.16504, 10, 1000));
  console.log(teos10.f32.chemPotentialRelativeT(35.16504, 10, 1000));
  ```

  ```text
  60.710439773299576
  60.710426330566406
  ```

- **Method:** It takes the salinity derivative of the Gibbs function.

### `chem_potential_water_t`

**In plain words:** Tells you the chemical potential of the water itself in seawater.

- **Call:** `teos10.f64.chemPotentialWaterT(sa, t, p)`. The JavaScript name is `chemPotentialWaterT`. Use `teos10.f32.chemPotentialWaterT` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | number | °C | In-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. Chemical potential in J/g.
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.chemPotentialWaterT` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.chemPotentialWaterT(35.16504, 10, 1000));
  console.log(teos10.f32.chemPotentialWaterT(35.16504, 10, 1000));
  ```

  ```text
  6.8603006104319
  6.8603057861328125
  ```

- **Method:** It combines the Gibbs function with its salinity derivative.

### `dilution_coefficient_t`

**In plain words:** Tells you how the chemical potential of the water changes when you add salt.

- **Call:** `teos10.f64.dilutionCoefficientT(sa, t, p)`. The JavaScript name is `dilutionCoefficientT`. Use `teos10.f32.dilutionCoefficientT` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, more than 0. |
  | `t` | number | °C | In-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. Dilution coefficient in J/g.
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa` is 0 or below, or `p` is below 0; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.dilutionCoefficientT` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.dilutionCoefficientT(35.16504, 10, 1000));
  console.log(teos10.f32.dilutionCoefficientT(35.16504, 10, 1000));
  ```

  ```text
  73.76593116866124
  73.76593017578125
  ```

- **Method:** It combines the second salinity derivative of the Gibbs function with the salinity.

### `ct_from_pt`

**In plain words:** Changes potential temperature into Conservative Temperature. Use Conservative Temperature when you track heat in the ocean.

- **Call:** `teos10.f64.ctFromPt(sa, pt)`. The JavaScript name is `ctFromPt`. Use `teos10.f32.ctFromPt` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `pt` | number | °C | Potential temperature in degrees C. | Any finite number. |

- **Result:** A number. Conservative Temperature in degrees C.
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa` is below 0; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.ctFromPt` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.ctFromPt(35.16504, 10));
  console.log(teos10.f32.ctFromPt(35.16504, 10));
  ```

  ```text
  9.98981172717731
  9.989809036254883
  ```

- **Method:** It divides the potential enthalpy by a fixed heat capacity.

### `ct_from_t`

**In plain words:** Changes the temperature that you measure into Conservative Temperature.

- **Call:** `teos10.f64.ctFromT(sa, t, p)`. The JavaScript name is `ctFromT`. Use `teos10.f32.ctFromT` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | number | °C | In-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. Conservative Temperature in degrees C.
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.ctFromT` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.ctFromT(35.16504, 10, 1000));
  console.log(teos10.f32.ctFromT(35.16504, 10, 1000));
  ```

  ```text
  9.86901688173201
  9.869013786315918
  ```

- **Method:** It finds the potential temperature first, then converts it.

### `pot_enthalpy_from_pt`

**In plain words:** Tells you the heat content of water at the sea surface, from its potential temperature. You need it as a step towards Conservative Temperature.

- **Call:** `teos10.f64.potEnthalpyFromPt(sa, pt)`. The JavaScript name is `potEnthalpyFromPt`. Use `teos10.f32.potEnthalpyFromPt` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `pt` | number | °C | Potential temperature in degrees C. | Any finite number. |

- **Result:** A number. Potential enthalpy in J/kg.
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa` is below 0; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.potEnthalpyFromPt` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.potEnthalpyFromPt(35.16504, 10));
  console.log(teos10.f32.potEnthalpyFromPt(35.16504, 10));
  ```

  ```text
  39878.00933137701
  39878
  ```

- **Method:** It evaluates the Gibbs function and its temperature derivative at pressure 0.

### `pt_from_ct`

**In plain words:** Changes Conservative Temperature into potential temperature.

- **Call:** `teos10.f64.ptFromCt(sa, ct)`. The JavaScript name is `ptFromCt`. Use `teos10.f32.ptFromCt` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `ct` | number | °C | Conservative Temperature in degrees C. | Any finite number. |

- **Result:** A number. Potential temperature in degrees C.
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.ptFromCt` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.ptFromCt(35.16504, 10));
  console.log(teos10.f32.ptFromCt(35.16504, 10));
  ```

  ```text
  10.010192889523148
  10.010194778442383
  ```

- **Method:** It solves the `ct_from_pt` relation for the potential temperature with a Newton search.

### `t_from_ct`

**In plain words:** Changes Conservative Temperature back into the temperature that a thermometer reads at a given depth.

- **Call:** `teos10.f64.tFromCt(sa, ct, p)`. The JavaScript name is `tFromCt`. Use `teos10.f32.tFromCt` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `ct` | number | °C | Conservative Temperature in degrees C. | Any finite number. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. In-situ temperature in degrees C.
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.tFromCt` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.tFromCt(35.16504, 10, 1000));
  console.log(teos10.f32.tFromCt(35.16504, 10, 1000));
  ```

  ```text
  10.131971845233046
  10.131974220275879
  ```

- **Method:** It finds the potential temperature first, then moves it to the pressure `p` with a Newton search.

### `alpha`

**In plain words:** Tells you how much the water expands when its Conservative Temperature rises.

- **Call:** `teos10.f64.alpha(sa, ct, p)`. The JavaScript name is `alpha`. Use `teos10.f32.alpha` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `ct` | number | °C | Conservative Temperature in degrees C. | Any finite number. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. Thermal expansion coefficient in 1/K.
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.alpha` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.alpha(35.16504, 10, 1000));
  console.log(teos10.f32.alpha(35.16504, 10, 1000));
  ```

  ```text
  0.0001866868941323712
  0.0001866869133664295
  ```

- **Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### `beta`

**In plain words:** Tells you how much the water shrinks when you add salt and keep Conservative Temperature constant.

- **Call:** `teos10.f64.beta(sa, ct, p)`. The JavaScript name is `beta`. Use `teos10.f32.beta` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, more than 0. |
  | `ct` | number | °C | Conservative Temperature in degrees C. | Any finite number. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. Haline contraction coefficient in kg/g.
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa` is 0 or below, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.beta` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.beta(35.16504, 10, 1000));
  console.log(teos10.f32.beta(35.16504, 10, 1000));
  ```

  ```text
  0.0007429592790469064
  0.0007429590914398432
  ```

- **Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### `rho`

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

- **Call:** `teos10.f64.rho(sa, ct, p)`. The JavaScript name is `rho`. Use `teos10.f32.rho` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `ct` | number | °C | Conservative Temperature in degrees C. | Any finite number. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. Density in kg/m^3.
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.rho` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.rho(35.16504, 10, 1000));
  console.log(teos10.f32.rho(35.16504, 10, 1000));
  ```

  ```text
  1031.4076236406017
  1031.4075927734375
  ```

- **Method:** It converts to in-situ temperature, then takes 1 divided by the first pressure derivative of the Gibbs function.

### `sigma0`

**In plain words:** Tells you the density that the water would have at the surface, minus 1000 kg/m^3. Oceanographers use it to see which water floats on which.

- **Call:** `teos10.f64.sigma0(sa, ct)`. The JavaScript name is `sigma0`. Use `teos10.f32.sigma0` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `ct` | number | °C | Conservative Temperature in degrees C. | Any finite number. |

- **Result:** A number. Potential density anomaly in kg/m^3.
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, or `sa` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.sigma0` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.sigma0(35.16504, 10));
  console.log(teos10.f32.sigma0(35.16504, 10));
  ```

  ```text
  26.952365847046394
  26.952392578125
  ```

- **Method:** It calls `rho` at pressure 0 and subtracts 1000.

### `sound_speed`

**In plain words:** Tells you how fast sound travels in the water.

- **Call:** `teos10.f64.soundSpeed(sa, ct, p)`. The JavaScript name is `soundSpeed`. Use `teos10.f32.soundSpeed` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `ct` | number | °C | Conservative Temperature in degrees C. | Any finite number. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. Sound speed in m/s.
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.soundSpeed` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.soundSpeed(35.16504, 10, 1000));
  console.log(teos10.f32.soundSpeed(35.16504, 10, 1000));
  ```

  ```text
  1506.6111644389314
  1506.611083984375
  ```

- **Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### `specvol`

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills.

- **Call:** `teos10.f64.specvol(sa, ct, p)`. The JavaScript name is `specvol`. Use `teos10.f32.specvol` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `ct` | number | °C | Conservative Temperature in degrees C. | Any finite number. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. Specific volume in m^3/kg.
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.specvol` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.specvol(35.16504, 10, 1000));
  console.log(teos10.f32.specvol(35.16504, 10, 1000));
  ```

  ```text
  0.0009695487769134952
  0.0009695487678982317
  ```

- **Method:** It converts to in-situ temperature, then takes the first pressure derivative of the Gibbs function.

### `alpha_wrt_t`

**In plain words:** Tells you how much the water expands when it gets warmer.

- **Call:** `teos10.f64.alphaWrtT(sa, t, p)`. The JavaScript name is `alphaWrtT`. Use `teos10.f32.alphaWrtT` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | number | °C | In-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. Thermal expansion coefficient in 1/K.
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.alphaWrtT` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.alphaWrtT(35.16504, 10, 1000));
  console.log(teos10.f32.alphaWrtT(35.16504, 10, 1000));
  ```

  ```text
  0.00018407979619036808
  0.0001840797340264544
  ```

- **Method:** It divides a mixed temperature and pressure derivative of the Gibbs function by the specific volume.

### `beta_const_t`

**In plain words:** Tells you how much the water shrinks when you add salt.

- **Call:** `teos10.f64.betaConstT(sa, t, p)`. The JavaScript name is `betaConstT`. Use `teos10.f32.betaConstT` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | number | °C | In-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. Haline contraction coefficient in kg/g.
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.betaConstT` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.betaConstT(35.16504, 10, 1000));
  console.log(teos10.f32.betaConstT(35.16504, 10, 1000));
  ```

  ```text
  0.0007469101865234662
  0.0007469101110473275
  ```

- **Method:** It divides a mixed salinity and pressure derivative of the Gibbs function by the specific volume, with a minus sign.

### `kappa_const_t`

**In plain words:** Tells you how much the water shrinks when you squeeze it at a constant temperature.

- **Call:** `teos10.f64.kappaConstT(sa, t, p)`. The JavaScript name is `kappaConstT`. Use `teos10.f32.kappaConstT` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | number | °C | In-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. Isothermal compressibility in 1/Pa.
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.kappaConstT` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.kappaConstT(35.16504, 10, 1000));
  console.log(teos10.f32.kappaConstT(35.16504, 10, 1000));
  ```

  ```text
  4.2974311993514987e-10
  4.297429911925832e-10
  ```

- **Method:** It divides the second pressure derivative of the Gibbs function by the specific volume, with a minus sign.

### `kappa_t`

**In plain words:** Tells you how much the water shrinks when you squeeze it fast, so that no heat flows in or out.

- **Call:** `teos10.f64.kappaT(sa, t, p)`. The JavaScript name is `kappaT`. Use `teos10.f32.kappaT` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | number | °C | In-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. Isentropic compressibility in 1/Pa.
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.kappaT` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.kappaT(35.16504, 10, 1000));
  console.log(teos10.f32.kappaT(35.16504, 10, 1000));
  ```

  ```text
  4.273961964592967e-10
  4.2739603522967684e-10
  ```

- **Method:** It combines three second derivatives of the Gibbs function.

### `rho_t`

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

- **Call:** `teos10.f64.rhoT(sa, t, p)`. The JavaScript name is `rhoT`. Use `teos10.f32.rhoT` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | number | °C | In-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. Density in kg/m^3.
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.rhoT` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.rhoT(35.16504, 10, 1000));
  console.log(teos10.f32.rhoT(35.16504, 10, 1000));
  ```

  ```text
  1031.4327627679818
  1031.4324951171875
  ```

- **Method:** It takes 1 divided by the first pressure derivative of the Gibbs function.

### `sound_speed_t`

**In plain words:** Tells you how fast sound travels in the water. You need it for sonar and for acoustic work.

- **Call:** `teos10.f64.soundSpeedT(sa, t, p)`. The JavaScript name is `soundSpeedT`. Use `teos10.f32.soundSpeedT` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | number | °C | In-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. Sound speed in m/s.
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.soundSpeedT` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.soundSpeedT(35.16504, 10, 1000));
  console.log(teos10.f32.soundSpeedT(35.16504, 10, 1000));
  ```

  ```text
  1506.1360801508315
  1506.1365966796875
  ```

- **Method:** It combines the specific volume with three second derivatives of the Gibbs function.

### `specvol_t`

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills. It is the inverse of density.

- **Call:** `teos10.f64.specvolT(sa, t, p)`. The JavaScript name is `specvolT`. Use `teos10.f32.specvolT` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | number | °C | In-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. Specific volume in m^3/kg.
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.specvolT` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.specvolT(35.16504, 10, 1000));
  console.log(teos10.f32.specvolT(35.16504, 10, 1000));
  ```

  ```text
  0.0009695251460855016
  0.0009695253684185445
  ```

- **Method:** It takes the first pressure derivative of the Gibbs function.

### `cp_t`

**In plain words:** Tells you how much heat 1 kg of water takes in to warm up by 1 degree at a constant pressure.

- **Call:** `teos10.f64.cpT(sa, t, p)`. The JavaScript name is `cpT`. Use `teos10.f32.cpT` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | number | °C | In-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. Isobaric heat capacity in J/(kg K).
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.cpT` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.cpT(35.16504, 10, 1000));
  console.log(teos10.f32.cpT(35.16504, 10, 1000));
  ```

  ```text
  3963.5921908156697
  3963.593017578125
  ```

- **Method:** It multiplies the second temperature derivative of the Gibbs function by the absolute temperature, with a minus sign.

### `enthalpy_t`

**In plain words:** Tells you the heat content of the water at its pressure.

- **Call:** `teos10.f64.enthalpyT(sa, t, p)`. The JavaScript name is `enthalpyT`. Use `teos10.f32.enthalpyT` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | number | °C | In-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. Specific enthalpy in J/kg.
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.enthalpyT` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.enthalpyT(35.16504, 10, 1000));
  console.log(teos10.f32.enthalpyT(35.16504, 10, 1000));
  ```

  ```text
  49111.99817993554
  49112
  ```

- **Method:** It subtracts the absolute temperature times the temperature derivative from the Gibbs function.

### `entropy_t`

**In plain words:** Tells you the entropy of the water. Entropy is a measure of the heat that the water cannot turn into work.

- **Call:** `teos10.f64.entropyT(sa, t, p)`. The JavaScript name is `entropyT`. Use `teos10.f32.entropyT` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | number | °C | In-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. Specific entropy in J/(kg K).
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.entropyT` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.entropyT(35.16504, 10, 1000));
  console.log(teos10.f32.entropyT(35.16504, 10, 1000));
  ```

  ```text
  141.68042566292766
  141.68038940429688
  ```

- **Method:** It takes the negative temperature derivative of the Gibbs function.

### `internal_energy_t`

**In plain words:** Tells you the energy that is stored inside the water, without the work of the pressure.

- **Call:** `teos10.f64.internalEnergyT(sa, t, p)`. The JavaScript name is `internalEnergyT`. Use `teos10.f32.internalEnergyT` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | number | °C | In-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. Specific internal energy in J/kg.
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.internalEnergyT` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.internalEnergyT(35.16504, 10, 1000));
  console.log(teos10.f32.internalEnergyT(35.16504, 10, 1000));
  ```

  ```text
  39318.50958365341
  39318.5078125
  ```

- **Method:** It subtracts the pressure term from the specific enthalpy.

### `ct_freezing`

**In plain words:** Tells you the freezing point of seawater as a Conservative Temperature.

- **Call:** `teos10.f64.ctFreezing(sa, p)`. The JavaScript name is `ctFreezing`. Use `teos10.f32.ctFreezing` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. Freezing Conservative Temperature in degrees C.
- **Errors:** The call throws `Teos10Error` when `sa` or `p` is not a finite number or is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.ctFreezing` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.ctFreezing(35.16504, 100));
  console.log(teos10.f32.ctFreezing(35.16504, 100));
  ```

  ```text
  -1.9932449654167557
  -1.9932447671890259
  ```

- **Method:** It finds the freezing temperature, then converts it to Conservative Temperature.

### `t_freezing`

**In plain words:** Tells you the temperature at which seawater starts to freeze. You need it to know if sea water is near ice.

- **Call:** `teos10.f64.tFreezing(sa, p)`. The JavaScript name is `tFreezing`. Use `teos10.f32.tFreezing` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. Freezing temperature in degrees C.
- **Errors:** The call throws `Teos10Error` when `sa` or `p` is not a finite number or is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.tFreezing` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.tFreezing(35.16504, 100));
  console.log(teos10.f32.tFreezing(35.16504, 100));
  ```

  ```text
  -1.9941001481295186
  -1.994099736213684
  ```

- **Method:** It finds the temperature at which the water and the ice have the same chemical potential, with a Newton search.

### `gibbs`

**In plain words:** Gives the Gibbs energy of seawater, or one of its rates of change. You need it when you want a property that has no function of its own.

- **Call:** `teos10.f64.gibbs(ns, nt, np, sa, t, p)`. The JavaScript name is `gibbs`. Use `teos10.f32.gibbs` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ns` | integer | none | How many times to take the rate of change with respect to salinity, temperature and pressure. | Whole numbers; `ns + nt + np` is at most 2. |
  | `nt` | integer | none | How many times to take the rate of change with respect to salinity, temperature and pressure. | Whole numbers; `ns + nt + np` is at most 2. |
  | `np` | integer | none | How many times to take the rate of change with respect to salinity, temperature and pressure. | Whole numbers; `ns + nt + np` is at most 2. |
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | number | °C | In-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. The Gibbs energy in J/kg, or the chosen rate of change.
- **Errors:** The call throws `Teos10Error` when `ns + nt + np` is more than 2; an input is not a finite number; `sa` or `p` is below 0; `sa` is 0 and `ns` is 1 or more; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.gibbs` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.gibbs(0, 0, 0, 35.16504, 10, 1000));
  console.log(teos10.f32.gibbs(0, 0, 0, 35.16504, 10, 1000));
  ```

  ```text
  8995.18565347757
  8995.1904296875
  ```

- **Method:** It sums the terms of the TEOS-10 Gibbs polynomial and takes the requested derivative.

### `gibbs_ice`

**In plain words:** Gives the Gibbs energy of ice, or one of its rates of change. You need it for a property of ice that has no function of its own.

- **Call:** `teos10.f64.gibbsIce(nt, np, t, p)`. The JavaScript name is `gibbsIce`. Use `teos10.f32.gibbsIce` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nt` | integer | none | How many times to take the rate of change with respect to temperature and pressure. | Whole numbers; `nt + np` is at most 2. |
  | `np` | integer | none | How many times to take the rate of change with respect to temperature and pressure. | Whole numbers; `nt + np` is at most 2. |
  | `t` | number | °C | Ice temperature in degrees C (ITS-90). | Any finite number. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. The Gibbs energy of ice in J/kg, or the chosen rate of change.
- **Errors:** The call throws `Teos10Error` when `nt + np` is more than 2; `t` is not a finite number; `p` is not finite or is below 0; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.gibbsIce` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.gibbsIce(0, 0, -10, 100));
  console.log(teos10.f32.gibbsIce(0, 0, -10, 100));
  ```

  ```text
  -11404.54532120179
  -11404.544921875
  ```

- **Method:** It evaluates the IAPWS-06 Gibbs polynomial of ice Ih and its derivatives.

### `rho_ice`

**In plain words:** Tells you the density of ice. You need it to know how much ice floats above the water.

- **Call:** `teos10.f64.rhoIce(t, p)`. The JavaScript name is `rhoIce`. Use `teos10.f32.rhoIce` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | number | °C | Ice temperature in degrees C (ITS-90). | Any finite number. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. Density in kg/m^3.
- **Errors:** The call throws `Teos10Error` when `t` is not a finite number; `p` is not finite or is below 0; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.rhoIce` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.rhoIce(-10, 100));
  console.log(teos10.f32.rhoIce(-10, 100));
  ```

  ```text
  918.2722692135465
  918.2722778320312
  ```

- **Method:** It takes 1 divided by the first pressure derivative of the Gibbs function of ice.

### `pt_from_t`

**In plain words:** Tells you what temperature a water parcel would have if you moved it, without heat exchange, to another pressure. You need it to compare water from different depths.

- **Call:** `teos10.f64.ptFromT(sa, t, p, pRef)`. The JavaScript name is `ptFromT`. Use `teos10.f32.ptFromT` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | number | °C | In-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |
  | `pRef` | number | dbar | Reference sea pressure in dbar. | Any finite number, 0 or more. |

- **Result:** A number. Potential temperature in degrees C.
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa` is below 0, or `p` is below 0, or `p_ref` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.ptFromT` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.ptFromT(35.16504, 10, 1000, 0));
  console.log(teos10.f32.ptFromT(35.16504, 10, 1000, 0));
  ```

  ```text
  9.879149284530211
  9.879148483276367
  ```

- **Method:** It keeps entropy constant and finds the temperature with a Newton search.

### `pt0_from_t`

**In plain words:** Tells you what temperature a water parcel would have at the sea surface. You need it to compare water from different depths.

- **Call:** `teos10.f64.pt0FromT(sa, t, p)`. The JavaScript name is `pt0FromT`. Use `teos10.f32.pt0FromT` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | number | °C | In-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | number | dbar | Sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A number. Potential temperature at sea pressure 0, in degrees C.
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.pt0FromT` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.pt0FromT(35.16504, 10, 1000));
  console.log(teos10.f32.pt0FromT(35.16504, 10, 1000));
  ```

  ```text
  9.879149284530211
  9.879148483276367
  ```

- **Method:** It calls `pt_from_t` with a reference pressure of 0.

### `sa_from_sp`

**In plain words:** Changes the salinity that an instrument reports into Absolute Salinity, when you know the local anomaly. Most other functions of this library need Absolute Salinity.

- **Call:** `teos10.f64.saFromSp(sp, deltaSa)`. The JavaScript name is `saFromSp`. Use `teos10.f32.saFromSp` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sp` | number | none | Practical Salinity. It has no unit. | Any finite number, 0 or more. |
  | `deltaSa` | number | g/kg | The Absolute Salinity Anomaly in g/kg. You supply it. | Any finite number. |

- **Result:** A number. Absolute Salinity in g/kg.
- **Errors:** The call throws `Teos10Error` when `sp` is not a finite number or is below 0; `delta_sa` is not a finite number; the result is below 0; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.saFromSp` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.saFromSp(35, 0));
  console.log(teos10.f32.saFromSp(35, 0));
  ```

  ```text
  35.16504
  35.1650390625
  ```

- **Method:** It multiplies Practical Salinity by a fixed factor and adds the anomaly.

### `sp_from_sa`

**In plain words:** Changes Absolute Salinity into the salinity that an instrument reports, when you know the local anomaly.

- **Call:** `teos10.f64.spFromSa(sa, deltaSa)`. The JavaScript name is `spFromSa`. Use `teos10.f32.spFromSa` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `deltaSa` | number | g/kg | The Absolute Salinity Anomaly in g/kg. You supply it. | Any finite number. |

- **Result:** A number. Practical Salinity, with no unit.
- **Errors:** The call throws `Teos10Error` when `sa` is not a finite number or is below 0; `delta_sa` is not a finite number; `sa - delta_sa` is below 0; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.spFromSa` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.spFromSa(35.16504, 0));
  console.log(teos10.f32.spFromSa(35.16504, 0));
  ```

  ```text
  35
  35
  ```

- **Method:** It subtracts the anomaly and divides by a fixed factor.

### `sp_from_sr`

**In plain words:** Changes Reference Salinity back into the salinity that an instrument reports.

- **Call:** `teos10.f64.spFromSr(sr)`. The JavaScript name is `spFromSr`. Use `teos10.f32.spFromSr` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sr` | number | g/kg | Reference Salinity in g/kg. | Any finite number, 0 or more. |

- **Result:** A number. Practical Salinity, with no unit.
- **Errors:** The call throws `Teos10Error` when `sr` is not a finite number or is below 0; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.spFromSr` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.spFromSr(35.16504));
  console.log(teos10.f32.spFromSr(35.16504));
  ```

  ```text
  35
  35
  ```

- **Method:** It divides Reference Salinity by a fixed factor.

### `sr_from_sp`

**In plain words:** Changes the salinity that an instrument reports into Reference Salinity, a value in g/kg.

- **Call:** `teos10.f64.srFromSp(sp)`. The JavaScript name is `srFromSp`. Use `teos10.f32.srFromSp` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sp` | number | none | Practical Salinity. It has no unit. | Any finite number, 0 or more. |

- **Result:** A number. Reference Salinity in g/kg.
- **Errors:** The call throws `Teos10Error` when `sp` is not a finite number or is below 0; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.srFromSp` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.srFromSp(35));
  console.log(teos10.f32.srFromSp(35));
  ```

  ```text
  35.16504
  35.1650390625
  ```

- **Method:** It multiplies Practical Salinity by a fixed factor.

### `n_squared`

**In plain words:** Tells you how stable the layering of the water is between two measurements. A positive number means stable layers.

- **Call:** `teos10.f64.nSquared(sa1, ct1, p1, sa2, ct2, p2, grav)`. The JavaScript name is `nSquared`. Use `teos10.f32.nSquared` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa1` | number | g/kg | Absolute Salinity in g/kg at the upper and the lower point. | Finite numbers, more than 0. |
  | `ct1` | number | °C | Conservative Temperature in degrees C at the two points. | Finite numbers. |
  | `p1` | number | dbar | Sea pressure in dbar at the two points. | `p1` is 0 or more, and `p2` is more than `p1`. |
  | `sa2` | number | g/kg | Absolute Salinity in g/kg at the upper and the lower point. | Finite numbers, more than 0. |
  | `ct2` | number | °C | Conservative Temperature in degrees C at the two points. | Finite numbers. |
  | `p2` | number | dbar | Sea pressure in dbar at the two points. | `p1` is 0 or more, and `p2` is more than `p1`. |
  | `grav` | number | m/s^2 | Gravity in m/s^2. | A finite number, more than 0. |

- **Result:** A number. The squared buoyancy frequency in 1/s^2.
- **Errors:** The call throws `Teos10Error` when an input is not a finite number, `sa1` or `sa2` is 0 or below, `p1` is below 0, `p2` is not more than `p1`, or `grav` is 0 or below; the internal search for a temperature does not settle; or the result is too large for the number type. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.nSquared` rounds each float input to f32 and gives an f32 value as a JavaScript number.
- **Example:**

  ```js
  console.log(teos10.f64.nSquared(35.1, 10, 100, 35.2, 9, 200, 9.8));
  console.log(teos10.f32.nSquared(35.1, 10, 100, 35.2, 9, 200, 9.8));
  ```

  ```text
  0.000023684917987961697
  0.00002368509376537986
  ```

- **Method:** It averages `alpha`, `beta` and density at the midpoint and multiplies by the changes of salinity and temperature.

### `n_squared_profile`

**In plain words:** Gives the stability for a whole column of measurements in one call. You need it for a full profile from a ship or a float.

- **Call:** `teos10.f64.nSquaredProfile(sa, ct, p, grav)`. The JavaScript name is `nSquaredProfile`. Use `teos10.f32.nSquaredProfile` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | array of numbers | g/kg | The Absolute Salinity values, from the first bottle to the last. | At least 2 values. The three lists have the same length. |
  | `ct` | array of numbers | °C | The Conservative Temperature values, from the first bottle to the last. | At least 2 values. The three lists have the same length. |
  | `p` | array of numbers | dbar | The sea pressure values, from the first bottle to the last. | At least 2 values. The three lists have the same length. |
  | `grav` | number | m/s^2 | Gravity in m/s^2. | A finite number, more than 0. |

- **Result:** An object `{ n2, pMid }`. The field `n2` is a `Float64Array` with the squared buoyancy frequency of each pair of neighbours, in 1/s^2. The field `pMid` is a `Float64Array` with the middle pressure of each pair, in dbar. Each array has one place less than the input lists.
- **Errors:** The call throws `Teos10Error` when a list is too short or the lists have different lengths; or one pair fails like `n_squared`. Read `error.field` and `error.reason`, and correct that input.
- **Single precision:** `teos10.f32.nSquaredProfile` rounds each float input to f32 and gives f32 values in its two arrays.
- **Example:**

  ```js
  const profile = teos10.f64.nSquaredProfile([35.1, 35.2, 35.3], [10, 9, 8], [100, 200, 300], 9.8);
  console.log(profile.n2, profile.pMid);
  ```

  ```text
  Float64Array(2) [ 0.000023684917987961697, 0.000022953083750907338 ] Float64Array(2) [ 150, 250 ]
  ```

- **Method:** It calls `n_squared` for each pair of neighbouring points.


### Other members

These members have no section of their own. Each one takes numbers in the units of the functions above.

| Member | One line |
|---|---|
| `call(name, args)` | Call a module function by its snake_case name with an array of numbers. Returns a `Float64Array`. |
| `sigma1`, `sigma2`, `sigma3`, `sigma4` | Potential density anomaly at 1000, 2000, 3000 and 4000 dbar, from `sa` and `ct`. |
| `entropyFromPt`, `ptFromEntropy`, `entropyFromCt`, `ctFromEntropy`, `ctFromEnthalpy` | Entropy and enthalpy conversions. |
| `ctFirstDerivatives`, `ctFirstDerivativesWrtT`, `ptFirstDerivatives` | First derivatives of conservative and potential temperature. They return an array of numbers. |
| `entropyIce`, `enthalpyIce`, `internalEnergyIce`, `cpIce`, `specvolIce`, `helmholtzEnergyIce`, `chemPotentialWaterIce` | Ice properties from `t` and `p`. |
| `alphaWrtTIce`, `kappaTIce`, `kappaIce`, `soundSpeedIce`, `adiabaticLapseRateIce`, `pressureCoefficientIce` | Ice expansion, compressibility, sound speed and related coefficients. |
| `ptFromTIce`, `pt0FromTIce`, `tFromPt0Ice` | Potential temperature of ice. |

## Errors

A nonzero status of the module throws `Teos10Error`. It extends `Error`.
Its fields are `name`, `code`, `kind`, `kindName`, `position`, `field` and `reason`.

- `code`: the status number of the module.
- `kind`: `code & 255`. It tells the type of the error.
- `kindName`: the name of the kind, as text.
- `position`: `(code >> 8) - 1`. It is the zero-based position of the bad argument, or -1.
- `field`: the name of the input that caused the error, or empty text.
- `reason`: the detail text, or empty text.

The object `KIND` names the kinds:

| Name | Value | When |
|---|---|---|
| `OK` | 0 | No error. |
| `INVALID_INPUT` | 1 | An input is not finite or is out of its limits. |
| `NO_VALUE` | 2 | The library cannot give a finite or defined value. |
| `NO_CONVERGENCE` | 3 | An internal search did not settle. |
| `NULL_POINTER` | 4 | An internal pointer was null. |
| `PANIC` | 5 | The Rust code panicked. |
| `UNKNOWN_ERROR` | 6 | The cause is not known to the module. |
| `BAD_CALL` | 100 | An unknown name, a wrong argument count or unequal profile lengths. The check runs before the calculation. |

A Rust panic traps as a `WebAssembly.RuntimeError`.

## Number types

Each scalar function has up to three number forms (the list in `docs/number-forms.tsv` decides which forms exist):

- **Plain (`f64`, for example `rhoT`):** takes double-precision JavaScript numbers and returns a double-precision number (or an array of numbers). Integers (for example `ns`, `nt` and `np` of `gibbs`) are JavaScript numbers with a whole value.
- **Single precision (`*F32`, for example `rhoTF32`, and the `f32` object):** rounds each real input to single precision (`Math.fround`) and returns a single-precision value as a JavaScript number. A value above the range of `f32` throws `Teos10Error`.
- **Exact integers and ratios (`*Ratio`, for example `rhoTRatio`):** takes a signed 64-bit `bigint` or `{ num, den }` with signed 64-bit `bigint` parts for each real input, also mixed in one call. Every TEOS-10 formula rounds each ratio input once to double precision and returns a `number` (or `number[]`). A `bigint` outside signed 64-bit integer range, an integer that double precision cannot hold exactly (such as `2n ** 53n + 1n`), or a denominator of `0n` throws `Teos10Error`.

One example of each form and its output:

```js
import { load } from "@ricemath/teos10";

const teos10 = await load();
console.log(teos10.f64.rhoT(35.16504, 10, 1000)); // prints: 1031.4327627679818
console.log(teos10.f64.rhoTF32(35.16504, 10, 1000)); // prints: 1031.4324951171875
console.log(teos10.f64.rhoTRatio({ num: 3516504n, den: 100000n }, 10n, 1000n)); // prints: 1031.4327627679818
```

Functions that do not have every form:

- `geoStrfDynHeightTrapz` and `geoStrfMontgomeryTrapz`: array inputs written in place; neither `*F32` nor `*Ratio` exists in `docs/number-forms.tsv`.
- `nSquaredProfile` and `turnerProfile`: array inputs; `nSquaredProfileF32` and `turnerProfileF32` exist, and no `*Ratio` form exists in `docs/number-forms.tsv`.
- `enthalpy`, `grav`, `internal_energy`, `kappa`, `sa_from_sp_batch`, `sp_from_sr_batch`, and `sr_from_sp_batch`: not in the WebAssembly module.

Other rules and units:

- The profile functions take arrays or typed arrays (`ArrayLike<number>`) and return `Float64Array` values.
- `call(name, args)` takes an array of numbers and returns a `Float64Array`.
- Absolute Salinity, Reference Salinity and salinity anomalies are in g/kg. Practical Salinity has no unit.
- Temperature is in degrees C (ITS-90).
- Sea pressure is in dbar. It is absolute pressure minus 10.1325 dbar.
- Density is in kg/m^3, specific energy in J/kg, sound speed in m/s, gravity in m/s^2 and buoyancy frequency squared in 1/s^2.
- Pressure derivatives are per Pa.

For TypeScript, `teos10.d.ts` and `number-forms.d.ts` declare `load`, `KIND`, `Teos10Error`, `Teos10`, `Functions`, `NumberForms`, `Ratio`, `ExactInput`, `Profile` and `TurnerProfile`.

## Accuracy

The results of the `f64` and `f32` objects have the same bits as the native build of the Rust crate. A test replays 4134 test rows for each float type through the module and compares each bit.
The Rust crate was compared with high-precision references (the Gibbs definitions in mpmath at 60 digits) and with the unmodified `gsw` Python package.
The [validation report](https://github.com/ricemath/ricemath-teos10/blob/main/docs/validation-report.json) covers 37 functions.
It gives the error in units of `eps x scale`, where `eps` is the rounding step of the float type and `scale` takes the rounding sensitivity of the function into account.
The largest error in the report is 2.553 of these units (`internal_energy_t`, double precision).
This is not a uniform relative error. The library does not promise accuracy for every state that it accepts.

## Release notes

- **Unreleased:** no change after the last release.
- **0.1.1 (2026-12-11):** first release of `@ricemath/teos10` on npm. It gives you the 38 functions of the library in JavaScript and TypeScript. The results have the same bits as the Rust library.

The full list of changes of all languages is in [CHANGELOG.md](https://github.com/ricemath/ricemath-teos10/blob/main/CHANGELOG.md).

## Help

If you find a fault or have a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-teos10/issues).

Not in this language: gibbs_u, gibbs_propagate, gibbs_ice_u, gibbs_ice_propagate.

## Technical notes

This section is for maintainers.

- The package has three layers: the Rust crate `ricemath-teos10` (all formulas), the WebAssembly module `ricemath-teos10-wasm` (a C-style numbered interface over the crate) and `teos10.js` (loads the module, converts the calls, throws `Teos10Error`). `teos10.js` has no formula.
- `wasm/build-npm.sh` builds the module and copies it as `teos10.wasm`. The file is not committed.
- Instantiation uses no imports. `load(source)` takes an `ArrayBuffer`, a typed array or a compiled `WebAssembly.Module`.
- The type declarations are written by hand. `wasm/tests/check-types.mjs` compares them with the exports.
- `wasm/tests/replay.mjs` replays all fixture rows (4134 for each float type) and compares status, result bits and error fields with the native results. `wasm/tests/package.mjs` packs and installs the package. `wasm/tests/readme.mjs` runs each example of this page and compares its output with the page.
- More detail: https://github.com/ricemath/ricemath-teos10/blob/main/docs/wasm.md

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
