# @ricemath/teos10

This package calculates TEOS-10 seawater and ice thermodynamic properties, for example density, conservative temperature, freezing temperature and buoyancy frequency.
Every number comes from the packaged `teos10.wasm` file, which is built from the Rust crate `ricemath-teos10`.
The JavaScript wrapper only loads the file and converts the calls.

## Install

```sh
npm install @ricemath/teos10
```

Use Node 22 or later.
The package is an ES module only.
It has no dependencies.

## Example (Node)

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

## Example (browser)

The call `load()` with no argument finds `teos10.wasm` next to `teos10.js`.
A browser loads that file with `fetch`.
A bundler can move the file.
Then fetch the file yourself and pass the bytes, or pass a compiled `WebAssembly.Module`:

```js
import { load } from "@ricemath/teos10";

const bytes = await (await fetch("/assets/teos10.wasm")).arrayBuffer();
const teos10 = await load(bytes);
// Or: const teos10 = await load(await WebAssembly.compile(bytes));
```

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
The objects `f64` and `f32` have the same members.
The `f32` object rounds each input to f32.

| Member | One line |
|---|---|
| `call(name, args)` | Call a module function by its snake_case name. Returns a `Float64Array`. |
| `srFromSp`, `spFromSr`, `saFromSp`, `spFromSa` | Convert between Practical, Reference and Absolute Salinity. |
| `rhoT`, `specvolT`, `alphaWrtT`, `betaConstT`, `kappaT`, `kappaConstT`, `soundSpeedT`, `gibbs` | Density, specific volume, expansion and compressibility, sound speed and Gibbs function from SA, in-situ t and p. |
| `rho`, `specvol`, `alpha`, `beta`, `soundSpeed` | The same properties from SA, CT and p. |
| `sigma0`, `sigma1`, `sigma2`, `sigma3`, `sigma4` | Potential density anomaly at 0, 1000, 2000, 3000 and 4000 dbar. |
| `ptFromT`, `pt0FromT`, `ptFromCt`, `ctFromPt`, `ctFromT`, `tFromCt` | Convert between in-situ, potential and conservative temperature. |
| `potEnthalpyFromPt`, `entropyFromPt`, `ptFromEntropy`, `entropyFromCt`, `ctFromEntropy`, `ctFromEnthalpy` | Potential enthalpy, entropy and enthalpy conversions. |
| `ctFirstDerivatives`, `ctFirstDerivativesWrtT`, `ptFirstDerivatives` | First derivatives of conservative and potential temperature. |
| `entropyT`, `enthalpyT`, `internalEnergyT`, `cpT`, `chemPotentialWaterT`, `chemPotentialRelativeT`, `dilutionCoefficientT` | Seawater energy and chemical-potential properties. |
| `tFreezing`, `ctFreezing` | Freezing temperature of seawater. |
| `nSquared`, `nSquaredProfile` | Buoyancy frequency squared of a bottle pair, and of a profile with `n2` and `pMid`. |
| `entropyIce`, `enthalpyIce`, `internalEnergyIce`, `cpIce`, `specvolIce`, `rhoIce`, `gibbsIce`, `helmholtzEnergyIce`, `chemPotentialWaterIce` | Ice properties from t and p. |
| `alphaWrtTIce`, `kappaTIce`, `kappaIce`, `soundSpeedIce`, `adiabaticLapseRateIce`, `pressureCoefficientIce` | Ice expansion, compressibility, sound speed and related coefficients. |
| `ptFromTIce`, `pt0FromTIce`, `tFromPt0Ice` | Potential temperature of ice. |

## Errors

A nonzero status of the module throws `Teos10Error`.
Its fields are `name`, `code`, `kind`, `kindName`, `position`, `field` and `reason`.
The field `kind` is `code & 255`.
The field `position` is `(code >> 8) - 1`: the zero-based argument position, or -1.
The object `KIND` names the kinds: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NO_CONVERGENCE` 3, `NULL_POINTER` 4, `PANIC` 5, `UNKNOWN_ERROR` 6 and `BAD_CALL` 100.
An unknown name, a wrong argument count or unequal profile lengths throw code 100 (`BAD_CALL`).
A Rust panic traps as a `WebAssembly.RuntimeError`.

## Numbers and accuracy

All values are JavaScript numbers.
The `f64` object returns double-precision results.
The `f32` object returns f32 values, represented exactly as JavaScript numbers.
Absolute Salinity, Reference Salinity and salinity anomalies are in g/kg.
Practical Salinity has no unit.
Temperature is in degrees C (ITS-90).
Sea pressure is in dbar, which is absolute pressure minus 10.1325 dbar.
Density is in kg/m^3, specific energy in J/kg, sound speed in m/s, gravity in m/s^2 and buoyancy frequency squared in 1/s^2.
Pressure derivatives are per Pa.
The results of the `f64` and `f32` objects have the same bits as the native build of the crate on the fixture rows of the repository.

## Documentation

The functions, the units and the errors are in https://github.com/ricemath/ricemath-teos10/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` in the package.
