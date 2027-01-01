# teos10, for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-teos10/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-teos10/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-teos10/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-teos10/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-teos10/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-teos10/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-teos10/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-teos10/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-teos10/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-teos10/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-teos10/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-teos10/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-teos10/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-teos10/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-teos10/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-teos10/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-teos10/blob/main/cobol/README.md)

ricemath-teos10 is a library for people who work with seawater. It turns a few measurements into useful numbers. You give it the salt content, the temperature and the depth of the water. It tells you, for example, how heavy the water is, how fast sound travels in it and at what temperature it freezes. Ocean scientists, ship designers and sonar engineers need these numbers. The numbers follow TEOS-10, the international standard for seawater. Example: you measure water at a depth of 1000 m with a salinity of 35 g/kg and a temperature of 10 degrees C. The library tells you that one cubic metre of it weighs about 1031 kg.

This page is for the Kotlin package `com.ricemath.teos10.kotlin`. It is a thin layer over the Java package of this library. It adds named arguments, default arguments and results with field names. It does no calculation of its own. The Java package calls the C library of this project.

The package is for the desktop and server JVM, with Java 22 or later. It does not run on Android.

## Install

Install the package with Gradle from Maven Central when this version is available. If the registry does not have this version, build it from the source.

You need a copy of this repository, the Rust toolchain, a JDK 22 or later and the Kotlin compiler `kotlinc`. Run these steps in the folder of the copy:

1. Build the C library:

```sh
cargo build --release -p ricemath-teos10-capi
```

   The library is in `target/release/` (`libricemath_teos10_capi.so` on Linux, `libricemath_teos10_capi.dylib` on macOS, `ricemath_teos10_capi.dll` on Windows).

2. Compile the Java classes:

```sh
mkdir -p build/java build/kotlin
javac --release 22 -d build/java java/src/main/java/com/ricemath/teos10/*.java
```

3. Compile the Kotlin files and your program:

```sh
kotlinc -jvm-target 22 -cp build/java -d build/kotlin \
  kotlin/src/main/kotlin/com/ricemath/teos10/kotlin/*.kt MyProgram.kt
```

4. Run your program. Name the C library with the system property `ricemath.teos10.lib`. The file `kotlin-stdlib.jar` is in the `lib` folder of your Kotlin install:

```sh
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.teos10.lib=/path/to/target/release/libricemath_teos10_capi.so \
  -cp build/kotlin:build/java:/path/to/kotlin-stdlib.jar MyProgramKt
```

## Quick start

This program calls `rhoT` and prints the result:

```kotlin
import com.ricemath.teos10.kotlin.Teos10

fun main() {
    val rho = Teos10.rhoT(sa = 35.0, t = 10.0, p = 1000.0)
    println("density: $rho kg/m^3")
}
```

Output:

```text
density: 1031.305621388466 kg/m^3
```

Salinity is 35 g/kg, temperature is 10 degrees C and pressure is 1000 dbar.

Each function has a `Double` form and a `Float` form. Write `35.0` for a `Double` and `35.0f` for a `Float`. Some inputs have a default value: `pRef` is 0.0, `saturationFraction` is 1.0 and `deltaSa` is 0.0. The function table below shows which functions take them.

## Errors

A function that rejects its input throws `Teos10Exception`. Read it like this:

```kotlin
import com.ricemath.teos10.kotlin.Teos10
import com.ricemath.teos10.kotlin.Teos10Exception

fun main() {
    try {
        Teos10.rhoT(sa = -1.0, t = 10.0, p = 0.0)
    } catch (e: Teos10Exception) {
        println("${e.kind()} in ${e.field()}: ${e.reason()}")
    }
}
```

Output:

```text
INVALID_INPUT in sa: must be finite and at least 0
```

- `kind()`: an `ErrorKind`: `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `INVALID_STD_DEV`, `STD_DEV_UNAVAILABLE` or another kind that the Java package names.
- `field()` and `reason()`: the name of the failed argument and the reason in plain words.
- `position()`: the zero-based position of the failed argument, or -1.
- `expected()`, `found()`, `index()`, `expectedValue()` and `foundValue()`: extra numbers, or null when the library gave none.

A call that fails does not stop the program. The package never gives a status code to the caller.

## Numbers with a standard deviation

Give each input as `Measured(value, stdDev)`. The function then returns an `Uncertain` result. The result has these fields:

- `value`: the result.
- `stdDev`: the standard deviation of the result, found from the standard deviations of the inputs.
- `gradient`: how much the result changes for each input.
- `warnings`: the notes of the library. A note `near_limit` says that an input is close to the edge of the range where the function is valid.
- `available` and `reason`: `available` is false when the library cannot give the output. Then `value` and `stdDev` are not numbers, and `reason` tells why.

```kotlin
import com.ricemath.teos10.kotlin.Measured
import com.ricemath.teos10.kotlin.Teos10

fun main() {
    val r = Teos10.rhoT(
        sa = Measured(35.0, stdDev = 0.01),
        t = Measured(10.0, stdDev = 0.01),
        p = Measured(1000.0),
    )
    println("density: ${r.value} kg/m^3, standard deviation: ${r.stdDev} kg/m^3")
    println("available: ${r.available}, notes: ${r.warnings}")
}
```

Output:

```text
density: 1031.305621388466 kg/m^3, standard deviation: 0.00793318371205554 kg/m^3
available: true, notes: []
```

`Measured(1000.0)` has a standard deviation of 0: the input is exact. The inputs are taken as independent. The value of an `Uncertain` result is the same number as the result of the plain call.

## Number types and results

- A function with one result returns a `Double` or a `Float`.
- A function with two or three results returns `DoublePair`, `DoubleTriple`, `FloatPair` or `FloatTriple`. Read the fields `first`, `second` and `third`.
- A function for a profile takes `DoubleArray` or `FloatArray`. `nSquaredProfile` returns `Profile` (`n2`, `pMid`) and `turnerProfile` returns `TurnerProfile` (`tu`, `rsubrho`, `pMid`). The arrays of a profile must have the same length.
- A `Measured` function with more than one output returns a `List<Uncertain>`.
- `gibbs` and `gibbsIce` take the orders of the rates of change as `Int`.
- Each call has its own memory. The functions are safe to call from more than one thread.

## Bulk calls

`Bulk.call(name, inputs, out, status)` runs one plain function for every row of the input columns with one call of the C library. `name` is the name of the function in snake case, for example `"rho_t"`. A column of length 1 is used for every row. A bad row has NaN in `out` and its code in `status`.

`Bulk.callWithStats(name, inputs, out, status, options)` also returns the statistics of the C library. Use `BulkOptions.NONE` for the summary only. Read the statistics with the methods of the Java record `BulkStatistics`, for example `s.summary().count()`. The statistics describe the results of the formula, not the uncertainty of the inputs.

## Functions that are not in Kotlin

The Kotlin package has a call for each function of the Java package. The file `kotlin/not-in-this-package.tsv` in the repository lists each C function that the Java package, and so this package, does not have. Each line has the name of the C function, a tab and the reason. The tests of this package read the C headers and fail when a function has neither a call nor a line in this file.

The C functions `gibbs_u` and `gibbs_ice_u` have no call with their own name. Use the `Measured` forms of `gibbs` and `gibbsIce`, which take the orders as the first arguments. The `propagate` forms are in the file above.

Not in this language: gibbs_u, gibbs_propagate, gibbs_ice_u, gibbs_ice_propagate.

## Functions

Units: Absolute Salinity in g/kg, Practical Salinity has no unit, temperatures in degrees C, sea pressure in dbar, gravity in m/s^2. `Teos10.version()` returns the version of the C library. Each line is one function. The `Float` form and the `Measured` form take the same inputs and use the same units. A `Measured` call takes each real input as `Measured` and gives an `Uncertain` result in the same unit.

<!-- functions:begin (written by tools/gen_kotlin.py) -->

| Function | Inputs (unit) | Result (unit) | Forms |
| --- | --- | --- | --- |
| `adiabaticLapseRateIce` | `t` (degrees C), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `alpha` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | Thermal expansion coefficient in 1/K | `Double`, `Float`, `Measured` |
| `alphaOnBeta` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `alphaWrtT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Thermal expansion coefficient in 1/K | `Double`, `Float`, `Measured` |
| `alphaWrtTIce` | `t` (degrees C), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `beta` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | Haline contraction coefficient in kg/g | `Double`, `Float`, `Measured` |
| `betaConstT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Haline contraction coefficient in kg/g | `Double`, `Float`, `Measured` |
| `chemPotentialRelativeT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Relative chemical potential in J/g | `Double`, `Float`, `Measured` |
| `chemPotentialWaterIce` | `t` (degrees C), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `chemPotentialWaterT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Chemical potential in J/g | `Double`, `Float`, `Measured` |
| `coriolis` | `lat` (degrees) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `cpIce` | `t` (degrees C), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `cpT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Isobaric heat capacity in J/(kg K) | `Double`, `Float`, `Measured` |
| `ctFirstDerivatives` | `sa` (g/kg), `pt` (degrees C) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `ctFirstDerivativesWrtT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `ctFreezing` | `sa` (g/kg), `p` (dbar) | Freezing Conservative Temperature in degrees C | `Double`, `Float`, `Measured` |
| `ctFreezingAir` | `sa` (integer order), `p` (integer order), `saturationFraction` (integer order, default 1.0) | see the KDoc | `Double`, `Float`, `Measured` |
| `ctFreezingFirstDerivatives` | `sa` (g/kg), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `ctFromEnthalpy` | `sa` (g/kg), `h` (J/kg), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `ctFromEntropy` | `sa` (g/kg), `entropy` (specific entropy in J/(kg K)) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `ctFromPt` | `sa` (g/kg), `pt` (degrees C) | Conservative Temperature in degrees C | `Double`, `Float`, `Measured` |
| `ctFromT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Conservative Temperature in degrees C | `Double`, `Float`, `Measured` |
| `ctMaxdensity` | `sa` (g/kg), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `dilutionCoefficientT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Dilution coefficient in J/g | `Double`, `Float`, `Measured` |
| `dynamicEnthalpy` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `enthalpy` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `enthalpyIce` | `t` (degrees C), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `enthalpyT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Specific enthalpy in J/kg | `Double`, `Float`, `Measured` |
| `entropyFromCt` | `sa` (g/kg), `ct` (degrees C) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `entropyFromPt` | `sa` (g/kg), `pt` (degrees C) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `entropyIce` | `t` (degrees C), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `entropyT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Specific entropy in J/(kg K) | `Double`, `Float`, `Measured` |
| `frazilProperties` | `saBulk` (g/kg), `hBulk` (J/kg), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `frazilPropertiesPotential` | `saBulk` (g/kg), `hPotBulk` (J/kg), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `frazilRatiosAdiabatic` | `sa` (g/kg), `p` (dbar), `wIh` (no unit) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `geoStrfDynHeightTrapz` | `sa` (g/kg), `ct` (degrees C), `p` (dbar), `pRef` (dbar, default 0.0) | arrays with one value for each level or pair of levels; the units follow the inputs | `Double`, `Float` |
| `geoStrfMontgomeryTrapz` | `sa` (g/kg), `ct` (degrees C), `p` (dbar), `pRef` (dbar, default 0.0) | arrays with one value for each level or pair of levels; the units follow the inputs | `Double`, `Float` |
| `geostrophicVelocity` | `strfA` (m^2/s^2), `strfB` (m^2/s^2), `distance` (m), `lat` (degrees) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `gibbs` | `ns` (integer order), `nt` (integer order), `np` (integer order), `sa` (g/kg), `t` (degrees C), `p` (dbar) | The Gibbs energy in J/kg, or the chosen rate of change | `Double`, `Float`, `Measured` |
| `gibbsIce` | `nt` (integer order), `np` (integer order), `t` (degrees C), `p` (dbar) | The Gibbs energy of ice in J/kg, or the chosen rate of change | `Double`, `Float`, `Measured` |
| `grav` | `lat` (degrees), `z` (m) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `helmholtzEnergyIce` | `t` (degrees C), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `internalEnergy` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `internalEnergyIce` | `t` (degrees C), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `internalEnergyT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Specific internal energy in J/kg | `Double`, `Float`, `Measured` |
| `kappa` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `kappaConstT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Isothermal compressibility in 1/Pa | `Double`, `Float`, `Measured` |
| `kappaIce` | `t` (degrees C), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `kappaT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Isentropic compressibility in 1/Pa | `Double`, `Float`, `Measured` |
| `kappaTIce` | `t` (degrees C), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `latentheatMelting` | `sa` (g/kg), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `meltingIceEquilibriumSaCtRatio` | `sa` (g/kg), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `meltingIceIntoSeawater` | `sa` (g/kg), `ct` (degrees C), `p` (dbar), `wIh` (no unit), `tIh` (degrees C) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `meltingIceSaCtRatio` | `sa` (g/kg), `ct` (degrees C), `p` (dbar), `tIh` (degrees C) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `nSquared` | `sa1` (integer order), `ct1` (integer order), `p1` (integer order), `sa2` (integer order), `ct2` (integer order), `p2` (integer order), `grav` (m/s^2) | The squared buoyancy frequency in 1/s^2 | `Double`, `Float`, `Measured` |
| `nSquaredProfile` | `sa` (integer order), `ct` (integer order), `p` (integer order), `grav` (m/s^2) | Nothing. It writes the stability of each pair into `n2` and the middle pressure into `p_mid` | `Double`, `Float` |
| `potEnthalpyFromPt` | `sa` (g/kg), `pt` (degrees C) | Potential enthalpy in J/kg | `Double`, `Float`, `Measured` |
| `potEnthalpyIceFreezing` | `sa` (g/kg), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `pressureCoefficientIce` | `t` (degrees C), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `pressureFreezingCt` | `sa` (g/kg), `ct` (degrees C) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `pt0FromT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Potential temperature at sea pressure 0, in degrees C | `Double`, `Float`, `Measured` |
| `pt0FromTIce` | `t` (degrees C), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `ptFirstDerivatives` | `sa` (g/kg), `ct` (degrees C) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `ptFromCt` | `sa` (g/kg), `ct` (degrees C) | Potential temperature in degrees C | `Double`, `Float`, `Measured` |
| `ptFromEntropy` | `sa` (g/kg), `entropy` (specific entropy in J/(kg K)) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `ptFromT` | `sa` (g/kg), `t` (degrees C), `p` (dbar), `pRef` (integer order, default 0.0) | Potential temperature in degrees C | `Double`, `Float`, `Measured` |
| `ptFromTIce` | `t` (degrees C), `p` (dbar), `pRef` (dbar, default 0.0) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `rho` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | Density in kg/m^3 | `Double`, `Float`, `Measured` |
| `rhoIce` | `t` (degrees C), `p` (dbar) | Density in kg/m^3 | `Double`, `Float`, `Measured` |
| `rhoT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Density in kg/m^3 | `Double`, `Float`, `Measured` |
| `saFreezingFromCt` | `ct` (degrees C), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `saFreezingFromT` | `t` (degrees C), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `saFromRho` | `rho` (kg/m^3), `ct` (degrees C), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `saFromSp` | `sp` (no unit), `deltaSa` (integer order, default 0.0) | Absolute Salinity in g/kg | `Double`, `Float`, `Measured` |
| `sigma0` | `sa` (g/kg), `ct` (degrees C) | Potential density anomaly in kg/m^3 | `Double`, `Float`, `Measured` |
| `sigma1` | `sa` (g/kg), `ct` (degrees C) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `sigma2` | `sa` (g/kg), `ct` (degrees C) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `sigma3` | `sa` (g/kg), `ct` (degrees C) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `sigma4` | `sa` (g/kg), `ct` (degrees C) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `soundSpeed` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | Sound speed in m/s | `Double`, `Float`, `Measured` |
| `soundSpeedIce` | `t` (degrees C), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `soundSpeedT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Sound speed in m/s | `Double`, `Float`, `Measured` |
| `spFromSa` | `sa` (g/kg), `deltaSa` (integer order, default 0.0) | Practical Salinity, with no unit | `Double`, `Float`, `Measured` |
| `spFromSr` | `sr` (g/kg) | Practical Salinity, with no unit | `Double`, `Float`, `Measured` |
| `specvol` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | Specific volume in m^3/kg | `Double`, `Float`, `Measured` |
| `specvolAnomStandard` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `specvolIce` | `t` (degrees C), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `specvolT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Specific volume in m^3/kg | `Double`, `Float`, `Measured` |
| `srFromSp` | `sp` (no unit) | Reference Salinity in g/kg | `Double`, `Float`, `Measured` |
| `stabilityRatio` | `sa1` (g/kg at level 1), `ct1` (degrees C at level 1), `p1` (dbar at level 1), `sa2` (g/kg at level 2), `ct2` (degrees C at level 2), `p2` (dbar at level 2) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `tFreezing` | `sa` (g/kg), `p` (dbar) | Freezing temperature in degrees C | `Double`, `Float`, `Measured` |
| `tFreezingAir` | `sa` (integer order), `p` (integer order), `saturationFraction` (integer order, default 1.0) | see the KDoc | `Double`, `Float`, `Measured` |
| `tFreezingDp` | `sa` (g/kg), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `tFreezingDsa` | `sa` (g/kg), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `tFromCt` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | In-situ temperature in degrees C | `Double`, `Float`, `Measured` |
| `tFromPt0Ice` | `pt0` (degrees C), `p` (dbar) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `turnerAngle` | `sa1` (g/kg at level 1), `ct1` (degrees C at level 1), `p1` (dbar at level 1), `sa2` (g/kg at level 2), `ct2` (degrees C at level 2), `p2` (dbar at level 2) | the value of the function; the unit follows the inputs | `Double`, `Float`, `Measured` |
| `turnerProfile` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | arrays with one value for each level or pair of levels; the units follow the inputs | `Double`, `Float` |
| `version` | none | see the KDoc | `Double` |
| `rhoTPropagate` | `value`, `stdDev`, `corr` (the inputs and their correlation) | density (kg/m^3) with its standard deviation | `Measured` |
| `Bulk.call` | `name`, `inputs` (columns), `out`, `status` | one result for each row (unit of the function) | `Double` |
| `Bulk.callWithStats` | `name`, `inputs`, `out`, `status`, `options` | the results and the statistics of the rows | `Double` |

### adiabaticLapseRateIce

`fun adiabaticLapseRateIce(t: Double, p: Double): Double`

**In plain words:** The adiabatic lapse rate of ice.

### alpha

`fun alpha(sa: Double, ct: Double, p: Double): Double`

**In plain words:** Tells you how much the water expands when its Conservative Temperature rises.

### alphaOnBeta

`fun alphaOnBeta(sa: Double, ct: Double, p: Double): Double`

**In plain words:** The ratio of thermal expansion to haline contraction.

### alphaWrtT

`fun alphaWrtT(sa: Double, t: Double, p: Double): Double`

**In plain words:** Tells you how much the water expands when it gets warmer.

### alphaWrtTIce

`fun alphaWrtTIce(t: Double, p: Double): Double`

**In plain words:** The thermal expansion coefficient of ice.

### beta

`fun beta(sa: Double, ct: Double, p: Double): Double`

**In plain words:** Tells you how much the water shrinks when you add salt and keep Conservative Temperature constant.

### betaConstT

`fun betaConstT(sa: Double, t: Double, p: Double): Double`

**In plain words:** Tells you how much the water shrinks when you add salt.

### chemPotentialRelativeT

`fun chemPotentialRelativeT(sa: Double, t: Double, p: Double): Double`

**In plain words:** Tells you the chemical potential of the salt relative to the water.

### chemPotentialWaterIce

`fun chemPotentialWaterIce(t: Double, p: Double): Double`

**In plain words:** The chemical potential of water in ice.

### chemPotentialWaterT

`fun chemPotentialWaterT(sa: Double, t: Double, p: Double): Double`

**In plain words:** Tells you the chemical potential of the water itself in seawater.

### coriolis

`fun coriolis(lat: Double): Double`

### cpIce

`fun cpIce(t: Double, p: Double): Double`

**In plain words:** The isobaric heat capacity of ice.

### cpT

`fun cpT(sa: Double, t: Double, p: Double): Double`

**In plain words:** Tells you how much heat 1 kg of water takes in to warm up by 1 degree at a constant pressure.

### ctFirstDerivatives

`fun ctFirstDerivatives(sa: Double, pt: Double): DoublePair`

**In plain words:** The two first derivatives of Conservative Temperature with Absolute Salinity and potential temperature.

### ctFirstDerivativesWrtT

`fun ctFirstDerivativesWrtT(sa: Double, t: Double, p: Double): DoubleTriple`

**In plain words:** The three first derivatives of Conservative Temperature with Absolute Salinity, in-situ temperature and pressure.

### ctFreezing

`fun ctFreezing(sa: Double, p: Double): Double`

**In plain words:** Tells you the freezing point of seawater as a Conservative Temperature.

### ctFreezingAir

`fun ctFreezingAir(sa: Double, p: Double, saturationFraction: Double): Double`

**In plain words:** The same freezing point as a Conservative Temperature. Plain call: `ct_freezing_air(sa, p, 1.0)`.

### ctFreezingFirstDerivatives

`fun ctFreezingFirstDerivatives(sa: Double, p: Double): DoublePair`

**In plain words:** The derivatives of the Conservative freezing temperature with respect to salinity and pressure.

### ctFromEnthalpy

`fun ctFromEnthalpy(sa: Double, h: Double, p: Double): Double`

**In plain words:** The Conservative Temperature from specific enthalpy.

### ctFromEntropy

`fun ctFromEntropy(sa: Double, entropy: Double): Double`

**In plain words:** The Conservative Temperature from specific entropy.

### ctFromPt

`fun ctFromPt(sa: Double, pt: Double): Double`

**In plain words:** Changes potential temperature into Conservative Temperature. Use Conservative Temperature when you track heat in the ocean.

### ctFromT

`fun ctFromT(sa: Double, t: Double, p: Double): Double`

**In plain words:** Changes the temperature that you measure into Conservative Temperature.

### ctMaxdensity

`fun ctMaxdensity(sa: Double, p: Double): Double`

**In plain words:** The Conservative Temperature at maximum density.

### dilutionCoefficientT

`fun dilutionCoefficientT(sa: Double, t: Double, p: Double): Double`

**In plain words:** Tells you how the chemical potential of the water changes when you add salt.

### dynamicEnthalpy

`fun dynamicEnthalpy(sa: Double, ct: Double, p: Double): Double`

**In plain words:** The specific enthalpy minus the potential enthalpy.

### enthalpy

`fun enthalpy(sa: Double, ct: Double, p: Double): Double`

### enthalpyIce

`fun enthalpyIce(t: Double, p: Double): Double`

**In plain words:** The specific enthalpy of ice.

### enthalpyT

`fun enthalpyT(sa: Double, t: Double, p: Double): Double`

**In plain words:** Tells you the heat content of the water at its pressure.

### entropyFromCt

`fun entropyFromCt(sa: Double, ct: Double): Double`

**In plain words:** The specific entropy from Conservative Temperature.

### entropyFromPt

`fun entropyFromPt(sa: Double, pt: Double): Double`

**In plain words:** The specific entropy from potential temperature.

### entropyIce

`fun entropyIce(t: Double, p: Double): Double`

**In plain words:** The specific entropy of ice.

### entropyT

`fun entropyT(sa: Double, t: Double, p: Double): Double`

**In plain words:** Tells you the entropy of the water. Entropy is a measure of the heat that the water cannot turn into work.

### frazilProperties

`fun frazilProperties(saBulk: Double, hBulk: Double, p: Double): DoubleTriple`

### frazilPropertiesPotential

`fun frazilPropertiesPotential(saBulk: Double, hPotBulk: Double, p: Double): DoubleTriple`

### frazilRatiosAdiabatic

`fun frazilRatiosAdiabatic(sa: Double, p: Double, wIh: Double): DoubleTriple`

### geoStrfDynHeightTrapz

`fun geoStrfDynHeightTrapz(sa: DoubleArray, ct: DoubleArray, p: DoubleArray, pRef: Double): DoubleArray`

### geoStrfMontgomeryTrapz

`fun geoStrfMontgomeryTrapz(sa: DoubleArray, ct: DoubleArray, p: DoubleArray, pRef: Double): DoubleArray`

### geostrophicVelocity

`fun geostrophicVelocity(strfA: Double, strfB: Double, distance: Double, lat: Double): Double`

### gibbs

`fun gibbs(ns: Int, nt: Int, np: Int, sa: Double, t: Double, p: Double): Double`

**In plain words:** Gives the Gibbs energy of seawater, or one of its rates of change. You need it when you want a property that has no function of its own.

### gibbsIce

`fun gibbsIce(nt: Int, np: Int, t: Double, p: Double): Double`

**In plain words:** Gives the Gibbs energy of ice, or one of its rates of change. You need it for a property of ice that has no function of its own.

### grav

`fun grav(lat: Double, z: Double): Double`

### helmholtzEnergyIce

`fun helmholtzEnergyIce(t: Double, p: Double): Double`

**In plain words:** The Helmholtz energy of ice.

### internalEnergy

`fun internalEnergy(sa: Double, ct: Double, p: Double): Double`

### internalEnergyIce

`fun internalEnergyIce(t: Double, p: Double): Double`

**In plain words:** The specific internal energy of ice.

### internalEnergyT

`fun internalEnergyT(sa: Double, t: Double, p: Double): Double`

**In plain words:** Tells you the energy that is stored inside the water, without the work of the pressure.

### kappa

`fun kappa(sa: Double, ct: Double, p: Double): Double`

### kappaConstT

`fun kappaConstT(sa: Double, t: Double, p: Double): Double`

**In plain words:** Tells you how much the water shrinks when you squeeze it at a constant temperature.

### kappaIce

`fun kappaIce(t: Double, p: Double): Double`

**In plain words:** The isentropic compressibility of ice.

### kappaT

`fun kappaT(sa: Double, t: Double, p: Double): Double`

**In plain words:** Tells you how much the water shrinks when you squeeze it fast, so that no heat flows in or out.

### kappaTIce

`fun kappaTIce(t: Double, p: Double): Double`

**In plain words:** The isothermal compressibility of ice.

### latentheatMelting

`fun latentheatMelting(sa: Double, p: Double): Double`

### meltingIceEquilibriumSaCtRatio

`fun meltingIceEquilibriumSaCtRatio(sa: Double, p: Double): Double`

### meltingIceIntoSeawater

`fun meltingIceIntoSeawater(sa: Double, ct: Double, p: Double, wIh: Double, tIh: Double): DoublePair`

### meltingIceSaCtRatio

`fun meltingIceSaCtRatio(sa: Double, ct: Double, p: Double, tIh: Double): Double`

### nSquared

`fun nSquared(sa1: Double, ct1: Double, p1: Double, sa2: Double, ct2: Double, p2: Double, grav: Double): Double`

**In plain words:** Tells you how stable the layering of the water is between two measurements. A positive number means stable layers.

### nSquaredProfile

`fun nSquaredProfile(sa: DoubleArray, ct: DoubleArray, p: DoubleArray, grav: Double): Profile`

**In plain words:** Gives the stability for a whole column of measurements in one call. You need it for a full profile from a ship or a float.

### potEnthalpyFromPt

`fun potEnthalpyFromPt(sa: Double, pt: Double): Double`

**In plain words:** Tells you the heat content of water at the sea surface, from its potential temperature. You need it as a step towards Conservative Temperature.

### potEnthalpyIceFreezing

`fun potEnthalpyIceFreezing(sa: Double, p: Double): Double`

### pressureCoefficientIce

`fun pressureCoefficientIce(t: Double, p: Double): Double`

**In plain words:** The pressure coefficient of ice.

### pressureFreezingCt

`fun pressureFreezingCt(sa: Double, ct: Double): Double`

### pt0FromT

`fun pt0FromT(sa: Double, t: Double, p: Double): Double`

**In plain words:** Tells you what temperature a water parcel would have at the sea surface. You need it to compare water from different depths.

### pt0FromTIce

`fun pt0FromTIce(t: Double, p: Double): Double`

**In plain words:** The potential temperature of ice at zero sea pressure.

### ptFirstDerivatives

`fun ptFirstDerivatives(sa: Double, ct: Double): DoublePair`

**In plain words:** The two first derivatives of potential temperature with Absolute Salinity and Conservative Temperature.

### ptFromCt

`fun ptFromCt(sa: Double, ct: Double): Double`

**In plain words:** Changes Conservative Temperature into potential temperature.

### ptFromEntropy

`fun ptFromEntropy(sa: Double, entropy: Double): Double`

**In plain words:** The potential temperature from specific entropy.

### ptFromT

`fun ptFromT(sa: Double, t: Double, p: Double, pRef: Double): Double`

**In plain words:** Tells you what temperature a water parcel would have if you moved it, without heat exchange, to another pressure. You need it to compare water from different depths.

### ptFromTIce

`fun ptFromTIce(t: Double, p: Double, pRef: Double): Double`

**In plain words:** The potential temperature of ice at a reference pressure.

### rho

`fun rho(sa: Double, ct: Double, p: Double): Double`

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

### rhoIce

`fun rhoIce(t: Double, p: Double): Double`

**In plain words:** Tells you the density of ice. You need it to know how much ice floats above the water.

### rhoT

`fun rhoT(sa: Double, t: Double, p: Double): Double`

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

### saFreezingFromCt

`fun saFreezingFromCt(ct: Double, p: Double): Double`

### saFreezingFromT

`fun saFreezingFromT(t: Double, p: Double): Double`

### saFromRho

`fun saFromRho(rho: Double, ct: Double, p: Double): Double`

### saFromSp

`fun saFromSp(sp: Double, deltaSa: Double): Double`

**In plain words:** Changes the salinity that an instrument reports into Absolute Salinity, when you know the local anomaly. Most other functions of this library need Absolute Salinity.

### sigma0

`fun sigma0(sa: Double, ct: Double): Double`

**In plain words:** Tells you the density that the water would have at the surface, minus 1000 kg/m^3. Oceanographers use it to see which water floats on which.

### sigma1

`fun sigma1(sa: Double, ct: Double): Double`

**In plain words:** The potential density anomaly at 1000 dbar.

### sigma2

`fun sigma2(sa: Double, ct: Double): Double`

**In plain words:** The potential density anomaly at 2000 dbar.

### sigma3

`fun sigma3(sa: Double, ct: Double): Double`

**In plain words:** The potential density anomaly at 3000 dbar.

### sigma4

`fun sigma4(sa: Double, ct: Double): Double`

**In plain words:** The potential density anomaly at 4000 dbar.

### soundSpeed

`fun soundSpeed(sa: Double, ct: Double, p: Double): Double`

**In plain words:** Tells you how fast sound travels in the water.

### soundSpeedIce

`fun soundSpeedIce(t: Double, p: Double): Double`

**In plain words:** The speed of sound in ice.

### soundSpeedT

`fun soundSpeedT(sa: Double, t: Double, p: Double): Double`

**In plain words:** Tells you how fast sound travels in the water. You need it for sonar and for acoustic work.

### spFromSa

`fun spFromSa(sa: Double, deltaSa: Double): Double`

**In plain words:** Changes Absolute Salinity into the salinity that an instrument reports, when you know the local anomaly.

### spFromSr

`fun spFromSr(sr: Double): Double`

**In plain words:** Changes Reference Salinity back into the salinity that an instrument reports.

### specvol

`fun specvol(sa: Double, ct: Double, p: Double): Double`

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills.

### specvolAnomStandard

`fun specvolAnomStandard(sa: Double, ct: Double, p: Double): Double`

### specvolIce

`fun specvolIce(t: Double, p: Double): Double`

**In plain words:** The specific volume of ice.

### specvolT

`fun specvolT(sa: Double, t: Double, p: Double): Double`

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills. It is the inverse of density.

### srFromSp

`fun srFromSp(sp: Double): Double`

**In plain words:** Changes the salinity that an instrument reports into Reference Salinity, a value in g/kg.

### stabilityRatio

`fun stabilityRatio(sa1: Double, ct1: Double, p1: Double, sa2: Double, ct2: Double, p2: Double): Double`

### tFreezing

`fun tFreezing(sa: Double, p: Double): Double`

**In plain words:** Tells you the temperature at which seawater starts to freeze. You need it to know if sea water is near ice.

### tFreezingAir

`fun tFreezingAir(sa: Double, p: Double, saturationFraction: Double): Double`

**In plain words:** Tells you the freezing point of seawater that holds dissolved air. Plain call: `t_freezing_air(sa, p, 1.0)` for fully air-saturated water. With fraction 0 you get `t_freezing`.

### tFreezingDp

`fun tFreezingDp(sa: Double, p: Double): Double`

### tFreezingDsa

`fun tFreezingDsa(sa: Double, p: Double): Double`

### tFromCt

`fun tFromCt(sa: Double, ct: Double, p: Double): Double`

**In plain words:** Changes Conservative Temperature back into the temperature that a thermometer reads at a given depth.

### tFromPt0Ice

`fun tFromPt0Ice(pt0: Double, p: Double): Double`

**In plain words:** The in-situ temperature of ice from its potential temperature at zero sea pressure.

### turnerAngle

`fun turnerAngle(sa1: Double, ct1: Double, p1: Double, sa2: Double, ct2: Double, p2: Double): Double`

### turnerProfile

`fun turnerProfile(sa: DoubleArray, ct: DoubleArray, p: DoubleArray): TurnerProfile`

### version

`fun version(): String`

<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
