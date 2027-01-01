# teos10, for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-teos10/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-teos10/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-teos10/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-teos10/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-teos10/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-teos10/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-teos10/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-teos10/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-teos10/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-teos10/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-teos10/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-teos10/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-teos10/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-teos10/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-teos10/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-teos10/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-teos10/blob/main/cobol/README.md)

This package lets a Swift 6 program on Linux call the teos10 library: the TEOS-10 formulas for seawater and ice. It is a thin layer over the C library of this project. The Swift code calls the C functions, and it calculates nothing itself.

This release is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

## Install

You build the C library with cargo first, then you use the `swift/` folder as a path dependency.

1. Build the C library. In the folder of this project, run:

```text
cargo build --release -p ricemath-teos10-capi
```

   This makes `target/release/libricemath_teos10_capi.so`.

2. In the `Package.swift` of your program, add the folder as a path dependency. The path must lead to the `swift/` folder of this project:

```swift
dependencies: [
    .package(path: "../ricemath-teos10/swift"),
],
targets: [
    .executableTarget(
        name: "MyProgram",
        dependencies: [.product(name: "RiceMathTeos10", package: "swift")]
    ),
]
```

3. Tell the linker where the C library is. Use the same path for the run time search path:

```text
swift build -Xlinker -L../ricemath-teos10/target/release -Xlinker -rpath -Xlinker $PWD/../ricemath-teos10/target/release
```

The package has no other dependency. The manifest has no `unsafeFlags`. The package is not on a package index: use it from the folder.

## Example

This program calls `rhoT` and prints the result. It then calls the same function with a standard deviation for each input, and it makes an error on purpose.

```swift
import RiceMathTeos10

do {
    let rho = try Teos10.rhoT(35.0, 10.0, 1000.0)
    print("density: \(rho) kg/m^3")

    let sa = Measured(value: 35.0, stdDev: 0.1)
    let t = Measured(value: 10.0, stdDev: 0.05)
    let p = Measured(value: 1000.0, stdDev: 1.0)
    let m = try Teos10.rhoT(sa, t, p)
    let spread = Double(Int(m.stdDev * 1e6)) / 1e6
    print("density: \(m.value) +/- \(spread) kg/m^3, note: \(m.note?.text ?? "none")")

    _ = try Teos10.rhoT(-1.0, 10.0, 0.0)
} catch let error as Teos10Error {
    print("\(error.kind) in \(error.field): \(error.reason)")
}
```

Output:

```text
density: 1031.305621388466 kg/m^3
density: 1031.305621388466 +/- 0.077741 kg/m^3, note: none
invalidInput in sa: must be finite and at least 0
```

Salinity is 35 g/kg, temperature is 10 degrees C and pressure is 1000 dbar. The standard deviations of the inputs are 0.1 g/kg, 0.05 degrees C and 1 dbar.

## Number types and results

- Each function has a `Double` form and a `Float` form. Write `35.0` for a `Double` and `Float(35)` for a `Float`. A bare number such as `35.0` picks the `Double` form.
- A function with one result returns a `Double` or a `Float`.
- A function with two or three results returns a `Pair` or a `Triple`. The fields are `first`, `second` and `third`.
- `nSquaredProfile` and `turnerProfile` take arrays of the same length and return `NSquaredProfile` and `TurnerProfile`. The three trapezoid functions take arrays and return an array.
- `gibbs` and `gibbsIce` take the orders of the rates of change as `UInt32`.
- Each result type is `Sendable`. The functions keep no state, so you can call them from more than one thread.

## Errors

A function that rejects its input throws a `Teos10Error`. Read it like this:

```swift
do {
    _ = try Teos10.rhoT(-1.0, 10.0, 0.0)
} catch let error as Teos10Error {
    print(error.kind, error.field, error.reason)
}
```

- `kind`: a `Teos10ErrorKind`: `invalidInput`, `noValue`, `noConvergence`, `nullPointer`, `panic`, `unknownError`, `invalidStdDev`, `stdDevUnavailable` or `bulk`.
- `position`: the zero-based position of the failed argument, or `nil`.
- `field` and `reason`: the name of the failed argument and the reason in plain words.
- `expected`, `found`, `index`, `expectedValue` and `foundValue`: extra numbers, or `nil` when the library gave none.

A call that fails does not stop the program. The package never gives a status code to the caller.

## Results with a standard deviation

A function with `Measured` inputs returns a result with a standard deviation and a note. Make an input with `Measured(value: 35.0, stdDev: 0.1)`. Use `Measured.exact(35.0)` for an input with no uncertainty.

- `value` and `stdDev`: the result and its standard deviation.
- `note`: `nil` when there is nothing to report. A note has a `kind` (`nearLimit` or `unavailable`), a `position` (the zero-based position of the input that the note names) and a `text`.
- A note of kind `nearLimit` means that the value plus or minus 2 standard deviations leaves the range of the function. The result is valid.
- A note of kind `unavailable` means that the result and its standard deviation are NaN.
- A negative standard deviation throws a `Teos10Error` of kind `invalidStdDev`.

The functions with the name `...Propagate` take arrays: `value`, `stdDev` and an optional `correlation` matrix (row by row, `nil` means independent inputs). With `gradient: true` they also return the derivative of each output with respect to each input.

## Bulk calls

`Bulk.call("rho", inputs: [sa, ct, p])` runs one function over columns of numbers. A column with one number is used for every row. A bad row has a NaN result and a status that is not 0. `Bulk.callStats` also returns a `BulkStatistics` value: a summary (count, failed rows, mean, minimum, maximum), the counts below and above each limit, and an optional histogram. The statistics describe the results of the formula, not the uncertainty of the inputs. `Summary.merged(with:)` joins two summaries.

<!-- functions:start -->
## Functions

| Function | Forms | Inputs and units | Result and unit |
| --- | --- | --- | --- |
| `adiabaticLapseRateIce` | `Double`, `Float`, `Measured`, `adiabaticLapseRateIcePropagate` | t (degrees C), p (dbar) | K/Pa |
| `alpha` | `Double`, `Float`, `Measured`, `alphaPropagate` | sa (g/kg), ct (degrees C), p (dbar) | Thermal expansion coefficient in 1/K |
| `alphaOnBeta` | `Double`, `Float`, `Measured`, `alphaOnBetaPropagate` | sa (g/kg), ct (degrees C), p (dbar) | (g/kg)/K |
| `alphaWrtT` | `Double`, `Float`, `Measured`, `alphaWrtTPropagate` | sa (g/kg), t (degrees C), p (dbar) | Thermal expansion coefficient in 1/K |
| `alphaWrtTIce` | `Double`, `Float`, `Measured`, `alphaWrtTIcePropagate` | t (degrees C), p (dbar) | 1/K |
| `beta` | `Double`, `Float`, `Measured`, `betaPropagate` | sa (g/kg), ct (degrees C), p (dbar) | Haline contraction coefficient in kg/g |
| `betaConstT` | `Double`, `Float`, `Measured`, `betaConstTPropagate` | sa (g/kg), t (degrees C), p (dbar) | Haline contraction coefficient in kg/g |
| `chemPotentialRelativeT` | `Double`, `Float`, `Measured`, `chemPotentialRelativeTPropagate` | sa (g/kg), t (degrees C), p (dbar) | Relative chemical potential in J/g |
| `chemPotentialWaterIce` | `Double`, `Float`, `Measured`, `chemPotentialWaterIcePropagate` | t (degrees C), p (dbar) | J/kg |
| `chemPotentialWaterT` | `Double`, `Float`, `Measured`, `chemPotentialWaterTPropagate` | sa (g/kg), t (degrees C), p (dbar) | Chemical potential in J/g |
| `coriolis` | `Double`, `Float`, `Measured`, `coriolisPropagate` | lat (degrees) | see the section |
| `cpIce` | `Double`, `Float`, `Measured`, `cpIcePropagate` | t (degrees C), p (dbar) | J/(kg K) |
| `cpT` | `Double`, `Float`, `Measured`, `cpTPropagate` | sa (g/kg), t (degrees C), p (dbar) | Isobaric heat capacity in J/(kg K) |
| `ctFirstDerivatives` | `Double`, `Float`, `Measured`, `ctFirstDerivativesPropagate` | sa (g/kg), pt (degrees C) | K per (g/kg) and K per K |
| `ctFirstDerivativesWrtT` | `Double`, `Float`, `Measured`, `ctFirstDerivativesWrtTPropagate` | sa (g/kg), t (degrees C), p (dbar) | K per (g/kg), K per K and K per Pa |
| `ctFreezing` | `Double`, `Float`, `Measured`, `ctFreezingPropagate` | sa (g/kg), p (dbar) | Freezing Conservative Temperature in degrees C |
| `ctFreezingAir` | `Double`, `Float`, `Measured`, `ctFreezingAirPropagate` | sa (g/kg), p (dbar), saturation_fraction (no unit) | Freezing Conservative Temperature in degrees C |
| `ctFreezingFirstDerivatives` | `Double`, `Float`, `Measured`, `ctFreezingFirstDerivativesPropagate` | sa (g/kg), p (dbar) | K per (g/kg) and K per Pa, in that order |
| `ctFromEnthalpy` | `Double`, `Float`, `Measured`, `ctFromEnthalpyPropagate` | sa (g/kg), h (J/kg), p (dbar) | degrees C |
| `ctFromEntropy` | `Double`, `Float`, `Measured`, `ctFromEntropyPropagate` | sa (g/kg), entropy (J/(kg K)) | degrees C |
| `ctFromPt` | `Double`, `Float`, `Measured`, `ctFromPtPropagate` | sa (g/kg), pt (degrees C) | Conservative Temperature in degrees C |
| `ctFromT` | `Double`, `Float`, `Measured`, `ctFromTPropagate` | sa (g/kg), t (degrees C), p (dbar) | Conservative Temperature in degrees C |
| `ctMaxdensity` | `Double`, `Float`, `Measured`, `ctMaxdensityPropagate` | sa (g/kg), p (dbar) | degrees C |
| `dilutionCoefficientT` | `Double`, `Float`, `Measured`, `dilutionCoefficientTPropagate` | sa (g/kg), t (degrees C), p (dbar) | Dilution coefficient in J/g |
| `dynamicEnthalpy` | `Double`, `Float`, `Measured`, `dynamicEnthalpyPropagate` | sa (g/kg), ct (degrees C), p (dbar) | J/kg |
| `enthalpy` | `Double`, `Float`, `Measured`, `enthalpyPropagate` | sa (g/kg), ct (degrees C), p (dbar) | see the section |
| `enthalpyIce` | `Double`, `Float`, `Measured`, `enthalpyIcePropagate` | t (degrees C), p (dbar) | J/kg |
| `enthalpyT` | `Double`, `Float`, `Measured`, `enthalpyTPropagate` | sa (g/kg), t (degrees C), p (dbar) | Specific enthalpy in J/kg |
| `entropyFromCt` | `Double`, `Float`, `Measured`, `entropyFromCtPropagate` | sa (g/kg), ct (degrees C) | J/(kg K) |
| `entropyFromPt` | `Double`, `Float`, `Measured`, `entropyFromPtPropagate` | sa (g/kg), pt (degrees C) | J/(kg K) |
| `entropyIce` | `Double`, `Float`, `Measured`, `entropyIcePropagate` | t (degrees C), p (dbar) | J/(kg K) |
| `entropyT` | `Double`, `Float`, `Measured`, `entropyTPropagate` | sa (g/kg), t (degrees C), p (dbar) | Specific entropy in J/(kg K) |
| `frazilProperties` | `Double`, `Float`, `Measured`, `frazilPropertiesPropagate` | sa_bulk (see the section), h_bulk (see the section), p (dbar) | see the section |
| `frazilPropertiesPotential` | `Double`, `Float`, `Measured`, `frazilPropertiesPotentialPropagate` | sa_bulk (see the section), h_pot_bulk (see the section), p (dbar) | see the section |
| `frazilRatiosAdiabatic` | `Double`, `Float`, `Measured`, `frazilRatiosAdiabaticPropagate` | sa (g/kg), p (dbar), w_ih (see the section) | see the section |
| `geoStrfDynHeightTrapz` | `Double`, `Float` | arrays sa (g/kg), ct (degrees C), p (dbar) | see the section |
| `geoStrfMontgomeryTrapz` | `Double`, `Float` | arrays sa (g/kg), ct (degrees C), p (dbar) | see the section |
| `geostrophicVelocity` | `Double`, `Float`, `Measured`, `geostrophicVelocityPropagate` | strf_a (see the section), strf_b (see the section), distance (m), lat (degrees) | see the section |
| `gibbs` | `Double`, `Float`, `Measured`, `gibbsPropagate` | ns (order), nt (order), np (order), sa (g/kg), t (degrees C), p (dbar) | The Gibbs energy in J/kg, or the chosen rate of change |
| `gibbsIce` | `Double`, `Float`, `Measured`, `gibbsIcePropagate` | nt (order), np (order), t (degrees C), p (dbar) | The Gibbs energy of ice in J/kg, or the chosen rate of ... |
| `grav` | `Double`, `Float`, `Measured`, `gravPropagate` | lat (degrees), z (m) | see the section |
| `helmholtzEnergyIce` | `Double`, `Float`, `Measured`, `helmholtzEnergyIcePropagate` | t (degrees C), p (dbar) | J/kg |
| `internalEnergy` | `Double`, `Float`, `Measured`, `internalEnergyPropagate` | sa (g/kg), ct (degrees C), p (dbar) | see the section |
| `internalEnergyIce` | `Double`, `Float`, `Measured`, `internalEnergyIcePropagate` | t (degrees C), p (dbar) | J/kg |
| `internalEnergyT` | `Double`, `Float`, `Measured`, `internalEnergyTPropagate` | sa (g/kg), t (degrees C), p (dbar) | Specific internal energy in J/kg |
| `kappa` | `Double`, `Float`, `Measured`, `kappaPropagate` | sa (g/kg), ct (degrees C), p (dbar) | see the section |
| `kappaConstT` | `Double`, `Float`, `Measured`, `kappaConstTPropagate` | sa (g/kg), t (degrees C), p (dbar) | Isothermal compressibility in 1/Pa |
| `kappaIce` | `Double`, `Float`, `Measured`, `kappaIcePropagate` | t (degrees C), p (dbar) | 1/Pa |
| `kappaT` | `Double`, `Float`, `Measured`, `kappaTPropagate` | sa (g/kg), t (degrees C), p (dbar) | Isentropic compressibility in 1/Pa |
| `kappaTIce` | `Double`, `Float`, `Measured`, `kappaTIcePropagate` | t (degrees C), p (dbar) | 1/Pa |
| `latentheatMelting` | `Double`, `Float`, `Measured`, `latentheatMeltingPropagate` | sa (g/kg), p (dbar) | see the section |
| `meltingIceEquilibriumSaCtRatio` | `Double`, `Float`, `Measured`, `meltingIceEquilibriumSaCtRatioPropagate` | sa (g/kg), p (dbar) | see the section |
| `meltingIceIntoSeawater` | `Double`, `Float`, `Measured`, `meltingIceIntoSeawaterPropagate` | sa (g/kg), ct (degrees C), p (dbar), w_ih (see the section), t_ih (see the section) | see the section |
| `meltingIceSaCtRatio` | `Double`, `Float`, `Measured`, `meltingIceSaCtRatioPropagate` | sa (g/kg), ct (degrees C), p (dbar), t_ih (see the section) | see the section |
| `nSquared` | `Double`, `Float`, `Measured`, `nSquaredPropagate` | sa1 (g/kg), ct1 (degrees C), p1 (dbar), sa2 (g/kg), ct2 (degrees C), p2 (dbar), grav (m/s^2) | The squared buoyancy frequency in 1/s^2 |
| `nSquaredProfile` | `Double`, `Float` | arrays sa (g/kg), ct (degrees C), p (dbar) | Nothing. It writes the stability of each pair into `n2` ... |
| `potEnthalpyFromPt` | `Double`, `Float`, `Measured`, `potEnthalpyFromPtPropagate` | sa (g/kg), pt (degrees C) | Potential enthalpy in J/kg |
| `potEnthalpyIceFreezing` | `Double`, `Float`, `Measured`, `potEnthalpyIceFreezingPropagate` | sa (g/kg), p (dbar) | see the section |
| `pressureCoefficientIce` | `Double`, `Float`, `Measured`, `pressureCoefficientIcePropagate` | t (degrees C), p (dbar) | Pa/K |
| `pressureFreezingCt` | `Double`, `Float`, `Measured`, `pressureFreezingCtPropagate` | sa (g/kg), ct (degrees C) | see the section |
| `pt0FromT` | `Double`, `Float`, `Measured`, `pt0FromTPropagate` | sa (g/kg), t (degrees C), p (dbar) | Potential temperature at sea pressure 0, in degrees C |
| `pt0FromTIce` | `Double`, `Float`, `Measured`, `pt0FromTIcePropagate` | t (degrees C), p (dbar) | degrees C |
| `ptFirstDerivatives` | `Double`, `Float`, `Measured`, `ptFirstDerivativesPropagate` | sa (g/kg), ct (degrees C) | K per (g/kg) and K per K |
| `ptFromCt` | `Double`, `Float`, `Measured`, `ptFromCtPropagate` | sa (g/kg), ct (degrees C) | Potential temperature in degrees C |
| `ptFromEntropy` | `Double`, `Float`, `Measured`, `ptFromEntropyPropagate` | sa (g/kg), entropy (J/(kg K)) | degrees C |
| `ptFromT` | `Double`, `Float`, `Measured`, `ptFromTPropagate` | sa (g/kg), t (degrees C), p (dbar), p_ref (dbar) | Potential temperature in degrees C |
| `ptFromTIce` | `Double`, `Float`, `Measured`, `ptFromTIcePropagate` | t (degrees C), p (dbar), p_ref (dbar) | degrees C |
| `rho` | `Double`, `Float`, `Measured`, `rhoPropagate` | sa (g/kg), ct (degrees C), p (dbar) | Density in kg/m^3 |
| `rhoIce` | `Double`, `Float`, `Measured`, `rhoIcePropagate` | t (degrees C), p (dbar) | Density in kg/m^3 |
| `rhoT` | `Double`, `Float`, `Measured`, `rhoTPropagate` | sa (g/kg), t (degrees C), p (dbar) | Density in kg/m^3 |
| `saFreezingFromCt` | `Double`, `Float`, `Measured`, `saFreezingFromCtPropagate` | ct (degrees C), p (dbar) | see the section |
| `saFreezingFromT` | `Double`, `Float`, `Measured`, `saFreezingFromTPropagate` | t (degrees C), p (dbar) | see the section |
| `saFromRho` | `Double`, `Float`, `Measured`, `saFromRhoPropagate` | rho (see the section), ct (degrees C), p (dbar) | see the section |
| `saFromSp` | `Double`, `Float`, `Measured`, `saFromSpPropagate` | sp (no unit), delta_sa (g/kg) | Absolute Salinity in g/kg |
| `sigma0` | `Double`, `Float`, `Measured`, `sigma0Propagate` | sa (g/kg), ct (degrees C) | Potential density anomaly in kg/m^3 |
| `sigma1` | `Double`, `Float`, `Measured`, `sigma1Propagate` | sa (g/kg), ct (degrees C) | kg/m^3 |
| `sigma2` | `Double`, `Float`, `Measured`, `sigma2Propagate` | sa (g/kg), ct (degrees C) | kg/m^3 |
| `sigma3` | `Double`, `Float`, `Measured`, `sigma3Propagate` | sa (g/kg), ct (degrees C) | kg/m^3 |
| `sigma4` | `Double`, `Float`, `Measured`, `sigma4Propagate` | sa (g/kg), ct (degrees C) | kg/m^3 |
| `soundSpeed` | `Double`, `Float`, `Measured`, `soundSpeedPropagate` | sa (g/kg), ct (degrees C), p (dbar) | Sound speed in m/s |
| `soundSpeedIce` | `Double`, `Float`, `Measured`, `soundSpeedIcePropagate` | t (degrees C), p (dbar) | m/s |
| `soundSpeedT` | `Double`, `Float`, `Measured`, `soundSpeedTPropagate` | sa (g/kg), t (degrees C), p (dbar) | Sound speed in m/s |
| `spFromSa` | `Double`, `Float`, `Measured`, `spFromSaPropagate` | sa (g/kg), delta_sa (g/kg) | Practical Salinity, with no unit |
| `spFromSr` | `Double`, `Float`, `Measured`, `spFromSrPropagate` | sr (g/kg) | Practical Salinity, with no unit |
| `specvol` | `Double`, `Float`, `Measured`, `specvolPropagate` | sa (g/kg), ct (degrees C), p (dbar) | Specific volume in m^3/kg |
| `specvolAnomStandard` | `Double`, `Float`, `Measured`, `specvolAnomStandardPropagate` | sa (g/kg), ct (degrees C), p (dbar) | see the section |
| `specvolIce` | `Double`, `Float`, `Measured`, `specvolIcePropagate` | t (degrees C), p (dbar) | m^3/kg |
| `specvolT` | `Double`, `Float`, `Measured`, `specvolTPropagate` | sa (g/kg), t (degrees C), p (dbar) | Specific volume in m^3/kg |
| `srFromSp` | `Double`, `Float`, `Measured`, `srFromSpPropagate` | sp (no unit) | Reference Salinity in g/kg |
| `stabilityRatio` | `Double`, `Float`, `Measured`, `stabilityRatioPropagate` | sa1 (g/kg), ct1 (degrees C), p1 (dbar), sa2 (g/kg), ct2 (degrees C), p2 (dbar) | see the section |
| `tFreezing` | `Double`, `Float`, `Measured`, `tFreezingPropagate` | sa (g/kg), p (dbar) | Freezing temperature in degrees C |
| `tFreezingAir` | `Double`, `Float`, `Measured`, `tFreezingAirPropagate` | sa (g/kg), p (dbar), saturation_fraction (no unit) | Freezing temperature in degrees C |
| `tFreezingDp` | `Double`, `Float`, `Measured`, `tFreezingDpPropagate` | sa (g/kg), p (dbar) | see the section |
| `tFreezingDsa` | `Double`, `Float`, `Measured`, `tFreezingDsaPropagate` | sa (g/kg), p (dbar) | see the section |
| `tFromCt` | `Double`, `Float`, `Measured`, `tFromCtPropagate` | sa (g/kg), ct (degrees C), p (dbar) | In-situ temperature in degrees C |
| `tFromPt0Ice` | `Double`, `Float`, `Measured`, `tFromPt0IcePropagate` | pt0 (degrees C), p (dbar) | degrees C |
| `turnerAngle` | `Double`, `Float`, `Measured`, `turnerAnglePropagate` | sa1 (g/kg), ct1 (degrees C), p1 (dbar), sa2 (g/kg), ct2 (degrees C), p2 (dbar) | see the section |
| `turnerProfile` | `Double`, `Float` | arrays sa (g/kg), ct (degrees C), p (dbar) | see the section |
| `Bulk.call` | `Double` columns | one array of values for each input (units as the function) | one array for each result, and a status for each row |
| `Bulk.callStats` | `Double` columns | as `Bulk.call` | the same, and a `BulkStatistics` value (count, mean, minimum, maximum, limits, histogram) |
| `Summary.merged(with:)` | `Summary` | two summaries | one summary of the joined input |

Not in this language: gibbs_propagate, gibbs_u

### adiabaticLapseRateIce

**In plain words:** The adiabatic lapse rate of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** K/Pa.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.adiabatic_lapse_rate_ice(-10.0, 100.0)` gives `2.1916919642606466e-08`.


**In COBOL:** `CALL "rm_teos10_adiabatic_lapse_rate_ice"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-ADIABATIC-LAPSE-RATE-ICE-U`, using `rm_teos10_adiabatic_lapse_rate_ice_propagate`; see [the COBOL call forms](../../cobol/README.md#adiabatic_lapse_rate_ice).

**In Swift:** `Teos10.adiabaticLapseRateIce(_ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.adiabaticLapseRateIcePropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### alpha

**In plain words:** Tells you how much the water expands when its Conservative Temperature rises.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Thermal expansion coefficient in 1/K.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Swift:** `Teos10.alpha(_ sa: Double, _ ct: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.alphaPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### alphaOnBeta

**In plain words:** The ratio of thermal expansion to haline contraction.

**Inputs:**

- `sa`: Absolute Salinity in g/kg, finite and greater than 0.
- `ct`: Conservative Temperature in degrees C, finite.
- `p`: Sea pressure in dbar, finite and at least 0.

**Result:** (g/kg)/K.

**In COBOL:** `CALL "rm_teos10_alpha_on_beta"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-ALPHA-ON-BETA-U`, using `rm_teos10_alpha_on_beta_propagate`; see [the COBOL call forms](../../cobol/README.md#alpha_on_beta).

**In Swift:** `Teos10.alphaOnBeta(_ sa: Double, _ ct: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.alphaOnBetaPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### alphaWrtT

**In plain words:** Tells you how much the water expands when it gets warmer.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Thermal expansion coefficient in 1/K.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In Swift:** `Teos10.alphaWrtT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.alphaWrtTPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### alphaWrtTIce

**In plain words:** The thermal expansion coefficient of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** 1/K.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.alpha_wrt_t_ice(-10.0, 100.0)` gives `0.00015471477117556587`.


**In COBOL:** `CALL "rm_teos10_alpha_wrt_t_ice"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-ALPHA-WRT-T-ICE-U`, using `rm_teos10_alpha_wrt_t_ice_propagate`; see [the COBOL call forms](../../cobol/README.md#alpha_wrt_t_ice).

**In Swift:** `Teos10.alphaWrtTIce(_ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.alphaWrtTIcePropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### beta

**In plain words:** Tells you how much the water shrinks when you add salt and keep Conservative Temperature constant.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Haline contraction coefficient in kg/g.

**It fails when:** an input is not a finite number, `sa` is 0 or below, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Swift:** `Teos10.beta(_ sa: Double, _ ct: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.betaPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### betaConstT

**In plain words:** Tells you how much the water shrinks when you add salt.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Haline contraction coefficient in kg/g.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In Swift:** `Teos10.betaConstT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.betaConstTPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### chemPotentialRelativeT

**In plain words:** Tells you the chemical potential of the salt relative to the water.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Relative chemical potential in J/g.

**It fails when:** an input is not a finite number, `sa` is 0 or below, or `p` is below 0; or the result is too large for the number type.

**In Swift:** `Teos10.chemPotentialRelativeT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.chemPotentialRelativeTPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### chemPotentialWaterIce

**In plain words:** The chemical potential of water in ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** J/kg.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.chem_potential_water_ice(-10.0, 100.0)` gives `-11404.54532120179`.


**In COBOL:** `CALL "rm_teos10_chem_potential_water_ice"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-CHEM-POTENTIAL-WATER-ICE-U`, using `rm_teos10_chem_potential_water_ice_propagate`; see [the COBOL call forms](../../cobol/README.md#chem_potential_water_ice).

**In Swift:** `Teos10.chemPotentialWaterIce(_ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.chemPotentialWaterIcePropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### chemPotentialWaterT

**In plain words:** Tells you the chemical potential of the water itself in seawater.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Chemical potential in J/g.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In Swift:** `Teos10.chemPotentialWaterT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.chemPotentialWaterTPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### coriolis



**In Swift:** `Teos10.coriolis(_ lat: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.coriolisPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### cpIce

**In plain words:** The isobaric heat capacity of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** J/(kg K).
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.cp_ice(-10.0, 100.0)` gives `2022.945436767887`.


**In COBOL:** `CALL "rm_teos10_cp_ice"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-CP-ICE-U`, using `rm_teos10_cp_ice_propagate`; see [the COBOL call forms](../../cobol/README.md#cp_ice).

**In Swift:** `Teos10.cpIce(_ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.cpIcePropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### cpT

**In plain words:** Tells you how much heat 1 kg of water takes in to warm up by 1 degree at a constant pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isobaric heat capacity in J/(kg K).

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In Swift:** `Teos10.cpT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.cpTPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### ctFirstDerivatives

**In plain words:** The two first derivatives of Conservative Temperature with Absolute Salinity and potential temperature.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `pt`: potential temperature in degrees C. Finite.
**Result:** K per (g/kg) and K per K.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.ct_first_derivatives(35.0, 10.0)` gives `(-0.018425761797586742, 0.9997670190831555)`.


**In COBOL:** `CALL "rm_teos10_ct_first_derivatives"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-CT-FIRST-DERIVATIVES-U`, using `rm_teos10_ct_first_derivatives_propagate`; see [the COBOL call forms](../../cobol/README.md#ct_first_derivatives).

**In Swift:** `Teos10.ctFirstDerivatives(_ sa: Double, _ pt: Double) throws -> Pair<Double>`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.ctFirstDerivativesPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### ctFirstDerivativesWrtT

**In plain words:** The three first derivatives of Conservative Temperature with Absolute Salinity, in-situ temperature and pressure.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** K per (g/kg), K per K and K per Pa.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.ct_first_derivatives_wrt_t(35.0, 10.0, 100.0)` gives `(-0.018554574394478277, 0.9990360999793452, -1.1591780116862879e-08)`.


**In COBOL:** `CALL "rm_teos10_ct_first_derivatives_wrt_t"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-CT-FIRST-DERIVATIVES-WRT-T-U`, using `rm_teos10_ct_first_derivatives_wrt_t_propagate`; see [the COBOL call forms](../../cobol/README.md#ct_first_derivatives_wrt_t).

**In Swift:** `Teos10.ctFirstDerivativesWrtT(_ sa: Double, _ t: Double, _ p: Double) throws -> Triple<Double>`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.ctFirstDerivativesWrtTPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### ctFreezing

**In plain words:** Tells you the freezing point of seawater as a Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Freezing Conservative Temperature in degrees C.

**It fails when:** `sa` or `p` is not a finite number or is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Swift:** `Teos10.ctFreezing(_ sa: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.ctFreezingPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### ctFreezingAir

**In plain words:** The same freezing point as a Conservative Temperature. Plain call: `ct_freezing_air(sa, p, 1.0)`.

**Inputs:** as `t_freezing_air`.

**Result:** Freezing Conservative Temperature in degrees C.

**It fails when:** as `t_freezing_air`.

**In Swift:** `Teos10.ctFreezingAir(_ sa: Double, _ p: Double, _ saturationFraction: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.ctFreezingAirPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### ctFreezingFirstDerivatives

**In plain words:** The derivatives of the Conservative freezing temperature with respect to salinity and pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg, finite and at least 0.
- `p`: Sea pressure in dbar, finite and at least 0.

**Result:** K per (g/kg) and K per Pa, in that order.

**In COBOL:** `CALL "rm_teos10_ct_freezing_first_derivatives"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-CT-FREEZING-FIRST-DERIVATIVES-U`, using `rm_teos10_ct_freezing_first_derivatives_propagate`; see [the COBOL call forms](../../cobol/README.md#ct_freezing_first_derivatives).

**In Swift:** `Teos10.ctFreezingFirstDerivatives(_ sa: Double, _ p: Double) throws -> Pair<Double>`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.ctFreezingFirstDerivativesPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### ctFromEnthalpy

**In plain words:** The Conservative Temperature from specific enthalpy.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `h`: specific enthalpy in J/kg. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** degrees C.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.ct_from_enthalpy(35.0, 40000.0, 100.0)` gives `9.776469045755055`.


**In COBOL:** `CALL "rm_teos10_ct_from_enthalpy"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-CT-FROM-ENTHALPY-U`, using `rm_teos10_ct_from_enthalpy_propagate`; see [the COBOL call forms](../../cobol/README.md#ct_from_enthalpy).

**In Swift:** `Teos10.ctFromEnthalpy(_ sa: Double, _ h: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.ctFromEnthalpyPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### ctFromEntropy

**In plain words:** The Conservative Temperature from specific entropy.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `entropy`: specific entropy in J/(kg K). Finite.
**Result:** degrees C.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.ct_from_entropy(35.0, 300.0)` gives `21.316560267327095`.


**In COBOL:** `CALL "rm_teos10_ct_from_entropy"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-CT-FROM-ENTROPY-U`, using `rm_teos10_ct_from_entropy_propagate`; see [the COBOL call forms](../../cobol/README.md#ct_from_entropy).

**In Swift:** `Teos10.ctFromEntropy(_ sa: Double, _ entropy: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.ctFromEntropyPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### ctFromPt

**In plain words:** Changes potential temperature into Conservative Temperature. Use Conservative Temperature when you track heat in the ocean.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `pt`: potential temperature in degrees C. Any finite number.

**Result:** Conservative Temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0; or the result is too large for the number type.

**In Swift:** `Teos10.ctFromPt(_ sa: Double, _ pt: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.ctFromPtPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### ctFromT

**In plain words:** Changes the temperature that you measure into Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Conservative Temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Swift:** `Teos10.ctFromT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.ctFromTPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### ctMaxdensity

**In plain words:** The Conservative Temperature at maximum density.

**Inputs:**

- `sa`: Absolute Salinity in g/kg, finite and at least 0.
- `p`: Sea pressure in dbar, finite and at least 0.

**Result:** degrees C.

**In COBOL:** `CALL "rm_teos10_ct_maxdensity"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-CT-MAXDENSITY-U`, using `rm_teos10_ct_maxdensity_propagate`; see [the COBOL call forms](../../cobol/README.md#ct_maxdensity).

**In Swift:** `Teos10.ctMaxdensity(_ sa: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.ctMaxdensityPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### dilutionCoefficientT

**In plain words:** Tells you how the chemical potential of the water changes when you add salt.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Dilution coefficient in J/g.

**It fails when:** an input is not a finite number, `sa` is 0 or below, or `p` is below 0; or the result is too large for the number type.

**In Swift:** `Teos10.dilutionCoefficientT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.dilutionCoefficientTPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### dynamicEnthalpy

**In plain words:** The specific enthalpy minus the potential enthalpy.

**Inputs:**

- `sa`: Absolute Salinity in g/kg, finite and at least 0.
- `ct`: Conservative Temperature in degrees C, finite.
- `p`: Sea pressure in dbar, finite and at least 0.

**Result:** J/kg.

**In COBOL:** `CALL "rm_teos10_dynamic_enthalpy"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-DYNAMIC-ENTHALPY-U`, using `rm_teos10_dynamic_enthalpy_propagate`; see [the COBOL call forms](../../cobol/README.md#dynamic_enthalpy).

**In Swift:** `Teos10.dynamicEnthalpy(_ sa: Double, _ ct: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.dynamicEnthalpyPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### enthalpy



**In Swift:** `Teos10.enthalpy(_ sa: Double, _ ct: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.enthalpyPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### enthalpyIce

**In plain words:** The specific enthalpy of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** J/kg.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.enthalpy_ice(-10.0, 100.0)` gives `-352914.1648305413`.


**In COBOL:** `CALL "rm_teos10_enthalpy_ice"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-ENTHALPY-ICE-U`, using `rm_teos10_enthalpy_ice_propagate`; see [the COBOL call forms](../../cobol/README.md#enthalpy_ice).

**In Swift:** `Teos10.enthalpyIce(_ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.enthalpyIcePropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### enthalpyT

**In plain words:** Tells you the heat content of the water at its pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific enthalpy in J/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In Swift:** `Teos10.enthalpyT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.enthalpyTPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### entropyFromCt

**In plain words:** The specific entropy from Conservative Temperature.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `ct`: Conservative Temperature in degrees C. Finite.
**Result:** J/(kg K).
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.entropy_from_ct(35.0, 10.0)` gives `143.56694012765777`.


**In COBOL:** `CALL "rm_teos10_entropy_from_ct"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-ENTROPY-FROM-CT-U`, using `rm_teos10_entropy_from_ct_propagate`; see [the COBOL call forms](../../cobol/README.md#entropy_from_ct).

**In Swift:** `Teos10.entropyFromCt(_ sa: Double, _ ct: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.entropyFromCtPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### entropyFromPt

**In plain words:** The specific entropy from potential temperature.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `pt`: potential temperature in degrees C. Finite.
**Result:** J/(kg K).
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.entropy_from_pt(35.0, 10.0)` gives `143.4662072467082`.


**In COBOL:** `CALL "rm_teos10_entropy_from_pt"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-ENTROPY-FROM-PT-U`, using `rm_teos10_entropy_from_pt_propagate`; see [the COBOL call forms](../../cobol/README.md#entropy_from_pt).

**In Swift:** `Teos10.entropyFromPt(_ sa: Double, _ pt: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.entropyFromPtPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### entropyIce

**In plain words:** The specific entropy of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** J/(kg K).
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.entropy_ice(-10.0, 100.0)` gives `-1297.7754874001123`.


**In COBOL:** `CALL "rm_teos10_entropy_ice"` uses COMP-2 scalar inputs BY VALUE and results BY REFERENCE. The uncertain entry is `RM-ENTROPY-ICE-U`, using `rm_teos10_entropy_ice_propagate`; see [the COBOL call forms](../../cobol/README.md#entropy_ice).

**In Swift:** `Teos10.entropyIce(_ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.entropyIcePropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### entropyT

**In plain words:** Tells you the entropy of the water. Entropy is a measure of the heat that the water cannot turn into work.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific entropy in J/(kg K).

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In Swift:** `Teos10.entropyT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.entropyTPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### frazilProperties



**In Swift:** `Teos10.frazilProperties(_ saBulk: Double, _ hBulk: Double, _ p: Double) throws -> Triple<Double>`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.frazilPropertiesPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### frazilPropertiesPotential



**In Swift:** `Teos10.frazilPropertiesPotential(_ saBulk: Double, _ hPotBulk: Double, _ p: Double) throws -> Triple<Double>`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.frazilPropertiesPotentialPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### frazilRatiosAdiabatic



**In Swift:** `Teos10.frazilRatiosAdiabatic(_ sa: Double, _ p: Double, _ wIh: Double) throws -> Triple<Double>`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.frazilRatiosAdiabaticPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### geoStrfDynHeightTrapz



**In Swift:** `Teos10.geoStrfDynHeightTrapz(_ sa: [Double], _ ct: [Double], _ p: [Double], ...)`

### geoStrfMontgomeryTrapz



**In Swift:** `Teos10.geoStrfMontgomeryTrapz(_ sa: [Double], _ ct: [Double], _ p: [Double], ...)`

### geostrophicVelocity



**In Swift:** `Teos10.geostrophicVelocity(_ strfA: Double, _ strfB: Double, _ distance: Double, _ lat: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.geostrophicVelocityPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### gibbs

**In plain words:** Gives the Gibbs energy of seawater, or one of its rates of change. You need it when you want a property that has no function of its own.

**Inputs:**

- `ns`, `nt`, `np`: how many times to take the rate of change with respect to salinity, temperature and pressure. Whole numbers; `ns + nt + np` is at most 2.
- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** The Gibbs energy in J/kg, or the chosen rate of change.

**It fails when:** `ns + nt + np` is more than 2; an input is not a finite number; `sa` or `p` is below 0; `sa` is 0 and `ns` is 1 or more; or the result is too large for the number type.

**In Swift:** `Teos10.gibbs(_ ns: UInt32, _ nt: UInt32, _ np: UInt32, _ sa: Double, _ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.gibbsPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### gibbsIce

**In plain words:** Gives the Gibbs energy of ice, or one of its rates of change. You need it for a property of ice that has no function of its own.

**Inputs:**

- `nt`, `np`: how many times to take the rate of change with respect to temperature and pressure. Whole numbers; `nt + np` is at most 2.
- `t`: ice temperature in degrees C (ITS-90). Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** The Gibbs energy of ice in J/kg, or the chosen rate of change.

**It fails when:** `nt + np` is more than 2; `t` is not a finite number; `p` is not finite or is below 0; or the result is too large for the number type.

**In Swift:** `Teos10.gibbsIce(_ nt: UInt32, _ np: UInt32, _ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.gibbsIcePropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### grav



**In Swift:** `Teos10.grav(_ lat: Double, _ z: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.gravPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### helmholtzEnergyIce

**In plain words:** The Helmholtz energy of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** J/kg.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.helmholtz_energy_ice(-10.0, 100.0)` gives `-12603.89004381138`.

**In Swift:** `Teos10.helmholtzEnergyIce(_ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.helmholtzEnergyIcePropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### internalEnergy



**In Swift:** `Teos10.internalEnergy(_ sa: Double, _ ct: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.internalEnergyPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### internalEnergyIce

**In plain words:** The specific internal energy of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** J/kg.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.internal_energy_ice(-10.0, 100.0)` gives `-354113.5095531509`.

**In Swift:** `Teos10.internalEnergyIce(_ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.internalEnergyIcePropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### internalEnergyT

**In plain words:** Tells you the energy that is stored inside the water, without the work of the pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific internal energy in J/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In Swift:** `Teos10.internalEnergyT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.internalEnergyTPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### kappa



**In Swift:** `Teos10.kappa(_ sa: Double, _ ct: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.kappaPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### kappaConstT

**In plain words:** Tells you how much the water shrinks when you squeeze it at a constant temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isothermal compressibility in 1/Pa.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In Swift:** `Teos10.kappaConstT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.kappaConstTPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### kappaIce

**In plain words:** The isentropic compressibility of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** 1/Pa.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.kappa_ice(-10.0, 100.0)` gives `1.1256001892064586e-10`.

**In Swift:** `Teos10.kappaIce(_ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.kappaIcePropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### kappaT

**In plain words:** Tells you how much the water shrinks when you squeeze it fast, so that no heat flows in or out.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isentropic compressibility in 1/Pa.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In Swift:** `Teos10.kappaT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.kappaTPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### kappaTIce

**In plain words:** The isothermal compressibility of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** 1/Pa.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.kappa_t_ice(-10.0, 100.0)` gives `1.1595089012802497e-10`.

**In Swift:** `Teos10.kappaTIce(_ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.kappaTIcePropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### latentheatMelting



**In Swift:** `Teos10.latentheatMelting(_ sa: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.latentheatMeltingPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### meltingIceEquilibriumSaCtRatio



**In Swift:** `Teos10.meltingIceEquilibriumSaCtRatio(_ sa: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.meltingIceEquilibriumSaCtRatioPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### meltingIceIntoSeawater



**In Swift:** `Teos10.meltingIceIntoSeawater(_ sa: Double, _ ct: Double, _ p: Double, _ wIh: Double, _ tIh: Double) throws -> Pair<Double>`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.meltingIceIntoSeawaterPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### meltingIceSaCtRatio



**In Swift:** `Teos10.meltingIceSaCtRatio(_ sa: Double, _ ct: Double, _ p: Double, _ tIh: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.meltingIceSaCtRatioPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### nSquared

**In plain words:** Tells you how stable the layering of the water is between two measurements. A positive number means stable layers.

**Inputs:**

- `sa1`, `sa2`: Absolute Salinity in g/kg at the upper and the lower point. Finite numbers, more than 0.
- `ct1`, `ct2`: Conservative Temperature in degrees C at the two points. Finite numbers.
- `p1`, `p2`: sea pressure in dbar at the two points. `p1` is 0 or more, and `p2` is more than `p1`.
- `grav`: gravity in m/s^2. A finite number, more than 0.

**Result:** The squared buoyancy frequency in 1/s^2.

**It fails when:** an input is not a finite number, `sa1` or `sa2` is 0 or below, `p1` is below 0, `p2` is not more than `p1`, or `grav` is 0 or below; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Swift:** `Teos10.nSquared(_ sa1: Double, _ ct1: Double, _ p1: Double, _ sa2: Double, _ ct2: Double, _ p2: Double, _ grav: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.nSquaredPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### nSquaredProfile

**In plain words:** Gives the stability for a whole column of measurements in one call. You need it for a full profile from a ship or a float.

**Inputs:**

- `sa`, `ct`, `p`: lists with the same length, at least 2, in the units of `n_squared`.
- `grav`: gravity in m/s^2. A finite number, more than 0.
- `n2`, `p_mid`: output lists. Each one has one place less than `sa`.

**Result:** Nothing. It writes the stability of each pair into `n2` and the middle pressure into `p_mid`.

**It fails when:** a list is too short or the lists have different lengths; or one pair fails like `n_squared`. The pairs before the failure stay written.

**In Swift:** `Teos10.nSquaredProfile(_ sa: [Double], _ ct: [Double], _ p: [Double], ...)`

### potEnthalpyFromPt

**In plain words:** Tells you the heat content of water at the sea surface, from its potential temperature. You need it as a step towards Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `pt`: potential temperature in degrees C. Any finite number.

**Result:** Potential enthalpy in J/kg.

**It fails when:** an input is not a finite number, `sa` is below 0; or the result is too large for the number type.

**In Swift:** `Teos10.potEnthalpyFromPt(_ sa: Double, _ pt: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.potEnthalpyFromPtPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### potEnthalpyIceFreezing



**In Swift:** `Teos10.potEnthalpyIceFreezing(_ sa: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.potEnthalpyIceFreezingPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### pressureCoefficientIce

**In plain words:** The pressure coefficient of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** Pa/K.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.pressure_coefficient_ice(-10.0, 100.0)` gives `1334312.923382826`.

**In Swift:** `Teos10.pressureCoefficientIce(_ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.pressureCoefficientIcePropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### pressureFreezingCt



**In Swift:** `Teos10.pressureFreezingCt(_ sa: Double, _ ct: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.pressureFreezingCtPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### pt0FromT

**In plain words:** Tells you what temperature a water parcel would have at the sea surface. You need it to compare water from different depths.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Potential temperature at sea pressure 0, in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Swift:** `Teos10.pt0FromT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.pt0FromTPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### pt0FromTIce

**In plain words:** The potential temperature of ice at zero sea pressure.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** degrees C.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.pt0_from_t_ice(-10.0, 100.0)` gives `-10.021928913819735`.

**In Swift:** `Teos10.pt0FromTIce(_ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.pt0FromTIcePropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### ptFirstDerivatives

**In plain words:** The two first derivatives of potential temperature with Absolute Salinity and Conservative Temperature.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `ct`: Conservative Temperature in degrees C. Finite.
**Result:** K per (g/kg) and K per K.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.pt_first_derivatives(35.0, 10.0)` gives `(0.018439599145996948, 1.0002320249445085)`.

**In Swift:** `Teos10.ptFirstDerivatives(_ sa: Double, _ ct: Double) throws -> Pair<Double>`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.ptFirstDerivativesPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### ptFromCt

**In plain words:** Changes Conservative Temperature into potential temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.

**Result:** Potential temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Swift:** `Teos10.ptFromCt(_ sa: Double, _ ct: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.ptFromCtPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### ptFromEntropy

**In plain words:** The potential temperature from specific entropy.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `entropy`: specific entropy in J/(kg K). Finite.
**Result:** degrees C.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.pt_from_entropy(35.0, 300.0)` gives `21.316732894017516`.

**In Swift:** `Teos10.ptFromEntropy(_ sa: Double, _ entropy: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.ptFromEntropyPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### ptFromT

**In plain words:** Tells you what temperature a water parcel would have if you moved it, without heat exchange, to another pressure. You need it to compare water from different depths.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.
- `p_ref`: reference sea pressure in dbar. Any finite number, 0 or more.

**Result:** Potential temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0, or `p_ref` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Swift:** `Teos10.ptFromT(_ sa: Double, _ t: Double, _ p: Double, _ pRef: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.ptFromTPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### ptFromTIce

**In plain words:** The potential temperature of ice at a reference pressure.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
- `p_ref`: reference sea pressure in dbar. 0 or more.
**Result:** degrees C.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.pt_from_t_ice(-10.0, 100.0, 0.0)` gives `-10.021928913819735`.

**In Swift:** `Teos10.ptFromTIce(_ t: Double, _ p: Double, _ pRef: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.ptFromTIcePropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### rho

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Swift:** `Teos10.rho(_ sa: Double, _ ct: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.rhoPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### rhoIce

**In plain words:** Tells you the density of ice. You need it to know how much ice floats above the water.

**Inputs:**

- `t`: ice temperature in degrees C (ITS-90). Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**It fails when:** `t` is not a finite number; `p` is not finite or is below 0; or the result is too large for the number type.

**In Swift:** `Teos10.rhoIce(_ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.rhoIcePropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### rhoT

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In Swift:** `Teos10.rhoT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.rhoTPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### saFreezingFromCt



**In Swift:** `Teos10.saFreezingFromCt(_ ct: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.saFreezingFromCtPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### saFreezingFromT



**In Swift:** `Teos10.saFreezingFromT(_ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.saFreezingFromTPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### saFromRho



**In Swift:** `Teos10.saFromRho(_ rho: Double, _ ct: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.saFromRhoPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### saFromSp

**In plain words:** Changes the salinity that an instrument reports into Absolute Salinity, when you know the local anomaly. Most other functions of this library need Absolute Salinity.

**Inputs:**

- `sp`: Practical Salinity. It has no unit. Any finite number, 0 or more.
- `delta_sa`: the Absolute Salinity Anomaly in g/kg. You supply it. Any finite number.

**Result:** Absolute Salinity in g/kg.

**It fails when:** `sp` is not a finite number or is below 0; `delta_sa` is not a finite number; the result is below 0; or the result is too large for the number type.

**In Swift:** `Teos10.saFromSp(_ sp: Double, _ deltaSa: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.saFromSpPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### sigma0

**In plain words:** Tells you the density that the water would have at the surface, minus 1000 kg/m^3. Oceanographers use it to see which water floats on which.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.

**Result:** Potential density anomaly in kg/m^3.

**It fails when:** an input is not a finite number, or `sa` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Swift:** `Teos10.sigma0(_ sa: Double, _ ct: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.sigma0Propagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### sigma1

**In plain words:** The potential density anomaly at 1000 dbar.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `ct`: Conservative Temperature in degrees C. Finite.
**Result:** kg/m^3.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.sigma1(35.0, 10.0)` gives `31.281156245312104`.

**In Swift:** `Teos10.sigma1(_ sa: Double, _ ct: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.sigma1Propagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### sigma2

**In plain words:** The potential density anomaly at 2000 dbar.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `ct`: Conservative Temperature in degrees C. Finite.
**Result:** kg/m^3.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.sigma2(35.0, 10.0)` gives `35.63890805482765`.

**In Swift:** `Teos10.sigma2(_ sa: Double, _ ct: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.sigma2Propagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### sigma3

**In plain words:** The potential density anomaly at 3000 dbar.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `ct`: Conservative Temperature in degrees C. Finite.
**Result:** kg/m^3.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.sigma3(35.0, 10.0)` gives `39.900149512706776`.

**In Swift:** `Teos10.sigma3(_ sa: Double, _ ct: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.sigma3Propagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### sigma4

**In plain words:** The potential density anomaly at 4000 dbar.

**Inputs:**
- `sa`: Absolute Salinity in g/kg. 0 or more.
- `ct`: Conservative Temperature in degrees C. Finite.
**Result:** kg/m^3.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.sigma4(35.0, 10.0)` gives `44.067187441569104`.

**In Swift:** `Teos10.sigma4(_ sa: Double, _ ct: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.sigma4Propagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### soundSpeed

**In plain words:** Tells you how fast sound travels in the water.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Sound speed in m/s.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Swift:** `Teos10.soundSpeed(_ sa: Double, _ ct: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.soundSpeedPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### soundSpeedIce

**In plain words:** The speed of sound in ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** m/s.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.sound_speed_ice(-10.0, 100.0)` gives `3110.442566570281`.

**In Swift:** `Teos10.soundSpeedIce(_ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.soundSpeedIcePropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### soundSpeedT

**In plain words:** Tells you how fast sound travels in the water. You need it for sonar and for acoustic work.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Sound speed in m/s.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In Swift:** `Teos10.soundSpeedT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.soundSpeedTPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### spFromSa

**In plain words:** Changes Absolute Salinity into the salinity that an instrument reports, when you know the local anomaly.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `delta_sa`: the Absolute Salinity Anomaly in g/kg. You supply it. Any finite number.

**Result:** Practical Salinity, with no unit.

**It fails when:** `sa` is not a finite number or is below 0; `delta_sa` is not a finite number; `sa - delta_sa` is below 0; or the result is too large for the number type.

**In Swift:** `Teos10.spFromSa(_ sa: Double, _ deltaSa: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.spFromSaPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### spFromSr

**In plain words:** Changes Reference Salinity back into the salinity that an instrument reports.

**Inputs:**

- `sr`: Reference Salinity in g/kg. Any finite number, 0 or more.

**Result:** Practical Salinity, with no unit.

**It fails when:** `sr` is not a finite number or is below 0; or the result is too large for the number type.

**In Swift:** `Teos10.spFromSr(_ sr: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.spFromSrPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### specvol

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific volume in m^3/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Swift:** `Teos10.specvol(_ sa: Double, _ ct: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.specvolPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### specvolAnomStandard



**In Swift:** `Teos10.specvolAnomStandard(_ sa: Double, _ ct: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.specvolAnomStandardPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### specvolIce

**In plain words:** The specific volume of ice.

**Inputs:**
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** m^3/kg.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.specvol_ice(-10.0, 100.0)` gives `0.0010890016322244482`.

**In Swift:** `Teos10.specvolIce(_ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.specvolIcePropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### specvolT

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills. It is the inverse of density.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific volume in m^3/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**In Swift:** `Teos10.specvolT(_ sa: Double, _ t: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.specvolTPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### srFromSp

**In plain words:** Changes the salinity that an instrument reports into Reference Salinity, a value in g/kg.

**Inputs:**

- `sp`: Practical Salinity. It has no unit. Any finite number, 0 or more.

**Result:** Reference Salinity in g/kg.

**It fails when:** `sp` is not a finite number or is below 0; or the result is too large for the number type.

**In Swift:** `Teos10.srFromSp(_ sp: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.srFromSpPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### stabilityRatio



**In Swift:** `Teos10.stabilityRatio(_ sa1: Double, _ ct1: Double, _ p1: Double, _ sa2: Double, _ ct2: Double, _ p2: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.stabilityRatioPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### tFreezing

**In plain words:** Tells you the temperature at which seawater starts to freeze. You need it to know if sea water is near ice.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Freezing temperature in degrees C.

**It fails when:** `sa` or `p` is not a finite number or is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Swift:** `Teos10.tFreezing(_ sa: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.tFreezingPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### tFreezingAir

**In plain words:** Tells you the freezing point of seawater that holds dissolved air. Plain call: `t_freezing_air(sa, p, 1.0)` for fully air-saturated water. With fraction 0 you get `t_freezing`.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. Finite, 0 or more.
- `p`: sea pressure in dbar. Finite, 0 or more.
- `saturation_fraction`: air saturation from 0 (air-free) to 1 (saturated).

**Result:** Freezing temperature in degrees C.

**It fails when:** an input is not finite, `sa` or `p` is below 0, or `saturation_fraction` is outside 0 to 1.

**In Swift:** `Teos10.tFreezingAir(_ sa: Double, _ p: Double, _ saturationFraction: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.tFreezingAirPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### tFreezingDp



**In Swift:** `Teos10.tFreezingDp(_ sa: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.tFreezingDpPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### tFreezingDsa



**In Swift:** `Teos10.tFreezingDsa(_ sa: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.tFreezingDsaPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### tFromCt

**In plain words:** Changes Conservative Temperature back into the temperature that a thermometer reads at a given depth.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** In-situ temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**In Swift:** `Teos10.tFromCt(_ sa: Double, _ ct: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.tFromCtPropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### tFromPt0Ice

**In plain words:** The in-situ temperature of ice from its potential temperature at zero sea pressure.

**Inputs:**
- `pt0`: potential temperature at zero sea pressure in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
**Result:** degrees C.
**It fails when:** an input is not a finite number or is outside its limit; the error names the field.
**Example (Python):** `rm.t_from_pt0_ice(-10.0, 100.0)` gives `-9.978069351425493`.

**In Swift:** `Teos10.tFromPt0Ice(_ pt0: Double, _ p: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.tFromPt0IcePropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### turnerAngle



**In Swift:** `Teos10.turnerAngle(_ sa1: Double, _ ct1: Double, _ p1: Double, _ sa2: Double, _ ct2: Double, _ p2: Double) throws -> Double`

The `Float` form takes and returns `Float`.

The uncertain form takes `Measured<Double>` for each input that is not an order, and returns `MeasuredOut<Double>`.

`Teos10.turnerAnglePropagate(value:stdDev:correlation:gradient:)` returns `Propagated<Double>`.

### turnerProfile



**In Swift:** `Teos10.turnerProfile(_ sa: [Double], _ ct: [Double], _ p: [Double], ...)`

<!-- functions:end -->

## Release notes

No release yet. The package is not on a package index. Use it from a folder, as the install text says.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
