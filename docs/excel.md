# Excel Office.js add-in

The add-in exposes the Rust thermodynamic functions as worksheet formulas in the
`TEOS10` namespace. It uses the WebAssembly module through the JavaScript wrapper.
Only double precision (`f64`) is exposed; worksheet functions do not select `f32`.

## Status

Nothing is published: no AppSource listing or npm package. The Office.js chain
includes the engine, 66 custom functions, generated metadata, shared runtime,
manifest, build tool, and Node tests. The separate [Excel XLL chain](excel-xll.md)
follows this chain and uses the C library instead of Office.js.

## Functions

Enter a formula such as `=TEOS10.RHO_T(35,10,1000)` in a cell. Names below are the
IDs in `excel/generated/functions.json`; the last column names the Rust function
re-exported by `ricemath_teos10`. Arguments appear in worksheet order.
Temperatures are degrees C (ITS-90); Conservative Temperature is marked CT.
Sea pressure is absolute pressure minus 10.1325 dbar. Pressure derivatives use Pa.
A range means a numeric worksheet range; the profile reads ranges row by row.
Finite means neither NaN nor infinity. Stated ranges are input checks, not a
claim of physical validity for all finite temperatures. See [the Rust API](../src/lib.rs)
and [the WebAssembly document](wasm.md) for the underlying interface.

| Excel name | Arguments: units and ranges | Result | Rust function |
|---|---|---|---|
| `TEOS10.ADIABATIC_LAPSE_RATE_ICE` | `t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | K/Pa. | `adiabatic_lapse_rate_ice` |
| `TEOS10.ALPHA` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`ct`: Conservative Temperature, degrees C, finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | 1/K. | `alpha` |
| `TEOS10.ALPHA_WRT_T` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | 1/K. | `alpha_wrt_t` |
| `TEOS10.ALPHA_WRT_T_ICE` | `t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | 1/K. | `alpha_wrt_t_ice` |
| `TEOS10.BETA` | `sa`: Absolute Salinity, g/kg, finite and greater than 0.<br>`ct`: Conservative Temperature, degrees C, finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | kg/g. | `beta` |
| `TEOS10.BETA_CONST_T` | `sa`: Absolute Salinity, g/kg, finite and greater than 0.<br>`t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | kg/g. | `beta_const_t` |
| `TEOS10.CHEM_POTENTIAL_RELATIVE_T` | `sa`: Absolute Salinity, g/kg, finite and greater than 0.<br>`t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | Relative chemical potential, J/g. | `chem_potential_relative_t` |
| `TEOS10.CHEM_POTENTIAL_WATER_ICE` | `t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | J/kg. | `chem_potential_water_ice` |
| `TEOS10.CHEM_POTENTIAL_WATER_T` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | Chemical potential, J/g. | `chem_potential_water_t` |
| `TEOS10.CP_ICE` | `t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | J/(kg K). | `cp_ice` |
| `TEOS10.CP_T` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | J/(kg K). | `cp_t` |
| `TEOS10.CT_FIRST_DERIVATIVES` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`pt`: Potential temperature at sea pressure zero, degrees C (ITS-90), finite. | One row: CT_SA in K/(g/kg), CT_pt in K/K. | `ct_first_derivatives` |
| `TEOS10.CT_FIRST_DERIVATIVES_WRT_T` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | One row: CT_SA per g/kg, CT_t per K, CT_p per Pa. | `ct_first_derivatives_wrt_t` |
| `TEOS10.CT_FREEZING` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`p`: Sea pressure, dbar, finite and at least 0. | degrees C. | `ct_freezing` |
| `TEOS10.CT_FROM_ENTHALPY` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`h`: Specific enthalpy, J/kg, finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | degrees C. | `ct_from_enthalpy` |
| `TEOS10.CT_FROM_ENTROPY` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`entropy`: Specific entropy, J/(kg K), finite. | degrees C. | `ct_from_entropy` |
| `TEOS10.CT_FROM_PT` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`pt`: Potential temperature at sea pressure zero, degrees C (ITS-90), finite. | degrees C. | `ct_from_pt` |
| `TEOS10.CT_FROM_T` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | degrees C. | `ct_from_t` |
| `TEOS10.DILUTION_COEFFICIENT_T` | `sa`: Absolute Salinity, g/kg, finite and greater than 0.<br>`t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | Dilution coefficient, J/g. | `dilution_coefficient_t` |
| `TEOS10.ENTHALPY_ICE` | `t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | J/kg. | `enthalpy_ice` |
| `TEOS10.ENTHALPY_T` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | J/kg. | `enthalpy_t` |
| `TEOS10.ENTROPY_FROM_CT` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`ct`: Conservative Temperature, degrees C, finite. | J/(kg K). | `entropy_from_ct` |
| `TEOS10.ENTROPY_FROM_PT` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`pt`: Potential temperature at sea pressure zero, degrees C (ITS-90), finite. | J/(kg K). | `entropy_from_pt` |
| `TEOS10.ENTROPY_ICE` | `t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | J/(kg K). | `entropy_ice` |
| `TEOS10.ENTROPY_T` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | J/(kg K). | `entropy_t` |
| `TEOS10.GIBBS` | `ns`: Salinity order, integer 0 to 2; ns + nt + np at most 2.<br>`nt`: Temperature order, integer 0 to 2.<br>`np`: Pressure order, integer 0 to 2.<br>`sa`: Absolute Salinity, g/kg, finite and at least 0; positive when ns is positive.<br>`t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | J/kg / ((g/kg)^ns K^nt Pa^np). | `gibbs` |
| `TEOS10.GIBBS_ICE` | `nt`: Temperature order, integer 0 to 2; nt + np at most 2.<br>`np`: Pressure order, integer 0 to 2.<br>`t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | J/kg / (K^nt Pa^np). | `gibbs_ice` |
| `TEOS10.HELMHOLTZ_ENERGY_ICE` | `t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | J/kg. | `helmholtz_energy_ice` |
| `TEOS10.INTERNAL_ENERGY_ICE` | `t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | J/kg. | `internal_energy_ice` |
| `TEOS10.INTERNAL_ENERGY_T` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | J/kg. | `internal_energy_t` |
| `TEOS10.KAPPA_CONST_T` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | 1/Pa. | `kappa_const_t` |
| `TEOS10.KAPPA_ICE` | `t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | 1/Pa. | `kappa_ice` |
| `TEOS10.KAPPA_T` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | 1/Pa. | `kappa_t` |
| `TEOS10.KAPPA_T_ICE` | `t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | 1/Pa. | `kappa_t_ice` |
| `TEOS10.N_SQUARED` | `sa1`: First Absolute Salinity, g/kg, finite and greater than 0.<br>`ct1`: First Conservative Temperature, degrees C, finite.<br>`p1`: First sea pressure, dbar, finite and at least 0.<br>`sa2`: Second Absolute Salinity, g/kg, finite and greater than 0.<br>`ct2`: Second Conservative Temperature, degrees C, finite.<br>`p2`: Second sea pressure, dbar, finite and greater than p1.<br>`grav`: Gravity, m/s^2, finite and greater than 0. | 1/s^2. | `n_squared` |
| `TEOS10.N_SQUARED_PROFILE` | `sa`: Absolute Salinity range, g/kg, finite and greater than 0; at least two bottles.<br>`ct`: Conservative Temperature range, degrees C, finite; same length as sa.<br>`p`: Sea pressure range, dbar, finite, nonnegative and strictly increasing; same length as sa.<br>`grav`: Gravity, m/s^2, finite and greater than 0. | Rows in bottle order with fields n2 (1/s^2), p_mid (dbar); ranges read row by row. | `n_squared_profile` |
| `TEOS10.POT_ENTHALPY_FROM_PT` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`pt`: Potential temperature at sea pressure zero, degrees C (ITS-90), finite. | J/kg. | `pot_enthalpy_from_pt` |
| `TEOS10.PRESSURE_COEFFICIENT_ICE` | `t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | Pa/K. | `pressure_coefficient_ice` |
| `TEOS10.PT_FIRST_DERIVATIVES` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`ct`: Conservative Temperature, degrees C, finite. | One row: pt_SA in K/(g/kg), pt_CT in K/K. | `pt_first_derivatives` |
| `TEOS10.PT_FROM_CT` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`ct`: Conservative Temperature, degrees C, finite. | degrees C (ITS-90). | `pt_from_ct` |
| `TEOS10.PT_FROM_ENTROPY` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`entropy`: Specific entropy, J/(kg K), finite. | degrees C (ITS-90). | `pt_from_entropy` |
| `TEOS10.PT_FROM_T` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0.<br>`p_ref`: Reference sea pressure, dbar, finite and at least 0. | degrees C (ITS-90). | `pt_from_t` |
| `TEOS10.PT_FROM_T_ICE` | `t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0.<br>`p_ref`: Reference sea pressure, dbar, finite and at least 0. | degrees C (ITS-90). | `pt_from_t_ice` |
| `TEOS10.PT0_FROM_T` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | degrees C (ITS-90). | `pt0_from_t` |
| `TEOS10.PT0_FROM_T_ICE` | `t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | degrees C (ITS-90). | `pt0_from_t_ice` |
| `TEOS10.RHO` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`ct`: Conservative Temperature, degrees C, finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | kg/m^3. | `rho` |
| `TEOS10.RHO_ICE` | `t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | kg/m^3. | `rho_ice` |
| `TEOS10.RHO_T` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | kg/m^3. | `rho_t` |
| `TEOS10.SA_FROM_SP` | `sp`: Practical Salinity, dimensionless, finite and at least 0.<br>`delta_sa`: Absolute Salinity Anomaly, g/kg, finite. | g/kg. | `sa_from_sp` |
| `TEOS10.SIGMA0` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`ct`: Conservative Temperature, degrees C, finite. | kg/m^3. | `sigma0` |
| `TEOS10.SIGMA1` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`ct`: Conservative Temperature, degrees C, finite. | kg/m^3. | `sigma1` |
| `TEOS10.SIGMA2` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`ct`: Conservative Temperature, degrees C, finite. | kg/m^3. | `sigma2` |
| `TEOS10.SIGMA3` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`ct`: Conservative Temperature, degrees C, finite. | kg/m^3. | `sigma3` |
| `TEOS10.SIGMA4` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`ct`: Conservative Temperature, degrees C, finite. | kg/m^3. | `sigma4` |
| `TEOS10.SOUND_SPEED` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`ct`: Conservative Temperature, degrees C, finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | m/s. | `sound_speed` |
| `TEOS10.SOUND_SPEED_ICE` | `t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | m/s. | `sound_speed_ice` |
| `TEOS10.SOUND_SPEED_T` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | m/s. | `sound_speed_t` |
| `TEOS10.SP_FROM_SA` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`delta_sa`: Absolute Salinity Anomaly, g/kg, finite. | dimensionless. | `sp_from_sa` |
| `TEOS10.SP_FROM_SR` | `sr`: Reference Salinity, g/kg, finite and at least 0. | dimensionless. | `sp_from_sr` |
| `TEOS10.SPECVOL` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`ct`: Conservative Temperature, degrees C, finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | m^3/kg. | `specvol` |
| `TEOS10.SPECVOL_ICE` | `t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | m^3/kg. | `specvol_ice` |
| `TEOS10.SPECVOL_T` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`t`: In-situ temperature, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | m^3/kg. | `specvol_t` |
| `TEOS10.SR_FROM_SP` | `sp`: Practical Salinity, dimensionless, finite and at least 0. | g/kg. | `sr_from_sp` |
| `TEOS10.T_FREEZING` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`p`: Sea pressure, dbar, finite and at least 0. | degrees C (ITS-90). | `t_freezing` |
| `TEOS10.T_FROM_CT` | `sa`: Absolute Salinity, g/kg, finite and at least 0.<br>`ct`: Conservative Temperature, degrees C, finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | degrees C (ITS-90). | `t_from_ct` |
| `TEOS10.T_FROM_PT0_ICE` | `pt0`: Potential temperature at zero sea pressure, degrees C (ITS-90), finite.<br>`p`: Sea pressure, dbar, finite and at least 0. | degrees C (ITS-90). | `t_from_pt0_ice` |

The three first-derivative functions spill one row in the order shown above.
`N_SQUARED_PROFILE` spills one row per neighbouring pair, with columns N² and
midpoint pressure (dbar). Its three ranges must have equal lengths and at least
two bottles. Leave destination cells empty so Excel can spill the result.

## Errors

| Condition | Cell | Hover message |
|---|---|---|
| Invalid input (`invalid_input`), including a malformed derivative order | `#NUM!` | Original wrapper message with field and reason when available |
| No defined value (`no_value`) | `#NUM!` | Original wrapper message |
| No convergence (`no_convergence`) | `#VALUE!` | Original wrapper message |
| Wrapper `bad_call`, including unequal profile lengths | `#VALUE!` | Original wrapper message |
| Other returned `Teos10Error` kinds | `#VALUE!` | Original wrapper message |

The runtime creates `CustomFunctions.Error` with the mapped Excel code and the
original message. Select the error cell and inspect its error details/hover
message for the failing field and reason. A wrapper message normally has the
form `kindName (code N): field: reason`; missing field/reason parts are omitted.
The local derivative-order check reports `INVALID_INPUT` and names the order.
`#N/A` is supported by the runtime error factory but no current returned error
kind maps to it. Unexpected JavaScript errors and WebAssembly traps are rethrown;
they do not pass through the returned-error mapping above.

## How it works

`excel/src/functions.html` is the shared runtime page. It loads Office.js and
`register.js`. After `Office.onReady`, registration fetches the compiled module,
calls `setEngine`, installs the Office error factory, and associates every ID
with its exported function. No Excel host is required for the Node tests.

The JSDoc in `excel/src/functions.ts` defines descriptions, parameters, and result
shapes. `excel/tools/addin.mjs` generates `excel/generated/functions.json` from
that JSDoc. The manifest selects namespace `TEOS10` and points to the page,
registration script, and metadata. The build compiles erasable TypeScript and
copies the manifest, metadata, page, wrapper, and existing compiled module.
The output directory must be served as its root, preserving its subdirectories.

The Rust bits live in `wasm/`, which calls the thermodynamic core in `src/`.
The module uses a plain C ABI, with no wasm-bindgen, wasm-pack, or npm runtime
dependency. Worksheet wrappers call the `f64` interface in `wasm/js/teos10.js`.
One instance serves one thread; a separate worker needs its own instance.

## Build and sideload

Owner steps (not run by the gate):

1. Install the `wasm32-unknown-unknown` Rust target once with
   `rustup target add wasm32-unknown-unknown`. Install the host JavaScript tools
   below. Build and copy the module from the repository root:

   ```sh
   cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-teos10-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_teos10_wasm.wasm target/wasm/ricemath_teos10_wasm.wasm
   export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
   node excel/tools/addin.mjs build target/excel/dist
   ```

2. Serve `target/excel/dist` over HTTPS on `localhost:3000` with a development
   certificate trusted by the browser and Excel. Use an owner-provided HTTPS
   server; the build does not start one. Confirm the server serves `.wasm` as
   `application/wasm` and preserves paths such as `/excel/src/functions.html`.
   The `https://localhost:3000/...` URLs in `excel/manifest.xml` are development
   placeholders, not a hosted service or production deployment.
3. In Excel, choose **Insert > Add-ins > Upload My Add-in**, select
   `target/excel/dist/manifest.xml`, and load the add-in. Availability of that
   upload command depends on the Excel host and the owner's sideload policy.
   Enter `=TEOS10.SA_FROM_SP(35,0)` to check registration.
4. The online `office-addin-manifest validate target/excel/dist/manifest.xml`
   is an owner check using separately installed Office tooling. It can use the
   network; the gate performs only the local manifest check. This check and
   sideloading do not publish anything.

The build prints `SKIPPED: wasm module is not built; add-in module copy` if the
module is absent. A build with that message cannot calculate in Excel until the
module has been built, copied, and the add-in rebuilt.

## Lint and tests

Install the host tools outside the repository (owner step; never in the gate):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select another host tools prefix. Node 22 with
`--experimental-strip-types` runs the erasable TypeScript without a bundle.
From the repository root, `nice -n 10 tools/gate.sh` runs these Excel steps:

1. `node excel/tools/addin.mjs functions-json --check`: metadata equals JSDoc.
2. `tsc -p excel/tsconfig.json --noEmit`, followed by strict type checking of
   every `excel/tests/*.test.ts`, with Node types and erasable syntax enabled.
3. ESLint with `typescript-eslint` strict rules for `excel/src` and `excel/tests`,
   plus `prettier --config excel/package.json --check excel` for every add-in file.
4. `node excel/tools/addin.mjs check-manifest`: local XML, namespace, version,
   and resource checks; no online validation.
5. Every `excel/tests/*.test.ts` under `node:test` over the built module,
   including fixture replay, errors, derivatives, metadata, runtime registration,
   and this document's exact example output and source.
6. `node excel/tools/addin.mjs build target/excel/dist`: compilation and copies.

The gate first builds the wasm module and native fixture results in its earlier
WebAssembly steps. It sets `RICEMATH_TEOS10_WASM` and `RICEMATH_TEOS10_RESULTS`
for the Excel tests. To rerun just those tests after the gate has built them:

```sh
RICEMATH_TEOS10_WASM="$PWD/target/wasm/ricemath_teos10_wasm.wasm" RICEMATH_TEOS10_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
```

A lint exception must name its rule and give a reason, on the preceding line:
`// eslint-disable-next-line <rule> -- <reason>`. Do not suppress all lint rules.
The full gate succeeds only when its final line is `GATE GREEN`.

## Example

[`excel/examples/example.ts`](../excel/examples/example.ts) loads the module from
its first argument and calls `setEngine`. Five scalar formulas cover salinity,
density, Conservative Temperature, freezing, and ice. Numbers use 12 significant
digits. The last two rows show the error cell followed by its hover message.
Array constants use commas for columns and semicolons for rows; formula separators
can differ with the Excel locale. The unequal profile lengths deliberately give
`#VALUE!`.

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_teos10_wasm.wasm
```

`excel/tests/docs.test.ts` compares every output line and reports the document
line if it differs. It also requires the TypeScript block to equal the source.

<!-- expected output of excel/examples/example.ts -->
```text
Formula                                             | Cell value (hover message for errors)
=TEOS10.SA_FROM_SP(35,0)                            | 35.1650400000
=TEOS10.RHO_T(35,10,1000)                           | 1031.30562139
=TEOS10.CT_FROM_T(35,10,1000)                       | 9.87226395591
=TEOS10.T_FREEZING(35,1000)                         | -2.67387452186
=TEOS10.RHO_ICE(-10,1000)                           | 919.228505219
=TEOS10.RHO_T(-1,10,1000)                           | #NUM!: invalid_input (code 257): sa: must be finite and at least 0
=TEOS10.N_SQUARED_PROFILE({35},{10;9},{0;500},9.81) | #VALUE!: bad_call (code 100): profile needs three equal lists
```

```ts
//! Print worksheet formulas through the same double-precision functions as Excel.
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/teos10.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const modulePath = process.argv[2];
if (!modulePath) throw new Error("usage: example.ts <module.wasm>");
setEngine(await load(readFileSync(modulePath)));

function cell(formula: string, calculate: () => number | number[][]): void {
  let value: string;
  try {
    const result = calculate();
    if (typeof result !== "number") throw new Error("expected a scalar cell");
    value = result.toPrecision(12);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
    value = error.message;
  }
  console.log(`${formula.padEnd(51)} | ${value}`);
}

console.log(`${"Formula".padEnd(51)} | Cell value (hover message for errors)`);
cell("=TEOS10.SA_FROM_SP(35,0)", (): number => functions.sa_from_sp(35, 0));
cell("=TEOS10.RHO_T(35,10,1000)", (): number => functions.rho_t(35, 10, 1000));
cell("=TEOS10.CT_FROM_T(35,10,1000)", (): number => functions.ct_from_t(35, 10, 1000));
cell("=TEOS10.T_FREEZING(35,1000)", (): number => functions.t_freezing(35, 1000));
cell("=TEOS10.RHO_ICE(-10,1000)", (): number => functions.rho_ice(-10, 1000));
cell("=TEOS10.RHO_T(-1,10,1000)", (): number => functions.rho_t(-1, 10, 1000));
cell("=TEOS10.N_SQUARED_PROFILE({35},{10;9},{0;500},9.81)", (): number[][] =>
  functions.n_squared_profile([[35]], [[10], [9]], [[0], [500]], 9.81),
);
```
