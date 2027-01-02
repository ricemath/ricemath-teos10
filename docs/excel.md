# ricemath-teos10, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-teos10/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-teos10/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-teos10/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-teos10/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-teos10/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-teos10/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-teos10/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-teos10/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-teos10/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-teos10/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-teos10/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-teos10/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-teos10/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-teos10/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-teos10/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-teos10/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-teos10/blob/main/cobol/README.md)

ricemath-teos10 is a library for people who work with seawater. It turns a few measurements into useful numbers. You give it the salt content, the temperature and the depth of the water. It tells you, for example, how heavy the water is, how fast sound travels in it and at what temperature it freezes. Ocean scientists, ship designers and sonar engineers need these numbers. The numbers follow TEOS-10, the international standard for seawater. Example: you measure water at a depth of 1000 m with a salinity of 35 g/kg and a temperature of 10 degrees C. The library tells you that one cubic metre of it weighs about 1031 kg.

This page is for people who use the library from an Excel worksheet. You type a formula such as `=TEOS10.RHO_T(35,10,1000)` in a cell. The cell shows the result. The library gives the same results as the Rust library that it is built from.

## Install

Two add-ins give the same formulas. The names are the same: `TEOS10.<NAME>`. Load only one at a time.

- **Office add-in** (this page). It runs in Excel on the web, on Mac and on Windows. It needs its web files to be served over HTTPS.
- **XLL add-in** ([XLL page](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel-xll.md)). It runs in 64-bit Excel for Windows only. It needs no web server. It is not signed, so Windows can block it until you unblock it.

Which one to choose: use the XLL on a Windows desktop. Use the Office add-in in all other cases. The two add-ins do not offer the same list of formulas. The XLL has some formulas that the Office add-in has not, for example `TEOS10.GRAV` and `TEOS10.TURNER_ANGLE`. The Office add-in has the ice formulas, for example `TEOS10.CP_ICE`. The [XLL page](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel-xll.md) lists the XLL formulas.

Supported: Excel with Office add-in support (web, Mac, Windows) for the Office add-in. Neither add-in is in a package registry or a store. Build them from a checkout of the repository. There is no import line: after the add-in loads, the formulas work in every cell. To check, enter `=TEOS10.SA_FROM_SP(35,0)`. It must show `35.16504`.

Do these steps by hand on your computer:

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
   certificate trusted by the browser and Excel. Use an HTTPS server from the
   maker of this library; the build does not start one. Confirm the server serves `.wasm` as
   `application/wasm` and preserves paths such as `/excel/src/functions.html`.
   The `https://localhost:3000/...` URLs in `excel/manifest.xml` are development
   placeholders, not a hosted service or production deployment.
3. In Excel, choose **Insert > Add-ins > Upload My Add-in**, select
   `target/excel/dist/manifest.xml`, and load the add-in. Availability of that
   upload command depends on the Excel host and your organization’s sideload policy.
   Enter `=TEOS10.SA_FROM_SP(35,0)` to check registration.
4. The online `office-addin-manifest validate target/excel/dist/manifest.xml`
   is a check that you can run using separately installed Office tooling. It can use the
   network. This check and
   sideloading do not publish anything.

The build prints `SKIPPED: wasm module is not built; add-in module copy` if the
module is absent. A build with that message cannot calculate in Excel until the
module has been built, copied, and the add-in rebuilt.

## Quick start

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

## Functions

Type a formula such as `=TEOS10.RHO_T(35,10,1000)` in a cell. Arguments appear in worksheet order.
Temperatures are in degrees C (ITS-90). Conservative Temperature is marked CT.
Sea pressure is absolute pressure minus 10.1325 dbar. Pressure derivatives use Pa.
A range means a numeric worksheet range. The profile function reads ranges row by row.
Finite means neither NaN nor infinity. The stated ranges are input checks. They do not claim that every finite temperature is physically valid.

The three first-derivative functions spill one row. `N_SQUARED_PROFILE` spills one row for each pair of neighbouring bottles. Leave the destination cells empty so that Excel can spill the result.

| Formula | What it gives | Result unit |
|---|---|---|
| [`TEOS10.ADIABATIC_LAPSE_RATE_ICE`](#teos10adiabatic_lapse_rate_ice) | Adiabatic lapse rate of ice Ih. | K/Pa |
| [`TEOS10.ALPHA`](#teos10alpha) | Thermal expansion with respect to Conservative Temperature. | 1/K |
| [`TEOS10.ALPHA_ON_BETA`](#teos10alpha_on_beta) | Ratio of thermal expansion to saline contraction. | alpha/beta in (g/kg)/K |
| [`TEOS10.ALPHA_WRT_T`](#teos10alpha_wrt_t) | Thermal expansion with respect to in-situ temperature. | 1/K |
| [`TEOS10.ALPHA_WRT_T_ICE`](#teos10alpha_wrt_t_ice) | Thermal expansion of ice Ih. | 1/K |
| [`TEOS10.BETA`](#teos10beta) | Haline contraction at constant Conservative Temperature. | kg/g |
| [`TEOS10.BETA_CONST_T`](#teos10beta_const_t) | Haline contraction at constant in-situ temperature. | kg/g |
| [`TEOS10.CHEM_POTENTIAL_RELATIVE_T`](#teos10chem_potential_relative_t) | Relative chemical potential of seawater. | Relative chemical potential, J/g |
| [`TEOS10.CHEM_POTENTIAL_WATER_ICE`](#teos10chem_potential_water_ice) | Chemical potential of water in ice Ih. | J/kg |
| [`TEOS10.CHEM_POTENTIAL_WATER_T`](#teos10chem_potential_water_t) | Chemical potential of water in seawater. | Chemical potential, J/g |
| [`TEOS10.CORIOLIS`](#teos10coriolis) | Coriolis parameter. | 1/s |
| [`TEOS10.CP_ICE`](#teos10cp_ice) | Isobaric heat capacity of ice Ih. | J/(kg K) |
| [`TEOS10.CP_T`](#teos10cp_t) | Isobaric heat capacity of seawater. | J/(kg K) |
| [`TEOS10.CT_FIRST_DERIVATIVES`](#teos10ct_first_derivatives) | First CT derivatives at zero sea pressure. | One row: CT_SA in K/(g/kg), CT_pt in K/K |
| [`TEOS10.CT_FIRST_DERIVATIVES_WRT_T`](#teos10ct_first_derivatives_wrt_t) | First CT derivatives from in-situ temperature. | One row: CT_SA per g/kg, CT_t per K, CT_p per Pa |
| [`TEOS10.CT_FREEZING`](#teos10ct_freezing) | Conservative Temperature at freezing of air-free seawater. | degrees C |
| [`TEOS10.CT_FREEZING_AIR`](#teos10ct_freezing_air) | Conservative Temperature at freezing of air-saturated seawater. | Degrees C |
| [`TEOS10.CT_FREEZING_FIRST_DERIVATIVES`](#teos10ct_freezing_first_derivatives) | First derivatives of freezing CT. | One row: dCT/dSA in K/(g/kg), dCT/dP in K/Pa |
| [`TEOS10.CT_FROM_ENTHALPY`](#teos10ct_from_enthalpy) | Conservative Temperature from specific enthalpy. | degrees C |
| [`TEOS10.CT_FROM_ENTROPY`](#teos10ct_from_entropy) | Conservative Temperature from specific entropy. | degrees C |
| [`TEOS10.CT_FROM_PT`](#teos10ct_from_pt) | Conservative Temperature from potential temperature. | degrees C |
| [`TEOS10.CT_FROM_T`](#teos10ct_from_t) | Conservative Temperature from in-situ temperature. | degrees C |
| [`TEOS10.CT_MAXDENSITY`](#teos10ct_maxdensity) | Conservative Temperature of maximum density. | Degrees C |
| [`TEOS10.DILUTION_COEFFICIENT_T`](#teos10dilution_coefficient_t) | Dilution coefficient of seawater. | Dilution coefficient, J/g |
| [`TEOS10.DYNAMIC_ENTHALPY`](#teos10dynamic_enthalpy) | Dynamic enthalpy of seawater. | J/kg |
| [`TEOS10.ENTHALPY_ICE`](#teos10enthalpy_ice) | Specific enthalpy of ice Ih. | J/kg |
| [`TEOS10.ENTHALPY_T`](#teos10enthalpy_t) | Specific enthalpy of seawater. | J/kg |
| [`TEOS10.ENTROPY_FROM_CT`](#teos10entropy_from_ct) | Specific entropy from Conservative Temperature. | J/(kg K) |
| [`TEOS10.ENTROPY_FROM_PT`](#teos10entropy_from_pt) | Specific entropy from potential temperature. | J/(kg K) |
| [`TEOS10.ENTROPY_ICE`](#teos10entropy_ice) | Specific entropy of ice Ih. | J/(kg K) |
| [`TEOS10.ENTROPY_T`](#teos10entropy_t) | Specific entropy of seawater. | J/(kg K) |
| [`TEOS10.FRAZIL_PROPERTIES`](#teos10frazil_properties) | Seawater and frazil ice from the bulk enthalpy. | SA (g/kg), CT (degrees C), ice mass fraction |
| [`TEOS10.FRAZIL_PROPERTIES_POTENTIAL`](#teos10frazil_properties_potential) | Seawater and frazil ice from the bulk potential enthalpy. | SA (g/kg), CT (degrees C), ice mass fraction |
| [`TEOS10.FRAZIL_RATIOS_ADIABATIC`](#teos10frazil_ratios_adiabatic) | Ratios of adiabatic change of seawater with frazil ice. | (g/kg)/K, (g/kg)/Pa, K/Pa |
| [`TEOS10.GEOSTROPHIC_VELOCITY`](#teos10geostrophic_velocity) | Geostrophic velocity between two stations. | m/s |
| [`TEOS10.GEO_STRF_DYN_HEIGHT_TRAPZ`](#teos10geo_strf_dyn_height_trapz) | Dynamic height anomaly of a profile. | m^2/s^2 |
| [`TEOS10.GEO_STRF_MONTGOMERY_TRAPZ`](#teos10geo_strf_montgomery_trapz) | Montgomery streamfunction of a profile. | m^2/s^2 |
| [`TEOS10.GIBBS`](#teos10gibbs) | Specific Gibbs energy of seawater or its derivative. | J/kg / ((g/kg)^ns K^nt Pa^np) |
| [`TEOS10.GIBBS_ICE`](#teos10gibbs_ice) | Specific Gibbs energy of ice Ih or its derivative. | J/kg / (K^nt Pa^np) |
| [`TEOS10.HELMHOLTZ_ENERGY_ICE`](#teos10helmholtz_energy_ice) | Specific Helmholtz energy of ice Ih. | J/kg |
| [`TEOS10.INTERNAL_ENERGY`](#teos10internal_energy) | Specific internal energy from Conservative Temperature. | J/kg |
| [`TEOS10.INTERNAL_ENERGY_ICE`](#teos10internal_energy_ice) | Specific internal energy of ice Ih. | J/kg |
| [`TEOS10.INTERNAL_ENERGY_T`](#teos10internal_energy_t) | Specific internal energy of seawater. | J/kg |
| [`TEOS10.KAPPA`](#teos10kappa) | Isentropic compressibility from Conservative Temperature. | 1/Pa |
| [`TEOS10.KAPPA_CONST_T`](#teos10kappa_const_t) | Isothermal compressibility of seawater. | 1/Pa |
| [`TEOS10.KAPPA_ICE`](#teos10kappa_ice) | Isentropic compressibility of ice Ih. | 1/Pa |
| [`TEOS10.KAPPA_T`](#teos10kappa_t) | Isentropic compressibility of seawater. | 1/Pa |
| [`TEOS10.KAPPA_T_ICE`](#teos10kappa_t_ice) | Isothermal compressibility of ice Ih. | 1/Pa |
| [`TEOS10.LATENTHEAT_MELTING`](#teos10latentheat_melting) | Latent heat of melting of ice into seawater. | J/kg |
| [`TEOS10.MELTING_ICE_EQUILIBRIUM_SA_CT_RATIO`](#teos10melting_ice_equilibrium_sa_ct_ratio) | SA to CT ratio at equilibrium of melting ice. | (g/kg)/K |
| [`TEOS10.MELTING_ICE_INTO_SEAWATER`](#teos10melting_ice_into_seawater) | Seawater after melting ice into it. | One row: SA in g/kg, CT in degrees C |
| [`TEOS10.MELTING_ICE_SA_CT_RATIO`](#teos10melting_ice_sa_ct_ratio) | SA to CT ratio of seawater after melting ice. | (g/kg)/K |
| [`TEOS10.N_SQUARED`](#teos10n_squared) | Buoyancy frequency squared of two bottles. | 1/s^2 |
| [`TEOS10.N_SQUARED_PROFILE`](#teos10n_squared_profile) | Buoyancy frequency squared for neighbouring profile bottles. | Rows in bottle order with fields n2 (1/s^2), p_mid (dbar); ranges read row by row |
| [`TEOS10.POT_ENTHALPY_FROM_PT`](#teos10pot_enthalpy_from_pt) | Potential enthalpy at sea pressure zero. | J/kg |
| [`TEOS10.POT_ENTHALPY_ICE_FREEZING`](#teos10pot_enthalpy_ice_freezing) | Potential enthalpy of ice at freezing. | J/kg |
| [`TEOS10.PRESSURE_COEFFICIENT_ICE`](#teos10pressure_coefficient_ice) | Pressure coefficient of ice Ih. | Pa/K |
| [`TEOS10.PRESSURE_FREEZING_CT`](#teos10pressure_freezing_ct) | Sea pressure at which seawater freezes. | dbar |
| [`TEOS10.PT_FIRST_DERIVATIVES`](#teos10pt_first_derivatives) | First potential-temperature derivatives. | One row: pt_SA in K/(g/kg), pt_CT in K/K |
| [`TEOS10.PT_FROM_CT`](#teos10pt_from_ct) | Potential temperature from Conservative Temperature at 0 dbar. | degrees C (ITS-90) |
| [`TEOS10.PT_FROM_ENTROPY`](#teos10pt_from_entropy) | Potential temperature at sea pressure zero from specific entropy. | degrees C (ITS-90) |
| [`TEOS10.PT_FROM_T`](#teos10pt_from_t) | Potential temperature at a reference sea pressure. | degrees C (ITS-90) |
| [`TEOS10.PT_FROM_T_ICE`](#teos10pt_from_t_ice) | Potential temperature of ice Ih at a reference sea pressure. | degrees C (ITS-90) |
| [`TEOS10.PT0_FROM_T`](#teos10pt0_from_t) | Potential temperature at zero sea pressure. | degrees C (ITS-90) |
| [`TEOS10.PT0_FROM_T_ICE`](#teos10pt0_from_t_ice) | Potential temperature of ice Ih at zero sea pressure. | degrees C (ITS-90) |
| [`TEOS10.RHO`](#teos10rho) | In-situ density from Conservative Temperature. | kg/m^3 |
| [`TEOS10.RHO_ICE`](#teos10rho_ice) | Density of ice Ih. | kg/m^3 |
| [`TEOS10.RHO_T`](#teos10rho_t) | In-situ density of seawater. | kg/m^3 |
| [`TEOS10.SA_FREEZING_FROM_CT`](#teos10sa_freezing_from_ct) | Absolute Salinity at freezing from CT. | g/kg |
| [`TEOS10.SA_FREEZING_FROM_T`](#teos10sa_freezing_from_t) | Absolute Salinity at freezing from in-situ temperature. | g/kg |
| [`TEOS10.SA_FROM_RHO`](#teos10sa_from_rho) | Absolute Salinity from in-situ density. | g/kg |
| [`TEOS10.SA_FROM_SP`](#teos10sa_from_sp) | Absolute Salinity from Practical Salinity and an anomaly. | g/kg |
| [`TEOS10.SIGMA0`](#teos10sigma0) | Potential density anomaly at sea pressure zero. | kg/m^3 |
| [`TEOS10.SIGMA1`](#teos10sigma1) | Potential density anomaly at 1000 dbar. | kg/m^3 |
| [`TEOS10.SIGMA2`](#teos10sigma2) | Potential density anomaly at 2000 dbar. | kg/m^3 |
| [`TEOS10.SIGMA3`](#teos10sigma3) | Potential density anomaly at 3000 dbar. | kg/m^3 |
| [`TEOS10.SIGMA4`](#teos10sigma4) | Potential density anomaly at 4000 dbar. | kg/m^3 |
| [`TEOS10.SOUND_SPEED`](#teos10sound_speed) | Sound speed from Conservative Temperature. | m/s |
| [`TEOS10.SOUND_SPEED_ICE`](#teos10sound_speed_ice) | Sound speed of ice Ih. | m/s |
| [`TEOS10.SOUND_SPEED_T`](#teos10sound_speed_t) | Sound speed of seawater. | m/s |
| [`TEOS10.SPECVOL_ANOM_STANDARD`](#teos10specvol_anom_standard) | Specific volume anomaly from standard ocean. | m^3/kg |
| [`TEOS10.SP_FROM_SA`](#teos10sp_from_sa) | Practical Salinity from Absolute Salinity and an anomaly. | dimensionless |
| [`TEOS10.SP_FROM_SR`](#teos10sp_from_sr) | Practical Salinity from Reference Salinity. | dimensionless |
| [`TEOS10.SPECVOL`](#teos10specvol) | Specific volume from Conservative Temperature. | m^3/kg |
| [`TEOS10.SPECVOL_ICE`](#teos10specvol_ice) | Specific volume of ice Ih. | m^3/kg |
| [`TEOS10.SPECVOL_T`](#teos10specvol_t) | Specific volume of seawater. | m^3/kg |
| [`TEOS10.SR_FROM_SP`](#teos10sr_from_sp) | Reference Salinity from Practical Salinity. | g/kg |
| [`TEOS10.STABILITY_RATIO`](#teos10stability_ratio) | Stability ratio of two bottles. | Unitless |
| [`TEOS10.TURNER_ANGLE`](#teos10turner_angle) | Turner angle of two bottles. | Degrees |
| [`TEOS10.TURNER_PROFILE`](#teos10turner_profile) | Turner angle and density ratio of a profile. | Three columns: Tu in degrees, Rsubrho unitless, p_mid in dbar; ranges read row by row |
| [`TEOS10.T_FREEZING`](#teos10t_freezing) | In-situ freezing temperature of air-free seawater. | degrees C (ITS-90) |
| [`TEOS10.T_FREEZING_AIR`](#teos10t_freezing_air) | In-situ freezing temperature of air-saturated seawater. | Degrees C |
| [`TEOS10.T_FREEZING_DP`](#teos10t_freezing_dp) | Derivative of freezing temperature with pressure. | K/dbar |
| [`TEOS10.T_FREEZING_DSA`](#teos10t_freezing_dsa) | Derivative of freezing temperature with salinity. | K/(g/kg) |
| [`TEOS10.T_FROM_CT`](#teos10t_from_ct) | In-situ temperature from Conservative Temperature. | degrees C (ITS-90) |
| [`TEOS10.T_FROM_PT0_ICE`](#teos10t_from_pt0_ice) | In-situ ice temperature from potential temperature at zero sea pressure. | degrees C (ITS-90) |

### `TEOS10.ADIABATIC_LAPSE_RATE_ICE`

**In plain words:** Adiabatic lapse rate of ice Ih. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.ADIABATIC_LAPSE_RATE_ICE(t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: K/Pa.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.ADIABATIC_LAPSE_RATE_ICE(-10,1000)
  ```

  ```text
  2.16851912811e-8
  ```

- **Method:** It takes the needed derivative of the TEOS-10 Gibbs function of ice Ih.

### `TEOS10.ALPHA`

**In plain words:** Tells you how much the water expands when its Conservative Temperature rises.

- **Call:** `=TEOS10.ALPHA(sa, ct, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `ct` | number (a cell or a value) | degrees C | Conservative Temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: 1/K.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.ALPHA(35,10,1000)
  ```

  ```text
  0.000186309805586
  ```

- **Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### `TEOS10.ALPHA_ON_BETA`

**In plain words:** Gives the ratio of how much water expands with heat to how much it shrinks with salt.

- **Call:** `=TEOS10.ALPHA_ON_BETA(sa, ct, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `ct` | number (a cell or a value) | degrees C | Conservative Temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: alpha/beta in (g/kg)/K.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the call is not valid, for example a range has the wrong shape, or the internal search did not settle. Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.ALPHA_ON_BETA(35,10,1000)
  ```

  ```text
  0.250743352880
  ```

- **Method:** It calls the same wasm function as the JavaScript package and gives the same bits.

### `TEOS10.ALPHA_WRT_T`

**In plain words:** Tells you how much the water expands when it gets warmer.

- **Call:** `=TEOS10.ALPHA_WRT_T(sa, t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: 1/K.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.ALPHA_WRT_T(35,10,1000)
  ```

  ```text
  0.000183773478612
  ```

- **Method:** It divides a mixed temperature and pressure derivative of the Gibbs function by the specific volume.

### `TEOS10.ALPHA_WRT_T_ICE`

**In plain words:** Thermal expansion of ice Ih. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.ALPHA_WRT_T_ICE(t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: 1/K.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.ALPHA_WRT_T_ICE(-10,1000)
  ```

  ```text
  0.000153134794083
  ```

- **Method:** It takes the needed derivative of the TEOS-10 Gibbs function of ice Ih.

### `TEOS10.BETA`

**In plain words:** Tells you how much the water shrinks when you add salt and keep Conservative Temperature constant.

- **Call:** `=TEOS10.BETA(sa, ct, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and greater than 0 |
  | `ct` | number (a cell or a value) | degrees C | Conservative Temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: kg/g.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa` is 0 or below, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.BETA(35,10,1000)
  ```

  ```text
  0.000743029888711
  ```

- **Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### `TEOS10.BETA_CONST_T`

**In plain words:** Tells you how much the water shrinks when you add salt.

- **Call:** `=TEOS10.BETA_CONST_T(sa, t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and greater than 0 |
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: kg/g.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.BETA_CONST_T(35,10,1000)
  ```

  ```text
  0.000746962358289
  ```

- **Method:** It divides a mixed salinity and pressure derivative of the Gibbs function by the specific volume, with a minus sign.

### `TEOS10.CHEM_POTENTIAL_RELATIVE_T`

**In plain words:** Tells you the chemical potential of the salt relative to the water.

- **Call:** `=TEOS10.CHEM_POTENTIAL_RELATIVE_T(sa, t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and greater than 0 |
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: Relative chemical potential, J/g.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa` is 0 or below, or `p` is below 0; or the result is too large for the number type. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.CHEM_POTENTIAL_RELATIVE_T(35,10,1000)
  ```

  ```text
  60.3635304254
  ```

- **Method:** It takes the salinity derivative of the Gibbs function.

### `TEOS10.CHEM_POTENTIAL_WATER_ICE`

**In plain words:** Chemical potential of water in ice Ih. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.CHEM_POTENTIAL_WATER_ICE(t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: J/kg.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.CHEM_POTENTIAL_WATER_ICE(-10,1000)
  ```

  ```text
  -1608.63380929
  ```

- **Method:** It takes the needed derivative of the TEOS-10 Gibbs function of ice Ih.

### `TEOS10.CHEM_POTENTIAL_WATER_T`

**In plain words:** Tells you the chemical potential of the water itself in seawater.

- **Call:** `=TEOS10.CHEM_POTENTIAL_WATER_T(sa, t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: Chemical potential, J/g.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.CHEM_POTENTIAL_WATER_T(35,10,1000)
  ```

  ```text
  6.87247104517
  ```

- **Method:** It combines the Gibbs function with its salinity derivative.

### `TEOS10.CORIOLIS`
Coriolis parameter in 1/s, for latitude `lat` (degrees north, -90 to 90). An input outside its limits gives `#NUM!`.
```excel
=TEOS10.CORIOLIS(45)
```

```text
0.000103126079314
```

### `TEOS10.CP_ICE`

**In plain words:** Isobaric heat capacity of ice Ih. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.CP_ICE(t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: J/(kg K).
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.CP_ICE(-10,1000)
  ```

  ```text
  2021.57804599
  ```

- **Method:** It takes the needed derivative of the TEOS-10 Gibbs function of ice Ih.

### `TEOS10.CP_T`

**In plain words:** Tells you how much heat 1 kg of water takes in to warm up by 1 degree at a constant pressure.

- **Call:** `=TEOS10.CP_T(sa, t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: J/(kg K).
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.CP_T(35,10,1000)
  ```

  ```text
  3964.43496615
  ```

- **Method:** It multiplies the second temperature derivative of the Gibbs function by the absolute temperature, with a minus sign.

### `TEOS10.CT_FIRST_DERIVATIVES`

**In plain words:** First CT derivatives at zero sea pressure. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.CT_FIRST_DERIVATIVES(sa, pt)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `pt` | number (a cell or a value) | degrees C (ITS-90) | Potential temperature at sea pressure zero | finite |

- **Result:** One row of cells that Excel spills to the right. Fields in order: CT_SA in K/(g/kg), CT_pt in K/K.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.CT_FIRST_DERIVATIVES(35,10)
  ```

  ```text
  -0.0184257617976 0.999767019083
  ```

- **Method:** It takes the derivatives of Conservative Temperature from the TEOS-10 Gibbs function at sea pressure 0.

### `TEOS10.CT_FIRST_DERIVATIVES_WRT_T`

**In plain words:** First CT derivatives from in-situ temperature. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.CT_FIRST_DERIVATIVES_WRT_T(sa, t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** One row of cells that Excel spills to the right. Fields in order: CT_SA per g/kg, CT_t per K, CT_p per Pa.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.CT_FIRST_DERIVATIVES_WRT_T(35,10,1000)
  ```

  ```text
  -0.0196628821654 0.992704715447 -1.26342889159e-8
  ```

- **Method:** It takes the derivatives of Conservative Temperature from the TEOS-10 Gibbs function.

### `TEOS10.CT_FREEZING`

**In plain words:** Tells you the freezing point of seawater as a Conservative Temperature.

- **Call:** `=TEOS10.CT_FREEZING(sa, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: degrees C.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: `sa` or `p` is not a finite number or is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.CT_FREEZING(35,1000)
  ```

  ```text
  -2.69099996993
  ```

- **Method:** It finds the freezing temperature, then converts it to Conservative Temperature.

### `TEOS10.CT_FREEZING_AIR`

**In plain words:** Tells you the freezing point, as a Conservative Temperature, of seawater that holds dissolved air.

- **Call:** `=TEOS10.CT_FREEZING_AIR(sa, p, saturation_fraction)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |
  | `saturation_fraction` | number (a cell or a value) | unitless | Air saturation fraction | 0 to 1 |

- **Result:** A number in one cell. Unit: Degrees C.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the call is not valid, for example a range has the wrong shape, or the internal search did not settle. Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.CT_FREEZING_AIR(35,1000,0.5)
  ```

  ```text
  -2.69194157606
  ```

- **Method:** It calls the same wasm function as the JavaScript package and gives the same bits.

### `TEOS10.CT_FREEZING_FIRST_DERIVATIVES`

**In plain words:** Tells you how fast the freezing Conservative Temperature changes with salinity and with pressure.

- **Call:** `=TEOS10.CT_FREEZING_FIRST_DERIVATIVES(sa, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A block of cells. One row: dCT/dSA in K/(g/kg), dCT/dP in K/Pa. Excel spills the block into the cells below and to the right.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the call is not valid, for example a range has the wrong shape, or the internal search did not settle. Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.CT_FREEZING_FIRST_DERIVATIVES(35,1000)
  ```

  ```text
  -0.0587956254147 -8.02890703340e-8
  ```

- **Method:** It calls the same wasm function as the JavaScript package and gives the same bits.

### `TEOS10.CT_FROM_ENTHALPY`

**In plain words:** Conservative Temperature from specific enthalpy. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.CT_FROM_ENTHALPY(sa, h, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `h` | number (a cell or a value) | J/kg | Specific enthalpy | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: degrees C.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.CT_FROM_ENTHALPY(35,49000,1000)
  ```

  ```text
  9.84067163207
  ```

- **Method:** It searches for the temperature whose enthalpy equals the given value (Newton search).

### `TEOS10.CT_FROM_ENTROPY`

**In plain words:** Conservative Temperature from specific entropy. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.CT_FROM_ENTROPY(sa, entropy)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `entropy` | number (a cell or a value) | J/(kg K) | Specific entropy | finite |

- **Result:** A number in one cell. Unit: degrees C.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.CT_FROM_ENTROPY(35,143)
  ```

  ```text
  9.95978781141
  ```

- **Method:** It searches for the potential temperature whose entropy equals the given value (Newton search), then converts it to Conservative Temperature.

### `TEOS10.CT_FROM_PT`

**In plain words:** Changes potential temperature into Conservative Temperature. Use Conservative Temperature when you track heat in the ocean.

- **Call:** `=TEOS10.CT_FROM_PT(sa, pt)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `pt` | number (a cell or a value) | degrees C (ITS-90) | Potential temperature at sea pressure zero | finite |

- **Result:** A number in one cell. Unit: degrees C.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa` is below 0; or the result is too large for the number type. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.CT_FROM_PT(35,10)
  ```

  ```text
  9.99285475484
  ```

- **Method:** It divides the potential enthalpy by a fixed heat capacity.

### `TEOS10.CT_FROM_T`

**In plain words:** Changes the temperature that you measure into Conservative Temperature.

- **Call:** `=TEOS10.CT_FROM_T(sa, t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: degrees C.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.CT_FROM_T(35,10,1000)
  ```

  ```text
  9.87226395591
  ```

- **Method:** It finds the potential temperature first, then converts it.

### `TEOS10.CT_MAXDENSITY`

**In plain words:** Tells you the Conservative Temperature at which seawater of a given salinity is densest.

- **Call:** `=TEOS10.CT_MAXDENSITY(sa, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: Degrees C.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the call is not valid, for example a range has the wrong shape, or the internal search did not settle. Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.CT_MAXDENSITY(20,1000)
  ```

  ```text
  -2.71177419351
  ```

- **Method:** It calls the same wasm function as the JavaScript package and gives the same bits.

### `TEOS10.DILUTION_COEFFICIENT_T`

**In plain words:** Tells you how the chemical potential of the water changes when you add salt.

- **Call:** `=TEOS10.DILUTION_COEFFICIENT_T(sa, t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and greater than 0 |
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: Dilution coefficient, J/g.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa` is 0 or below, or `p` is below 0; or the result is too large for the number type. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.DILUTION_COEFFICIENT_T(35,10,1000)
  ```

  ```text
  73.7187554890
  ```

- **Method:** It combines the second salinity derivative of the Gibbs function with the salinity.

### `TEOS10.DYNAMIC_ENTHALPY`

**In plain words:** Gives the dynamic enthalpy of seawater, a measure used for the work of pressure on a parcel.

- **Call:** `=TEOS10.DYNAMIC_ENTHALPY(sa, ct, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `ct` | number (a cell or a value) | degrees C | Conservative Temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: J/kg.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the call is not valid, for example a range has the wrong shape, or the internal search did not settle. Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.DYNAMIC_ENTHALPY(35,10,1000)
  ```

  ```text
  9717.61001016
  ```

- **Method:** It calls the same wasm function as the JavaScript package and gives the same bits.

### `TEOS10.ENTHALPY_ICE`

**In plain words:** Specific enthalpy of ice Ih. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.ENTHALPY_ICE(t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: J/kg.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.ENTHALPY_ICE(-10,1000)
  ```

  ```text
  -343515.040995
  ```

- **Method:** It takes the needed derivative of the TEOS-10 Gibbs function of ice Ih.

### `TEOS10.ENTHALPY_T`

**In plain words:** Tells you the heat content of the water at its pressure.

- **Call:** `=TEOS10.ENTHALPY_T(sa, t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: J/kg.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.ENTHALPY_T(35,10,1000)
  ```

  ```text
  49126.1660842
  ```

- **Method:** It subtracts the absolute temperature times the temperature derivative from the Gibbs function.

### `TEOS10.ENTROPY_FROM_CT`

**In plain words:** Specific entropy from Conservative Temperature. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.ENTROPY_FROM_CT(sa, ct)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `ct` | number (a cell or a value) | degrees C | Conservative Temperature | finite |

- **Result:** A number in one cell. Unit: J/(kg K).
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.ENTROPY_FROM_CT(35,10)
  ```

  ```text
  143.566940128
  ```

- **Method:** It converts Conservative Temperature to potential temperature, then takes the entropy from the TEOS-10 Gibbs function.

### `TEOS10.ENTROPY_FROM_PT`

**In plain words:** Specific entropy from potential temperature. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.ENTROPY_FROM_PT(sa, pt)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `pt` | number (a cell or a value) | degrees C (ITS-90) | Potential temperature at sea pressure zero | finite |

- **Result:** A number in one cell. Unit: J/(kg K).
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.ENTROPY_FROM_PT(35,10)
  ```

  ```text
  143.466207247
  ```

- **Method:** It takes the entropy from the TEOS-10 Gibbs function at sea pressure 0.

### `TEOS10.ENTROPY_ICE`

**In plain words:** Specific entropy of ice Ih. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.ENTROPY_ICE(t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: J/(kg K).
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.ENTROPY_ICE(-10,1000)
  ```

  ```text
  -1299.28332581
  ```

- **Method:** It takes the needed derivative of the TEOS-10 Gibbs function of ice Ih.

### `TEOS10.ENTROPY_T`

**In plain words:** Tells you the entropy of the water. Entropy is a measure of the heat that the water cannot turn into work.

- **Call:** `=TEOS10.ENTROPY_T(sa, t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: J/(kg K).
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.ENTROPY_T(35,10,1000)
  ```

  ```text
  141.765747745
  ```

- **Method:** It takes the negative temperature derivative of the Gibbs function.

### `TEOS10.FRAZIL_PROPERTIES`
Seawater with frazil ice from Absolute Salinity (g/kg) and specific enthalpy (J/kg) of the mixture and sea pressure (dbar). One row: SA (g/kg), CT (degrees C), ice mass fraction. No dissolved air. An input outside its limits gives `#NUM!`.
```excel
=TEOS10.FRAZIL_PROPERTIES(34.65,-10842.58911218056,10)
```

```text
35.0000000000 -1.91456526527 0.0100000000000
```

### `TEOS10.FRAZIL_PROPERTIES_POTENTIAL`
Like `FRAZIL_PROPERTIES`, but the second input is the potential enthalpy (J/kg) of the mixture. An input outside its limits gives `#NUM!`.
```excel
=TEOS10.FRAZIL_PROPERTIES_POTENTIAL(34.65,-10939.97589712175,10)
```

```text
35.0000000000 -1.91456526527 0.0100000000000
```

### `TEOS10.FRAZIL_RATIOS_ADIABATIC`
Adiabatic ratios for `sa` (g/kg), sea pressure `p` (dbar) and ice mass fraction `w_ih` (0 to less than 1). One row: dSA/dCT ((g/kg)/K), dSA/dP ((g/kg)/Pa), dCT/dP (K/Pa). An input outside its limits gives `#NUM!`.
```excel
=TEOS10.FRAZIL_RATIOS_ADIABATIC(35,10,0.01)
```

```text
0.426598943220 -3.18632465767e-8 -7.46913396837e-8
```

### `TEOS10.GEOSTROPHIC_VELOCITY`
Current speed in m/s from the streamfunctions (m^2/s^2) of two stations, their distance (m, above 0) and latitude (degrees north, not 0). An input outside its limits gives `#NUM!`.
```excel
=TEOS10.GEOSTROPHIC_VELOCITY(1,3,100000,45)
```

```text
0.193937364177
```

### `TEOS10.GEO_STRF_DYN_HEIGHT_TRAPZ`
Dynamic height anomaly (m^2/s^2), one column in bottle order, from ranges of SA (g/kg), CT (degrees C) and increasing sea pressure (dbar), and `p_ref` (dbar) in that range. An input outside its limits gives `#NUM!`.
```excel
=TEOS10.GEO_STRF_DYN_HEIGHT_TRAPZ({35.7;35.5;35;34.9},{22;14;7;3},{0;250;800;2000},1000)
```

```text
15.0040686606
8.79996490570
1.75770400449
-7.01964469424
```

### `TEOS10.GEO_STRF_MONTGOMERY_TRAPZ`
Montgomery streamfunction (m^2/s^2) with the same inputs and layout as `GEO_STRF_DYN_HEIGHT_TRAPZ`. An input outside its limits gives `#NUM!`.
```excel
=TEOS10.GEO_STRF_MONTGOMERY_TRAPZ({35.7;35.5;35;34.9},{22;14;7;3},{0;250;800;2000},1000)
```

```text
15.0040686606
12.9311871262
9.02437006621
4.07151914722
```

### `TEOS10.GIBBS`

**In plain words:** Gives the Gibbs energy of seawater, or one of its rates of change. You need it when you want a property that has no function of its own.

- **Call:** `=TEOS10.GIBBS(ns, nt, np, sa, t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ns` | number (a cell or a value) | none (whole number) | Salinity order | integer 0 to 2; ns + nt + np at most 2 |
  | `nt` | number (a cell or a value) | none (whole number) | Temperature order | integer 0 to 2 |
  | `np` | number (a cell or a value) | none (whole number) | Pressure order | integer 0 to 2 |
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0; positive when ns is positive |
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: J/kg / ((g/kg)^ns K^nt Pa^np).
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: `ns + nt + np` is more than 2; an input is not a finite number; `sa` or `p` is below 0; `sa` is 0 and `ns` is 1 or more; or the result is too large for the number type. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.GIBBS(0,0,0,35,10,1000)
  ```

  ```text
  8985.19461006
  ```

- **Method:** It sums the terms of the TEOS-10 Gibbs polynomial and takes the requested derivative.

### `TEOS10.GIBBS_ICE`

**In plain words:** Gives the Gibbs energy of ice, or one of its rates of change. You need it for a property of ice that has no function of its own.

- **Call:** `=TEOS10.GIBBS_ICE(nt, np, t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nt` | number (a cell or a value) | none (whole number) | Temperature order | integer 0 to 2; nt + np at most 2 |
  | `np` | number (a cell or a value) | none (whole number) | Pressure order | integer 0 to 2 |
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: J/kg / (K^nt Pa^np).
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: `nt + np` is more than 2; `t` is not a finite number; `p` is not finite or is below 0; or the result is too large for the number type. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.GIBBS_ICE(0,0,-10,1000)
  ```

  ```text
  -1608.63380929
  ```

- **Method:** It evaluates the IAPWS-06 Gibbs polynomial of ice Ih and its derivatives.

### `TEOS10.HELMHOLTZ_ENERGY_ICE`

**In plain words:** Specific Helmholtz energy of ice Ih. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.HELMHOLTZ_ENERGY_ICE(t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: J/kg.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.HELMHOLTZ_ENERGY_ICE(-10,1000)
  ```

  ```text
  -12597.5499957
  ```

- **Method:** It takes the needed derivative of the TEOS-10 Gibbs function of ice Ih.

### `TEOS10.INTERNAL_ENERGY`

**In plain words:** Specific internal energy from Conservative Temperature.

- **Call:** `=TEOS10.INTERNAL_ENERGY(sa, ct, p)`
- **Inputs:** Absolute Salinity `sa` in g/kg (finite and at least 0), Conservative
  Temperature `ct` in degrees C (finite), sea pressure `p` in dbar (finite and at least 0).
- **Result:** A number in one cell, in J/kg.
- **Errors:** `#NUM!` names an invalid input or a result with no finite value.
- **Example:**

  ```excel
  =TEOS10.INTERNAL_ENERGY(35,10,1000)
  ```

  ```text
  39841.3612644
  ```

- **Method:** Convert Conservative Temperature to in-situ temperature, then evaluate
  the temperature-based property through the Gibbs function, as in the core library.
- **Uncertainty:** The WebAssembly uncertainty dispatcher has no CT entry for this
  property. Composing measured temperature calls loses correlations with salinity
  and pressure, so this formula has no `_U` or `_propagate` form.

### `TEOS10.INTERNAL_ENERGY_ICE`

**In plain words:** Specific internal energy of ice Ih. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.INTERNAL_ENERGY_ICE(t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: J/kg.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.INTERNAL_ENERGY_ICE(-10,1000)
  ```

  ```text
  -354503.957181
  ```

- **Method:** It takes the needed derivative of the TEOS-10 Gibbs function of ice Ih.

### `TEOS10.INTERNAL_ENERGY_T`

**In plain words:** Tells you the energy that is stored inside the water, without the work of the pressure.

- **Call:** `=TEOS10.INTERNAL_ENERGY_T(sa, t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: J/kg.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.INTERNAL_ENERGY_T(35,10,1000)
  ```

  ```text
  39331.4701274
  ```

- **Method:** It subtracts the pressure term from the specific enthalpy.

### `TEOS10.KAPPA`

**In plain words:** Isentropic compressibility from Conservative Temperature.

- **Call:** `=TEOS10.KAPPA(sa, ct, p)`
- **Inputs:** Absolute Salinity `sa` in g/kg (finite and at least 0), Conservative
  Temperature `ct` in degrees C (finite), sea pressure `p` in dbar (finite and at least 0).
- **Result:** A number in one cell, in 1/Pa.
- **Errors:** `#NUM!` names an invalid input or a result with no finite value.
- **Example:**

  ```excel
  =TEOS10.KAPPA(35,10,1000)
  ```

  ```text
  4.27309427693e-10
  ```

- **Method:** Convert Conservative Temperature to in-situ temperature, then evaluate
  the temperature-based property through the Gibbs function, as in the core library.
- **Uncertainty:** The WebAssembly uncertainty dispatcher has no CT entry for this
  property. Composing measured temperature calls loses correlations with salinity
  and pressure, so this formula has no `_U` or `_propagate` form.

### `TEOS10.KAPPA_CONST_T`

**In plain words:** Tells you how much the water shrinks when you squeeze it at a constant temperature.

- **Call:** `=TEOS10.KAPPA_CONST_T(sa, t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: 1/Pa.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.KAPPA_CONST_T(35,10,1000)
  ```

  ```text
  4.29901242871e-10
  ```

- **Method:** It divides the second pressure derivative of the Gibbs function by the specific volume, with a minus sign.

### `TEOS10.KAPPA_ICE`

**In plain words:** Isentropic compressibility of ice Ih. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.KAPPA_ICE(t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: 1/Pa.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.KAPPA_ICE(-10,1000)
  ```

  ```text
  1.12018252222e-10
  ```

- **Method:** It takes the needed derivative of the TEOS-10 Gibbs function of ice Ih.

### `TEOS10.KAPPA_T`

**In plain words:** Tells you how much the water shrinks when you squeeze it fast, so that no heat flows in or out.

- **Call:** `=TEOS10.KAPPA_T(sa, t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: 1/Pa.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.KAPPA_T(35,10,1000)
  ```

  ```text
  4.27562332632e-10
  ```

- **Method:** It combines three second derivatives of the Gibbs function.

### `TEOS10.KAPPA_T_ICE`

**In plain words:** Isothermal compressibility of ice Ih. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.KAPPA_T_ICE(t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: 1/Pa.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.KAPPA_T_ICE(-10,1000)
  ```

  ```text
  1.15339009523e-10
  ```

- **Method:** It takes the needed derivative of the TEOS-10 Gibbs function of ice Ih.

### `TEOS10.LATENTHEAT_MELTING`

**In plain words:** Tells you how much heat it takes to melt ice into seawater.

- **Call:** `=TEOS10.LATENTHEAT_MELTING(sa, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: J/kg.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the call is not valid, for example a range has the wrong shape, or the internal search did not settle. Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.LATENTHEAT_MELTING(35,1000)
  ```

  ```text
  328048.133717
  ```

- **Method:** It calls the same wasm function as the JavaScript package and gives the same bits.

### `TEOS10.MELTING_ICE_EQUILIBRIUM_SA_CT_RATIO`

**In plain words:** Gives the salinity to temperature ratio at which melting ice and seawater are in balance.

- **Call:** `=TEOS10.MELTING_ICE_EQUILIBRIUM_SA_CT_RATIO(sa, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: (g/kg)/K.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the call is not valid, for example a range has the wrong shape, or the internal search did not settle. Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.MELTING_ICE_EQUILIBRIUM_SA_CT_RATIO(35,1000)
  ```

  ```text
  0.426338108054
  ```

- **Method:** It calls the same wasm function as the JavaScript package and gives the same bits.

### `TEOS10.MELTING_ICE_INTO_SEAWATER`

**In plain words:** Tells you the salinity and temperature of seawater after some ice melts into it.

- **Call:** `=TEOS10.MELTING_ICE_INTO_SEAWATER(sa, ct, p, w_ih, t_ih)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `ct` | number (a cell or a value) | degrees C | Conservative Temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |
  | `w_ih` | number (a cell or a value) | unitless | Mass fraction of ice | finite |
  | `t_ih` | number (a cell or a value) | degrees C | Temperature of the ice | finite |

- **Result:** A block of cells. One row: SA in g/kg, CT in degrees C. Excel spills the block into the cells below and to the right.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the call is not valid, for example a range has the wrong shape, or the internal search did not settle. Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.MELTING_ICE_INTO_SEAWATER(35,-1,100,0.001,-10)
  ```

  ```text
  34.9650000000 -1.08765772355
  ```

- **Method:** It calls the same wasm function as the JavaScript package and gives the same bits.

### `TEOS10.MELTING_ICE_SA_CT_RATIO`

**In plain words:** Gives the salinity to temperature ratio of the seawater that results from melting ice.

- **Call:** `=TEOS10.MELTING_ICE_SA_CT_RATIO(sa, ct, p, t_ih)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `ct` | number (a cell or a value) | degrees C | Conservative Temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |
  | `t_ih` | number (a cell or a value) | degrees C | Temperature of the ice | finite |

- **Result:** A number in one cell. Unit: (g/kg)/K.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the call is not valid, for example a range has the wrong shape, or the internal search did not settle. Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.MELTING_ICE_SA_CT_RATIO(35,10,1000,-10)
  ```

  ```text
  0.355295536962
  ```

- **Method:** It calls the same wasm function as the JavaScript package and gives the same bits.

### `TEOS10.N_SQUARED`

**In plain words:** Tells you how stable the layering of the water is between two measurements. A positive number means stable layers.

- **Call:** `=TEOS10.N_SQUARED(sa1, ct1, p1, sa2, ct2, p2, grav)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa1` | number (a cell or a value) | g/kg | First Absolute Salinity | finite and greater than 0 |
  | `ct1` | number (a cell or a value) | degrees C | First Conservative Temperature | finite |
  | `p1` | number (a cell or a value) | dbar | First sea pressure | finite and at least 0 |
  | `sa2` | number (a cell or a value) | g/kg | Second Absolute Salinity | finite and greater than 0 |
  | `ct2` | number (a cell or a value) | degrees C | Second Conservative Temperature | finite |
  | `p2` | number (a cell or a value) | dbar | Second sea pressure | finite and greater than p1 |
  | `grav` | number (a cell or a value) | m/s^2 | Gravity | finite and greater than 0 |

- **Result:** A number in one cell. Unit: 1/s^2.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa1` or `sa2` is 0 or below, `p1` is below 0, `p2` is not more than `p1`, or `grav` is 0 or below; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.N_SQUARED(35,10,0,35.1,9,100,9.81)
  ```

  ```text
  0.0000235031467020
  ```

- **Method:** It averages `alpha`, `beta` and density at the midpoint and multiplies by the changes of salinity and temperature.

### `TEOS10.N_SQUARED_PROFILE`

**In plain words:** Gives the stability for a whole column of measurements in one call. You need it for a full profile from a ship or a float.

- **Call:** `=TEOS10.N_SQUARED_PROFILE(sa, ct, p, grav)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | range of cells | g/kg | Absolute Salinity range | finite and greater than 0; at least two bottles |
  | `ct` | range of cells | degrees C | Conservative Temperature range | finite; same length as sa |
  | `p` | range of cells | dbar | Sea pressure range | finite, nonnegative and strictly increasing; same length as sa |
  | `grav` | number (a cell or a value) | m/s^2 | Gravity | finite and greater than 0 |

- **Result:** A block of cells, one row for each pair of neighbouring bottles. Column 1 is `n2` (buoyancy frequency squared, 1/s^2). Column 2 is `p_mid` (the pressure between the two bottles, dbar). Excel spills the block into the cells below and to the right.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: a list is too short or the lists have different lengths; or one pair fails like `n_squared`. The pairs before the failure stay written. Correct the input that the hover message names.
  - `#VALUE!`: the ranges have unequal lengths or fewer than two bottles. Give three ranges of the same length, at least 2 cells.
- **Example:**

  ```excel
  =TEOS10.N_SQUARED_PROFILE({35;35.1;35.2},{10;9;8},{0;100;200},9.81)
  ```

  ```text
  0.0000235031467020 50.0000000000
  0.0000227630724456 150.000000000
  ```

- **Method:** It calls `n_squared` for each pair of neighbouring points.

### `TEOS10.POT_ENTHALPY_FROM_PT`

**In plain words:** Tells you the heat content of water at the sea surface, from its potential temperature. You need it as a step towards Conservative Temperature.

- **Call:** `=TEOS10.POT_ENTHALPY_FROM_PT(sa, pt)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `pt` | number (a cell or a value) | degrees C (ITS-90) | Potential temperature at sea pressure zero | finite |

- **Result:** A number in one cell. Unit: J/kg.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa` is below 0; or the result is too large for the number type. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.POT_ENTHALPY_FROM_PT(35,10)
  ```

  ```text
  39890.1566960
  ```

- **Method:** It evaluates the Gibbs function and its temperature derivative at pressure 0.

### `TEOS10.POT_ENTHALPY_ICE_FREEZING`

**In plain words:** Gives the potential enthalpy of ice at the freezing point of seawater.

- **Call:** `=TEOS10.POT_ENTHALPY_ICE_FREEZING(sa, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: J/kg.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the call is not valid, for example a range has the wrong shape, or the internal search did not settle. Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.POT_ENTHALPY_ICE_FREEZING(35,1000)
  ```

  ```text
  -339404.597523
  ```

- **Method:** It calls the same wasm function as the JavaScript package and gives the same bits.

### `TEOS10.PRESSURE_COEFFICIENT_ICE`

**In plain words:** Pressure coefficient of ice Ih. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.PRESSURE_COEFFICIENT_ICE(t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: Pa/K.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.PRESSURE_COEFFICIENT_ICE(-10,1000)
  ```

  ```text
  1327692.98710
  ```

- **Method:** It takes the needed derivative of the TEOS-10 Gibbs function of ice Ih.

### `TEOS10.PRESSURE_FREEZING_CT`

**In plain words:** Tells you the pressure at which seawater of a given temperature starts to freeze.

- **Call:** `=TEOS10.PRESSURE_FREEZING_CT(sa, ct)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `ct` | number (a cell or a value) | degrees C | Conservative Temperature | finite |

- **Result:** A number in one cell. Unit: dbar.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the call is not valid, for example a range has the wrong shape, or the internal search did not settle. Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.PRESSURE_FREEZING_CT(35,-2.5)
  ```

  ```text
  760.779272176
  ```

- **Method:** It calls the same wasm function as the JavaScript package and gives the same bits.

### `TEOS10.PT_FIRST_DERIVATIVES`

**In plain words:** First potential-temperature derivatives. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.PT_FIRST_DERIVATIVES(sa, ct)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `ct` | number (a cell or a value) | degrees C | Conservative Temperature | finite |

- **Result:** One row of cells that Excel spills to the right. Fields in order: pt_SA in K/(g/kg), pt_CT in K/K.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.PT_FIRST_DERIVATIVES(35,10)
  ```

  ```text
  0.0184395991460 1.00023202494
  ```

- **Method:** It takes the derivatives of potential temperature from the TEOS-10 Gibbs function.

### `TEOS10.PT_FROM_CT`

**In plain words:** Changes Conservative Temperature into potential temperature.

- **Call:** `=TEOS10.PT_FROM_CT(sa, ct)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `ct` | number (a cell or a value) | degrees C | Conservative Temperature | finite |

- **Result:** A number in one cell. Unit: degrees C (ITS-90).
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.PT_FROM_CT(35,10)
  ```

  ```text
  10.0071469066
  ```

- **Method:** It solves the `ct_from_pt` relation for the potential temperature with a Newton search.

### `TEOS10.PT_FROM_ENTROPY`

**In plain words:** Potential temperature at sea pressure zero from specific entropy. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.PT_FROM_ENTROPY(sa, entropy)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `entropy` | number (a cell or a value) | J/(kg K) | Specific entropy | finite |

- **Result:** A number in one cell. Unit: degrees C (ITS-90).
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.PT_FROM_ENTROPY(35,143)
  ```

  ```text
  9.96692527355
  ```

- **Method:** It searches for the potential temperature whose entropy equals the given value (Newton search).

### `TEOS10.PT_FROM_T`

**In plain words:** Tells you what temperature a water parcel would have if you moved it, without heat exchange, to another pressure. You need it to compare water from different depths.

- **Call:** `=TEOS10.PT_FROM_T(sa, t, p, p_ref)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |
  | `p_ref` | number (a cell or a value) | dbar | Reference sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: degrees C (ITS-90).
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa` is below 0, or `p` is below 0, or `p_ref` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.PT_FROM_T(35,10,1000,0)
  ```

  ```text
  9.87938007278
  ```

- **Method:** It keeps entropy constant and finds the temperature with a Newton search.

### `TEOS10.PT_FROM_T_ICE`

**In plain words:** Potential temperature of ice Ih at a reference sea pressure. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.PT_FROM_T_ICE(t, p, p_ref)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |
  | `p_ref` | number (a cell or a value) | dbar | Reference sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: degrees C (ITS-90).
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.PT_FROM_T_ICE(-10,1000,0)
  ```

  ```text
  -10.2180536609
  ```

- **Method:** It moves the ice to the reference pressure at constant entropy (Newton search on the ice Gibbs function).

### `TEOS10.PT0_FROM_T`

**In plain words:** Tells you what temperature a water parcel would have at the sea surface. You need it to compare water from different depths.

- **Call:** `=TEOS10.PT0_FROM_T(sa, t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: degrees C (ITS-90).
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.PT0_FROM_T(35,10,1000)
  ```

  ```text
  9.87938007278
  ```

- **Method:** It calls `pt_from_t` with a reference pressure of 0.

### `TEOS10.PT0_FROM_T_ICE`

**In plain words:** Potential temperature of ice Ih at zero sea pressure. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.PT0_FROM_T_ICE(t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: degrees C (ITS-90).
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.PT0_FROM_T_ICE(-10,1000)
  ```

  ```text
  -10.2180536609
  ```

- **Method:** It moves the ice to sea pressure 0 at constant entropy (Newton search on the ice Gibbs function).

### `TEOS10.RHO`

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

- **Call:** `=TEOS10.RHO(sa, ct, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `ct` | number (a cell or a value) | degrees C | Conservative Temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: kg/m^3.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.RHO(35,10,1000)
  ```

  ```text
  1031.28115625
  ```

- **Method:** It converts to in-situ temperature, then takes 1 divided by the first pressure derivative of the Gibbs function.

### `TEOS10.RHO_ICE`

**In plain words:** Tells you the density of ice. You need it to know how much ice floats above the water.

- **Call:** `=TEOS10.RHO_ICE(t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: kg/m^3.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: `t` is not a finite number; `p` is not finite or is below 0; or the result is too large for the number type. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.RHO_ICE(-10,1000)
  ```

  ```text
  919.228505219
  ```

- **Method:** It takes 1 divided by the first pressure derivative of the Gibbs function of ice.

### `TEOS10.RHO_T`

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

- **Call:** `=TEOS10.RHO_T(sa, t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: kg/m^3.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.RHO_T(35,10,1000)
  ```

  ```text
  1031.30562139
  ```

- **Method:** It takes 1 divided by the first pressure derivative of the Gibbs function.

### `TEOS10.SA_FREEZING_FROM_CT`

**In plain words:** Tells you the salinity at which seawater of a given Conservative Temperature freezes.

- **Call:** `=TEOS10.SA_FREEZING_FROM_CT(ct, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ct` | number (a cell or a value) | degrees C | Conservative Temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: g/kg.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the call is not valid, for example a range has the wrong shape, or the internal search did not settle. Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.SA_FREEZING_FROM_CT(-2,1000)
  ```

  ```text
  22.9629290651
  ```

- **Method:** It calls the same wasm function as the JavaScript package and gives the same bits.

### `TEOS10.SA_FREEZING_FROM_T`

**In plain words:** Tells you the salinity at which seawater of a given in-situ temperature freezes.

- **Call:** `=TEOS10.SA_FREEZING_FROM_T(t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: g/kg.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the call is not valid, for example a range has the wrong shape, or the internal search did not settle. Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.SA_FREEZING_FROM_T(-2,1000)
  ```

  ```text
  22.9843901063
  ```

- **Method:** It calls the same wasm function as the JavaScript package and gives the same bits.

### `TEOS10.SA_FROM_RHO`

**In plain words:** Gives the salinity of seawater from its density.

- **Call:** `=TEOS10.SA_FROM_RHO(rho, ct, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | number (a cell or a value) | kg/m^3 | In-situ density | finite |
  | `ct` | number (a cell or a value) | degrees C | Conservative Temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: g/kg.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the call is not valid, for example a range has the wrong shape, or the internal search did not settle. Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.SA_FROM_RHO(1027,10,1000)
  ```

  ```text
  29.4103687301
  ```

- **Method:** It calls the same wasm function as the JavaScript package and gives the same bits.

### `TEOS10.SA_FROM_SP`

**In plain words:** Changes the salinity that an instrument reports into Absolute Salinity, when you know the local anomaly. Most other functions of this library need Absolute Salinity.

- **Call:** `=TEOS10.SA_FROM_SP(sp, delta_sa)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sp` | number (a cell or a value) | dimensionless | Practical Salinity | finite and at least 0 |
  | `delta_sa` | number (a cell or a value) | g/kg | Absolute Salinity Anomaly | finite |

- **Result:** A number in one cell. Unit: g/kg.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: `sp` is not a finite number or is below 0; `delta_sa` is not a finite number; the result is below 0; or the result is too large for the number type. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.SA_FROM_SP(35,0)
  ```

  ```text
  35.1650400000
  ```

- **Method:** It multiplies Practical Salinity by a fixed factor and adds the anomaly.

### `TEOS10.SIGMA0`

**In plain words:** Tells you the density that the water would have at the surface, minus 1000 kg/m^3. Oceanographers use it to see which water floats on which.

- **Call:** `=TEOS10.SIGMA0(sa, ct)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `ct` | number (a cell or a value) | degrees C | Conservative Temperature | finite |

- **Result:** A number in one cell. Unit: kg/m^3.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, or `sa` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.SIGMA0(35,10)
  ```

  ```text
  26.8246409264
  ```

- **Method:** It calls `rho` at pressure 0 and subtracts 1000.

### `TEOS10.SIGMA1`

**In plain words:** Potential density anomaly at 1000 dbar. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.SIGMA1(sa, ct)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `ct` | number (a cell or a value) | degrees C | Conservative Temperature | finite |

- **Result:** A number in one cell. Unit: kg/m^3.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.SIGMA1(35,10)
  ```

  ```text
  31.2811562453
  ```

- **Method:** It calls `RHO` at pressure 1000 dbar and subtracts 1000.

### `TEOS10.SIGMA2`

**In plain words:** Potential density anomaly at 2000 dbar. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.SIGMA2(sa, ct)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `ct` | number (a cell or a value) | degrees C | Conservative Temperature | finite |

- **Result:** A number in one cell. Unit: kg/m^3.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.SIGMA2(35,10)
  ```

  ```text
  35.6389080548
  ```

- **Method:** It calls `RHO` at pressure 2000 dbar and subtracts 1000.

### `TEOS10.SIGMA3`

**In plain words:** Potential density anomaly at 3000 dbar. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.SIGMA3(sa, ct)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `ct` | number (a cell or a value) | degrees C | Conservative Temperature | finite |

- **Result:** A number in one cell. Unit: kg/m^3.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.SIGMA3(35,10)
  ```

  ```text
  39.9001495127
  ```

- **Method:** It calls `RHO` at pressure 3000 dbar and subtracts 1000.

### `TEOS10.SIGMA4`

**In plain words:** Potential density anomaly at 4000 dbar. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.SIGMA4(sa, ct)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `ct` | number (a cell or a value) | degrees C | Conservative Temperature | finite |

- **Result:** A number in one cell. Unit: kg/m^3.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.SIGMA4(35,10)
  ```

  ```text
  44.0671874416
  ```

- **Method:** It calls `RHO` at pressure 4000 dbar and subtracts 1000.

### `TEOS10.SOUND_SPEED`

**In plain words:** Tells you how fast sound travels in the water.

- **Call:** `=TEOS10.SOUND_SPEED(sa, ct, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `ct` | number (a cell or a value) | degrees C | Conservative Temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: m/s.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.SOUND_SPEED(35,10,1000)
  ```

  ```text
  1506.39970333
  ```

- **Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### `TEOS10.SOUND_SPEED_ICE`

**In plain words:** Sound speed of ice Ih. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.SOUND_SPEED_ICE(t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: m/s.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.SOUND_SPEED_ICE(-10,1000)
  ```

  ```text
  3116.33302582
  ```

- **Method:** It takes the needed derivative of the TEOS-10 Gibbs function of ice Ih.

### `TEOS10.SOUND_SPEED_T`

**In plain words:** Tells you how fast sound travels in the water. You need it for sonar and for acoustic work.

- **Call:** `=TEOS10.SOUND_SPEED_T(sa, t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: m/s.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.SOUND_SPEED_T(35,10,1000)
  ```

  ```text
  1505.93625391
  ```

- **Method:** It combines the specific volume with three second derivatives of the Gibbs function.

### `TEOS10.SPECVOL_ANOM_STANDARD`

**In plain words:** Gives how much the volume of a kilogram of seawater differs from the volume of standard seawater.

- **Call:** `=TEOS10.SPECVOL_ANOM_STANDARD(sa, ct, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `ct` | number (a cell or a value) | degrees C | Conservative Temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: m^3/kg.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the call is not valid, for example a range has the wrong shape, or the internal search did not settle. Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.SPECVOL_ANOM_STANDARD(35,10,1000)
  ```

  ```text
  0.00000144164810256
  ```

- **Method:** It calls the same wasm function as the JavaScript package and gives the same bits.

### `TEOS10.SP_FROM_SA`

**In plain words:** Changes Absolute Salinity into the salinity that an instrument reports, when you know the local anomaly.

- **Call:** `=TEOS10.SP_FROM_SA(sa, delta_sa)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `delta_sa` | number (a cell or a value) | g/kg | Absolute Salinity Anomaly | finite |

- **Result:** A number in one cell. Unit: dimensionless.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: `sa` is not a finite number or is below 0; `delta_sa` is not a finite number; `sa - delta_sa` is below 0; or the result is too large for the number type. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.SP_FROM_SA(35,0)
  ```

  ```text
  34.8357345818
  ```

- **Method:** It subtracts the anomaly and divides by a fixed factor.

### `TEOS10.SP_FROM_SR`

**In plain words:** Changes Reference Salinity back into the salinity that an instrument reports.

- **Call:** `=TEOS10.SP_FROM_SR(sr)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sr` | number (a cell or a value) | g/kg | Reference Salinity | finite and at least 0 |

- **Result:** A number in one cell. Unit: dimensionless.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: `sr` is not a finite number or is below 0; or the result is too large for the number type. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.SP_FROM_SR(35)
  ```

  ```text
  34.8357345818
  ```

- **Method:** It divides Reference Salinity by a fixed factor.

### `TEOS10.SPECVOL`

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills.

- **Call:** `=TEOS10.SPECVOL(sa, ct, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `ct` | number (a cell or a value) | degrees C | Conservative Temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: m^3/kg.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.SPECVOL(35,10,1000)
  ```

  ```text
  0.000969667673984
  ```

- **Method:** It converts to in-situ temperature, then takes the first pressure derivative of the Gibbs function.

### `TEOS10.SPECVOL_ICE`

**In plain words:** Specific volume of ice Ih. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.SPECVOL_ICE(t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: m^3/kg.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.SPECVOL_ICE(-10,1000)
  ```

  ```text
  0.00108786878814
  ```

- **Method:** It takes the needed derivative of the TEOS-10 Gibbs function of ice Ih.

### `TEOS10.SPECVOL_T`

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills. It is the inverse of density.

- **Call:** `=TEOS10.SPECVOL_T(sa, t, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `t` | number (a cell or a value) | degrees C (ITS-90) | In-situ temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: m^3/kg.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Correct the input that the hover message names.
- **Example:**

  ```excel
  =TEOS10.SPECVOL_T(35,10,1000)
  ```

  ```text
  0.000969644671047
  ```

- **Method:** It takes the first pressure derivative of the Gibbs function.

### `TEOS10.SR_FROM_SP`

**In plain words:** Changes the salinity that an instrument reports into Reference Salinity, a value in g/kg.

- **Call:** `=TEOS10.SR_FROM_SP(sp)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sp` | number (a cell or a value) | dimensionless | Practical Salinity | finite and at least 0 |

- **Result:** A number in one cell. Unit: g/kg.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: `sp` is not a finite number or is below 0; or the result is too large for the number type. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.SR_FROM_SP(35)
  ```

  ```text
  35.1650400000
  ```

- **Method:** It multiplies Practical Salinity by a fixed factor.

### `TEOS10.STABILITY_RATIO`

**In plain words:** Gives the stability ratio of two bottles of seawater.

- **Call:** `=TEOS10.STABILITY_RATIO(sa1, ct1, p1, sa2, ct2, p2)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa1` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `ct1` | number (a cell or a value) | degrees C | Conservative Temperature | finite |
  | `p1` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |
  | `sa2` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `ct2` | number (a cell or a value) | degrees C | Conservative Temperature | finite |
  | `p2` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: Unitless.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the call is not valid, for example a range has the wrong shape, or the internal search did not settle. Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.STABILITY_RATIO(35,10,0,35.1,9,100)
  ```

  ```text
  -2.15202449075
  ```

- **Method:** It calls the same wasm function as the JavaScript package and gives the same bits.

### `TEOS10.TURNER_ANGLE`

**In plain words:** Gives the Turner angle of two bottles, which shows if the water is stable or can mix in a salt-finger or diffusive way.

- **Call:** `=TEOS10.TURNER_ANGLE(sa1, ct1, p1, sa2, ct2, p2)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa1` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `ct1` | number (a cell or a value) | degrees C | Conservative Temperature | finite |
  | `p1` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |
  | `sa2` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `ct2` | number (a cell or a value) | degrees C | Conservative Temperature | finite |
  | `p2` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: Degrees.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the call is not valid, for example a range has the wrong shape, or the internal search did not settle. Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.TURNER_ANGLE(35,10,0,35.1,9,100)
  ```

  ```text
  20.0767092395
  ```

- **Method:** It calls the same wasm function as the JavaScript package and gives the same bits.

### `TEOS10.TURNER_PROFILE`

**In plain words:** Gives the Turner angle and the density ratio for each pair of neighbouring bottles of a profile.

- **Call:** `=TEOS10.TURNER_PROFILE(sa, ct, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | range of cells | g/kg | Absolute Salinity range | finite; same length as the other ranges; at least two bottles |
  | `ct` | range of cells | degrees C | Conservative Temperature range | finite; same length as the other ranges; at least two bottles |
  | `p` | range of cells | dbar | Sea pressure range | finite; same length as the other ranges; at least two bottles |

- **Result:** A block of cells. Three columns: Tu in degrees, Rsubrho unitless, p_mid in dbar; ranges read row by row. Excel spills the block into the cells below and to the right.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the call is not valid, for example a range has the wrong shape, or the internal search did not settle. Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.TURNER_PROFILE({35;35.1;35.2},{10;9;8},{0;100;200})
  ```

  ```text
  20.0767092395 -2.15202449075 50.0000000000
  18.9460224996 -2.04541091966 150.000000000
  ```

- **Method:** It calls the same wasm function as the JavaScript package and gives the same bits.

### `TEOS10.T_FREEZING`

**In plain words:** Tells you the temperature at which seawater starts to freeze. You need it to know if sea water is near ice.

- **Call:** `=TEOS10.T_FREEZING(sa, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: degrees C (ITS-90).
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: `sa` or `p` is not a finite number or is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.T_FREEZING(35,1000)
  ```

  ```text
  -2.67387452186
  ```

- **Method:** It finds the temperature at which the water and the ice have the same chemical potential, with a Newton search.

### `TEOS10.T_FREEZING_AIR`

**In plain words:** Tells you the in-situ freezing temperature of seawater that holds dissolved air.

- **Call:** `=TEOS10.T_FREEZING_AIR(sa, p, saturation_fraction)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |
  | `saturation_fraction` | number (a cell or a value) | unitless | Air saturation fraction | 0 to 1 |

- **Result:** A number in one cell. Unit: Degrees C.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the call is not valid, for example a range has the wrong shape, or the internal search did not settle. Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.T_FREEZING_AIR(35,1000,0.5)
  ```

  ```text
  -2.67482569518
  ```

- **Method:** It calls the same wasm function as the JavaScript package and gives the same bits.

### `TEOS10.T_FREEZING_DP`

**In plain words:** Tells you how fast the freezing temperature changes with pressure.

- **Call:** `=TEOS10.T_FREEZING_DP(sa, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: K/dbar.
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the call is not valid, for example a range has the wrong shape, or the internal search did not settle. Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.T_FREEZING_DP(35,1000)
  ```

  ```text
  -7.80005993695e-8
  ```

- **Method:** It calls the same wasm function as the JavaScript package and gives the same bits.

### `TEOS10.T_FREEZING_DSA`

**In plain words:** Tells you how fast the freezing temperature changes with salinity.

- **Call:** `=TEOS10.T_FREEZING_DSA(sa, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: K/(g/kg).
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the call is not valid, for example a range has the wrong shape, or the internal search did not settle. Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.T_FREEZING_DSA(35,1000)
  ```

  ```text
  -0.0571322524991
  ```

- **Method:** It calls the same wasm function as the JavaScript package and gives the same bits.

### `TEOS10.T_FROM_CT`

**In plain words:** Changes Conservative Temperature back into the temperature that a thermometer reads at a given depth.

- **Call:** `=TEOS10.T_FROM_CT(sa, ct, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | number (a cell or a value) | g/kg | Absolute Salinity | finite and at least 0 |
  | `ct` | number (a cell or a value) | degrees C | Conservative Temperature | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: degrees C (ITS-90).
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Cause in detail: an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.T_FROM_CT(35,10,1000)
  ```

  ```text
  10.1286728609
  ```

- **Method:** It finds the potential temperature first, then moves it to the pressure `p` with a Newton search.

### `TEOS10.T_FROM_PT0_ICE`

**In plain words:** In-situ ice temperature from potential temperature at zero sea pressure. It uses the TEOS-10 formulas; give the inputs in the units below.

- **Call:** `=TEOS10.T_FROM_PT0_ICE(pt0, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `pt0` | number (a cell or a value) | degrees C (ITS-90) | Potential temperature at zero sea pressure | finite |
  | `p` | number (a cell or a value) | dbar | Sea pressure | finite and at least 0 |

- **Result:** A number in one cell. Unit: degrees C (ITS-90).
- **Errors:**
  
  - `#NUM!`: an input is outside its limit in the Inputs table, or the function has no value there. Correct the input that the hover message names.
  - `#VALUE!`: the internal search did not settle (no convergence). Use inputs that lie in the ocean range.
- **Example:**

  ```excel
  =TEOS10.T_FROM_PT0_ICE(-10,1000)
  ```

  ```text
  -9.78177438463
  ```

- **Method:** It moves the ice from sea pressure 0 to the given pressure at constant entropy (Newton search on the ice Gibbs function).

## Uncertain numbers

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-teos10/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side.

This section is for people who measured their inputs and want the standard deviation of the result. Every formula above works as before. Existing formulas do not change.

A cell holds one number, so the same function name cannot take a number with an uncertainty. For each function in the table below there is a second function with `_U` at the end. It takes the plain inputs, and after each input the standard deviation of that input, in the unit of the input. A temperature has a standard deviation as a difference. An empty standard deviation cell counts as 0, an exact input. The result is a row with three cells: value, std_dev and note. A function with more than one output gives one row for each output. The value has the same bits as the plain result.

The plain formula and the uncertain formula side by side:

```excel
=TEOS10.RHO_T(35,10,1000)
```

```text
  1031.30562139
```

```excel
=TEOS10.RHO_T_U(35,0.035,10,0.01,1000,1)
```

```text
  1031.30562139 0.0273898719336
```

The note cell is empty, or it has the text of a near_limit warning that names the input: the nominal value plus or minus 2 standard deviations leaves the range of the input. The result is complete in that case. An output that is not available has `#N/A` in the first two cells and the reason in the note cell. A negative, infinite or NaN standard deviation, and an invalid input, show `#NUM!` with the reason in the hover message.

The inputs count as independent. `GIBBS` and `GIBBS_ICE` have no `_U` form in the add-in. The functions `ENTHALPY`, `GRAV`, `INTERNAL_ENERGY` and `KAPPA` are in the uncertainty scope but this add-in has no plain function of that name, so they have no `_U` form here. Functions of ranges (`N_SQUARED_PROFILE`, `TURNER_PROFILE`, `GEO_STRF_DYN_HEIGHT_TRAPZ`, `GEO_STRF_MONTGOMERY_TRAPZ` and the first-derivative functions that take no standard deviation) have no `_U` form. The list is generated by `tools/gen_excel_uncertain.py`.

| Uncertain formula | Plain formula |
|---|---|
| `TEOS10.ADIABATIC_LAPSE_RATE_ICE_U` | `TEOS10.ADIABATIC_LAPSE_RATE_ICE` |
| `TEOS10.ALPHA_ON_BETA_U` | `TEOS10.ALPHA_ON_BETA` |
| `TEOS10.ALPHA_U` | `TEOS10.ALPHA` |
| `TEOS10.ALPHA_WRT_T_ICE_U` | `TEOS10.ALPHA_WRT_T_ICE` |
| `TEOS10.ALPHA_WRT_T_U` | `TEOS10.ALPHA_WRT_T` |
| `TEOS10.BETA_CONST_T_U` | `TEOS10.BETA_CONST_T` |
| `TEOS10.BETA_U` | `TEOS10.BETA` |
| `TEOS10.CHEM_POTENTIAL_RELATIVE_T_U` | `TEOS10.CHEM_POTENTIAL_RELATIVE_T` |
| `TEOS10.CHEM_POTENTIAL_WATER_ICE_U` | `TEOS10.CHEM_POTENTIAL_WATER_ICE` |
| `TEOS10.CHEM_POTENTIAL_WATER_T_U` | `TEOS10.CHEM_POTENTIAL_WATER_T` |
| `TEOS10.CP_ICE_U` | `TEOS10.CP_ICE` |
| `TEOS10.CP_T_U` | `TEOS10.CP_T` |
| `TEOS10.CT_FREEZING_AIR_U` | `TEOS10.CT_FREEZING_AIR` |
| `TEOS10.CT_FREEZING_FIRST_DERIVATIVES_U` | `TEOS10.CT_FREEZING_FIRST_DERIVATIVES` |
| `TEOS10.CT_FREEZING_U` | `TEOS10.CT_FREEZING` |
| `TEOS10.CT_FROM_PT_U` | `TEOS10.CT_FROM_PT` |
| `TEOS10.CT_FROM_T_U` | `TEOS10.CT_FROM_T` |
| `TEOS10.CT_MAXDENSITY_U` | `TEOS10.CT_MAXDENSITY` |
| `TEOS10.DILUTION_COEFFICIENT_T_U` | `TEOS10.DILUTION_COEFFICIENT_T` |
| `TEOS10.DYNAMIC_ENTHALPY_U` | `TEOS10.DYNAMIC_ENTHALPY` |
| `TEOS10.ENTHALPY_ICE_U` | `TEOS10.ENTHALPY_ICE` |
| `TEOS10.ENTHALPY_T_U` | `TEOS10.ENTHALPY_T` |
| `TEOS10.ENTROPY_ICE_U` | `TEOS10.ENTROPY_ICE` |
| `TEOS10.ENTROPY_T_U` | `TEOS10.ENTROPY_T` |
| `TEOS10.FRAZIL_PROPERTIES_POTENTIAL_U` | `TEOS10.FRAZIL_PROPERTIES_POTENTIAL` |
| `TEOS10.FRAZIL_PROPERTIES_U` | `TEOS10.FRAZIL_PROPERTIES` |
| `TEOS10.FRAZIL_RATIOS_ADIABATIC_U` | `TEOS10.FRAZIL_RATIOS_ADIABATIC` |
| `TEOS10.HELMHOLTZ_ENERGY_ICE_U` | `TEOS10.HELMHOLTZ_ENERGY_ICE` |
| `TEOS10.INTERNAL_ENERGY_ICE_U` | `TEOS10.INTERNAL_ENERGY_ICE` |
| `TEOS10.INTERNAL_ENERGY_T_U` | `TEOS10.INTERNAL_ENERGY_T` |
| `TEOS10.KAPPA_CONST_T_U` | `TEOS10.KAPPA_CONST_T` |
| `TEOS10.KAPPA_ICE_U` | `TEOS10.KAPPA_ICE` |
| `TEOS10.KAPPA_T_ICE_U` | `TEOS10.KAPPA_T_ICE` |
| `TEOS10.KAPPA_T_U` | `TEOS10.KAPPA_T` |
| `TEOS10.LATENTHEAT_MELTING_U` | `TEOS10.LATENTHEAT_MELTING` |
| `TEOS10.MELTING_ICE_EQUILIBRIUM_SA_CT_RATIO_U` | `TEOS10.MELTING_ICE_EQUILIBRIUM_SA_CT_RATIO` |
| `TEOS10.MELTING_ICE_INTO_SEAWATER_U` | `TEOS10.MELTING_ICE_INTO_SEAWATER` |
| `TEOS10.MELTING_ICE_SA_CT_RATIO_U` | `TEOS10.MELTING_ICE_SA_CT_RATIO` |
| `TEOS10.N_SQUARED_U` | `TEOS10.N_SQUARED` |
| `TEOS10.POT_ENTHALPY_FROM_PT_U` | `TEOS10.POT_ENTHALPY_FROM_PT` |
| `TEOS10.POT_ENTHALPY_ICE_FREEZING_U` | `TEOS10.POT_ENTHALPY_ICE_FREEZING` |
| `TEOS10.PRESSURE_COEFFICIENT_ICE_U` | `TEOS10.PRESSURE_COEFFICIENT_ICE` |
| `TEOS10.PRESSURE_FREEZING_CT_U` | `TEOS10.PRESSURE_FREEZING_CT` |
| `TEOS10.PT_FROM_CT_U` | `TEOS10.PT_FROM_CT` |
| `TEOS10.PT_FROM_T_ICE_U` | `TEOS10.PT_FROM_T_ICE` |
| `TEOS10.PT_FROM_T_U` | `TEOS10.PT_FROM_T` |
| `TEOS10.PT0_FROM_T_ICE_U` | `TEOS10.PT0_FROM_T_ICE` |
| `TEOS10.PT0_FROM_T_U` | `TEOS10.PT0_FROM_T` |
| `TEOS10.RHO_ICE_U` | `TEOS10.RHO_ICE` |
| `TEOS10.RHO_T_U` | `TEOS10.RHO_T` |
| `TEOS10.RHO_U` | `TEOS10.RHO` |
| `TEOS10.SA_FREEZING_FROM_CT_U` | `TEOS10.SA_FREEZING_FROM_CT` |
| `TEOS10.SA_FREEZING_FROM_T_U` | `TEOS10.SA_FREEZING_FROM_T` |
| `TEOS10.SA_FROM_RHO_U` | `TEOS10.SA_FROM_RHO` |
| `TEOS10.SA_FROM_SP_U` | `TEOS10.SA_FROM_SP` |
| `TEOS10.SIGMA0_U` | `TEOS10.SIGMA0` |
| `TEOS10.SIGMA1_U` | `TEOS10.SIGMA1` |
| `TEOS10.SOUND_SPEED_ICE_U` | `TEOS10.SOUND_SPEED_ICE` |
| `TEOS10.SOUND_SPEED_T_U` | `TEOS10.SOUND_SPEED_T` |
| `TEOS10.SOUND_SPEED_U` | `TEOS10.SOUND_SPEED` |
| `TEOS10.SP_FROM_SA_U` | `TEOS10.SP_FROM_SA` |
| `TEOS10.SP_FROM_SR_U` | `TEOS10.SP_FROM_SR` |
| `TEOS10.SPECVOL_ANOM_STANDARD_U` | `TEOS10.SPECVOL_ANOM_STANDARD` |
| `TEOS10.SPECVOL_ICE_U` | `TEOS10.SPECVOL_ICE` |
| `TEOS10.SPECVOL_T_U` | `TEOS10.SPECVOL_T` |
| `TEOS10.SPECVOL_U` | `TEOS10.SPECVOL` |
| `TEOS10.SR_FROM_SP_U` | `TEOS10.SR_FROM_SP` |
| `TEOS10.STABILITY_RATIO_U` | `TEOS10.STABILITY_RATIO` |
| `TEOS10.T_FREEZING_AIR_U` | `TEOS10.T_FREEZING_AIR` |
| `TEOS10.T_FREEZING_DP_U` | `TEOS10.T_FREEZING_DP` |
| `TEOS10.T_FREEZING_DSA_U` | `TEOS10.T_FREEZING_DSA` |
| `TEOS10.T_FREEZING_U` | `TEOS10.T_FREEZING` |
| `TEOS10.T_FROM_CT_U` | `TEOS10.T_FROM_CT` |
| `TEOS10.T_FROM_PT0_ICE_U` | `TEOS10.T_FROM_PT0_ICE` |
| `TEOS10.TURNER_ANGLE_U` | `TEOS10.TURNER_ANGLE` |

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

## Number types

- Every input and every result is a double-precision number (`f64`, 64 bits). The worksheet functions do not offer single precision (`f32`).
- A cell that holds a whole number for an order (`ns`, `nt`, `np`) must hold 0, 1 or 2.
- Salinity is in g/kg, except Practical Salinity, which has no unit. Temperature is in degrees C (ITS-90). Sea pressure is in dbar. Pressure derivatives are per Pa.
- Excel shows about 15 digits. The examples above show 12 significant digits.

## Accuracy

The results were compared with an independent calculation of the same formulas at 60 digits, and with a second Python package that implements TEOS-10. The error is measured in units of `eps x scale`, where `eps` is the rounding step of a double-precision number and `scale` follows the rounding sensitivity of the function. The largest error in the 37 functions that were compared is 2.553 (double precision). The results of the Office add-in have the same bits as the Rust library on those test rows. Excel itself shows about 15 digits.

## Release notes

Newest first. Only changes that an Excel user can see are listed. The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-teos10/blob/main/CHANGELOG.md).

- Version 0.1.2: install the Excel add-ins from the Office Add-ins store. If the registry does not have this version, build them from a checkout as described above.
- The Office add-in has 73 formulas and the XLL has 80. The results are the same as the Rust library 0.1.1 (released 2026-12-08), except that the geostrophy and frazil functions are not in that release.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-teos10/issues).

Not in this language: gibbs_u, gibbs_propagate, gibbs_ice_u, gibbs_ice_propagate, call_batch_stats, rm_teos10_bulk_call_stats, rm_teos10_bulk_stats_merge, rm_teos10_bulk_summary_merge (the statistics of the bulk call).

## Technical notes

These notes are for people who maintain the add-in.

### How it works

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

### Lint and tests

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

The example block in the Quick start is checked by `excel/tests/docs.test.ts`. The test runs `excel/examples/example.ts` and compares each output line with the block. It also runs each formula in the Functions section through the same wrapper code (`excel/tests/page_replay.ts`) and compares the result with the text block after it. An Excel cell cannot run in the gate, so the replay stands for it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
