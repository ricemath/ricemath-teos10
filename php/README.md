# teos10, for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-teos10/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-teos10/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-teos10/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-teos10/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-teos10/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-teos10/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-teos10/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-teos10/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-teos10/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-teos10/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-teos10/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-teos10/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-teos10/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-teos10/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-teos10/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-teos10/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-teos10/blob/main/cobol/README.md)

ricemath-teos10 is a library for people who work with seawater. It turns a few measurements into useful numbers. You give it the salt content, the temperature and the depth of the water. It tells you, for example, how heavy the water is, how fast sound travels in it and at what temperature it freezes. The numbers follow TEOS-10, the international standard for seawater. Example: you measure water at a depth of 1000 m with a salinity of 35 g/kg and a temperature of 10 degrees C. The library tells you that one cubic metre of it weighs about 1031 kg.

This page is for the PHP package `ricemath/teos10`. It needs PHP 8.2 or later and the PHP extension `ffi`. It has no other package. It calls the C library of this project with FFI. The code runs on PHP 8.2 to 8.5 and gives no PHP message with `error_reporting(E_ALL)`.

## Install

The package is not on Packagist. Install it from a copy of this repository. You need the Rust toolchain, PHP 8.2 or later with the extension `ffi`, and Composer.

1. Build the C library in the folder of the copy:

```sh
cargo build --release -p ricemath-teos10-capi
```

   The library is in `target/release/` (`libricemath_teos10_capi.so` on Linux, `libricemath_teos10_capi.dylib` on macOS, `ricemath_teos10_capi.dll` on Windows).

2. Copy the `php/` folder to your project, for example to `libs/teos10-php/`. Put the C library in `libs/teos10-php/lib/`, or set the variable `RICEMATH_TEOS10_LIB` to its full path.

3. Add a Composer path repository to the `composer.json` of your project, and ask for the package:

```json
{
    "repositories": [
        { "type": "path", "url": "libs/teos10-php" }
    ],
    "require": {
        "ricemath/teos10": "*@dev"
    }
}
```

Then run `composer update` in your project.

The package looks for the C library in this order: the path in `RICEMATH_TEOS10_LIB`, the folder `lib/` of the package, then the search of the system (`LD_LIBRARY_PATH`, `DYLD_LIBRARY_PATH` or `PATH`). When it finds none, `Teos10Exception` names each place that it tried.

### The ffi setting and a web server

The setting `ffi.enable` of `php.ini` has three values. The default is `preload`. With `preload`, FFI works in a command line program, but a web server (PHP-FPM or Apache) refuses it. To use the package in a web server, choose one of these:

- Set `ffi.enable=1` in `php.ini`. Then each script of the server can use FFI.
- Keep `ffi.enable=preload` and load the package in a preload script that you name with `opcache.preload`. This is safer, because only the preload script can start FFI.

For a command line program that you run yourself, `php -d ffi.enable=1 program.php` also works.

## Example

This program uses the package. Its output is below it.

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Teos10\Measured;
use RiceMath\Teos10\Teos10;
use RiceMath\Teos10\Teos10Exception;

// Water at 1000 dbar with Absolute Salinity 35.16504 g/kg and temperature 10 degrees C.
$rho = Teos10::rhoT(35.16504, 10.0, 1000.0);
printf("density: %.6f kg/m^3\n", $rho);

// The same call in float (32 bit) gives a result with fewer digits.
printf("density (float): %.3f kg/m^3\n", Teos10::rhoTF32(35.16504, 10.0, 1000.0));

// A result with a standard deviation: each input is a value with its standard deviation.
$r = Teos10::rhoTMeasured(
    new Measured(35.16504, 0.01),
    new Measured(10.0, 0.01),
    new Measured(1000.0, 1.0),
);
printf("density: %.6f +/- %.6f kg/m^3, note %d\n", $r->value, $r->stdDev, $r->note);

// A call with a wrong input throws one exception class.
try {
    Teos10::rhoT(-1.0, 10.0, 1000.0);
} catch (Teos10Exception $e) {
    printf("error: %s, input %s, position %d\n", $e->kind->name, $e->field, $e->position);
}
```

Output:

```text
density: 1031.432763 kg/m^3
density (float): 1031.432 kg/m^3
density: 1031.432763 +/- 0.009089 kg/m^3, note 0
error: InvalidInput, input sa, position 0
```

## How to read an error

A call that fails throws `RiceMath\Teos10\Teos10Exception`. It is the only exception class of the package. These fields tell you what went wrong:

- `kind`: a value of the enum `ErrorKind`: `InvalidInput` (an input is outside the domain), `NoValue` (the function has no value there), `NoConvergence`, `NullPointer`, `Panic`, `UnknownError`, `InvalidStdDev` (a standard deviation is not valid), `StdDevUnavailable`. `Other` is a fault of the package itself, for example a missing C library or two lists of different lengths.
- `field`: the name of the input that the library rejects, for example `sa`. It can be an empty text.
- `position`: the place of that input in the call, counted from 0, or `null`.
- `reason`: a short text that says why.
- `status`: the status code of the C library (the kind plus 256 times (position + 1)).
- `expected`, `found`, `index`, `expectedValue` and `foundValue`: more facts of the C error. Each one is `null` when the library gives none.

When a call fails, it gives no result.

## How to read a result with a standard deviation

A method with the ending `Measured` takes one `Measured` object for each input (a value and its standard deviation, in the order of the plain call) and gives a `Result`. A function with more than one result gives a list of `Result` objects. The fields of `Result` are:

- `value`: the result, as in the plain call.
- `stdDev`: its standard deviation. The inputs are independent.
- `note`: 0 when there is nothing to say. 1 (`near_limit`) means that an input is within 2 standard deviations of the edge of its range. 2 (`unavailable`) means that `value` and `stdDev` are NaN. The status code of a note is the kind plus 256 times (position + 1).
- `noteText`: the text of the note, or `null`.
- `gradient`: the derivatives with respect to each input. The `Measured` methods leave it `null`.

A method with the ending `Propagate` takes a list of values, a list of standard deviations and, when the inputs depend on each other, a correlation matrix (a list of rows). It gives a list of `Result` objects with the `gradient` filled. Functions with the integer orders (`gibbs`, `gibbsIce`) take the orders first.

## Whole columns

`Bulk::call($name, $columns)` runs one function over whole columns of numbers. `$name` is the C name without the prefix, for example `rho_t`. `$columns` is a list with one list of numbers for each input. The result has `columns` (one list for each result) and `status` (0 for a good row). A bad row has NaN and a status that is not 0. `Bulk::functionId`, `Bulk::inputCount` and `Bulk::outputCount` give the id of a function and its numbers of columns. The calls with statistics (`bulk_call_stats` and the three merge calls) are not in this package.

`Info::version()` gives the version of the C library.

## Functions

Units: Absolute Salinity in g/kg, Practical Salinity has no unit, temperatures in degrees C, sea pressure in dbar, gravity in m/s^2. The methods are static methods of `RiceMath\Teos10\Teos10`. A name with `F32` at the end is the form with 32 bit numbers (`float` in C). The name with `Measured` at the end takes a `Measured` object for each input, and the name with `Propagate` at the end takes lists, as described above. The two forms share the line of the plain function. A function with a list as input (`list` in the table) takes a PHP list of numbers. Each function has a line in the table; the sections after the table give the words of the shared function page.

<!-- functions:begin -->

| Function | Inputs (unit) | Result (unit) | Other forms |
|---|---|---|---|
| `adiabaticLapseRateIce` | `t` (degrees C), `p` (dbar) | K/Pa | float: `adiabaticLapseRateIceF32`; uncertain: `adiabaticLapseRateIceMeasured`; `adiabaticLapseRateIcePropagate` |
| `adiabaticLapseRateIceI64` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `adiabaticLapseRateIceRatio` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `alpha` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | Thermal expansion coefficient in 1/K | float: `alphaF32`; uncertain: `alphaMeasured`; `alphaPropagate` |
| `alphaI64` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `alphaOnBeta` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | (g/kg)/K | float: `alphaOnBetaF32`; uncertain: `alphaOnBetaMeasured`; `alphaOnBetaPropagate` |
| `alphaOnBetaI64` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `alphaOnBetaRatio` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `alphaRatio` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `alphaWrtT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Thermal expansion coefficient in 1/K | float: `alphaWrtTF32`; uncertain: `alphaWrtTMeasured`; `alphaWrtTPropagate` |
| `alphaWrtTI64` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `alphaWrtTIce` | `t` (degrees C), `p` (dbar) | 1/K | float: `alphaWrtTIceF32`; uncertain: `alphaWrtTIceMeasured`; `alphaWrtTIcePropagate` |
| `alphaWrtTIceI64` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `alphaWrtTIceRatio` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `alphaWrtTRatio` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `beta` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | Haline contraction coefficient in kg/g | float: `betaF32`; uncertain: `betaMeasured`; `betaPropagate` |
| `betaConstT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Haline contraction coefficient in kg/g | float: `betaConstTF32`; uncertain: `betaConstTMeasured`; `betaConstTPropagate` |
| `betaConstTI64` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `betaConstTRatio` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `betaI64` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `betaRatio` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `chemPotentialRelativeT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Relative chemical potential in J/g | float: `chemPotentialRelativeTF32`; uncertain: `chemPotentialRelativeTMeasured`; `chemPotentialRelativeTPropagate` |
| `chemPotentialRelativeTI64` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `chemPotentialRelativeTRatio` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `chemPotentialWaterIce` | `t` (degrees C), `p` (dbar) | J/kg | float: `chemPotentialWaterIceF32`; uncertain: `chemPotentialWaterIceMeasured`; `chemPotentialWaterIcePropagate` |
| `chemPotentialWaterIceI64` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `chemPotentialWaterIceRatio` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `chemPotentialWaterT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Chemical potential in J/g | float: `chemPotentialWaterTF32`; uncertain: `chemPotentialWaterTMeasured`; `chemPotentialWaterTPropagate` |
| `chemPotentialWaterTI64` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `chemPotentialWaterTRatio` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `coriolis` | `lat` (degrees) | the value that the function name says (unit: see the C page) | float: `coriolisF32`; uncertain: `coriolisMeasured`; `coriolisPropagate` |
| `coriolisI64` | `lat` (degrees) | the value that the function name says (unit: see the C page) | none |
| `coriolisRatio` | `lat` (degrees) | the value that the function name says (unit: see the C page) | none |
| `cpIce` | `t` (degrees C), `p` (dbar) | J/(kg K) | float: `cpIceF32`; uncertain: `cpIceMeasured`; `cpIcePropagate` |
| `cpIceI64` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `cpIceRatio` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `cpT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Isobaric heat capacity in J/(kg K) | float: `cpTF32`; uncertain: `cpTMeasured`; `cpTPropagate` |
| `cpTI64` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `cpTRatio` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `ctFirstDerivatives` | `sa` (g/kg), `pt` (degrees C) | K per (g/kg) and K per K | float: `ctFirstDerivativesF32`; uncertain: `ctFirstDerivativesMeasured`; `ctFirstDerivativesPropagate` |
| `ctFirstDerivativesWrtT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | K per (g/kg), K per K and K per Pa | float: `ctFirstDerivativesWrtTF32`; uncertain: `ctFirstDerivativesWrtTMeasured`; `ctFirstDerivativesWrtTPropagate` |
| `ctFreezing` | `sa` (g/kg), `p` (dbar) | Freezing Conservative Temperature in degrees C | float: `ctFreezingF32`; uncertain: `ctFreezingMeasured`; `ctFreezingPropagate` |
| `ctFreezingAir` | `sa` (g/kg), `p` (dbar), `saturation_fraction` (no unit) | Freezing Conservative Temperature in degrees C | float: `ctFreezingAirF32`; uncertain: `ctFreezingAirMeasured`; `ctFreezingAirPropagate` |
| `ctFreezingAirI64` | `sa` (g/kg), `p` (dbar), `saturation_fraction` (no unit) | the value that the function name says (unit: see the C page) | none |
| `ctFreezingAirRatio` | `sa` (g/kg), `p` (dbar), `saturation_fraction` (no unit) | the value that the function name says (unit: see the C page) | none |
| `ctFreezingFirstDerivatives` | `sa` (g/kg), `p` (dbar) | K per (g/kg) and K per Pa, in that order | float: `ctFreezingFirstDerivativesF32`; uncertain: `ctFreezingFirstDerivativesMeasured`; `ctFreezingFirstDerivativesPropagate` |
| `ctFreezingI64` | `sa` (g/kg), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `ctFreezingRatio` | `sa` (g/kg), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `ctFromEnthalpy` | `sa` (g/kg), `h` (J/kg), `p` (dbar) | degrees C | float: `ctFromEnthalpyF32`; uncertain: `ctFromEnthalpyMeasured`; `ctFromEnthalpyPropagate` |
| `ctFromEnthalpyI64` | `sa` (g/kg), `h` (J/kg), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `ctFromEnthalpyRatio` | `sa` (g/kg), `h` (J/kg), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `ctFromEntropy` | `sa` (g/kg), `entropy` (J/(kg K)) | degrees C | float: `ctFromEntropyF32`; uncertain: `ctFromEntropyMeasured`; `ctFromEntropyPropagate` |
| `ctFromEntropyI64` | `sa` (g/kg), `entropy` (J/(kg K)) | the value that the function name says (unit: see the C page) | none |
| `ctFromEntropyRatio` | `sa` (g/kg), `entropy` (J/(kg K)) | the value that the function name says (unit: see the C page) | none |
| `ctFromPt` | `sa` (g/kg), `pt` (degrees C) | Conservative Temperature in degrees C | float: `ctFromPtF32`; uncertain: `ctFromPtMeasured`; `ctFromPtPropagate` |
| `ctFromPtI64` | `sa` (g/kg), `pt` (degrees C) | the value that the function name says (unit: see the C page) | none |
| `ctFromPtRatio` | `sa` (g/kg), `pt` (degrees C) | the value that the function name says (unit: see the C page) | none |
| `ctFromT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Conservative Temperature in degrees C | float: `ctFromTF32`; uncertain: `ctFromTMeasured`; `ctFromTPropagate` |
| `ctFromTI64` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `ctFromTRatio` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `ctMaxdensity` | `sa` (g/kg), `p` (dbar) | degrees C | float: `ctMaxdensityF32`; uncertain: `ctMaxdensityMeasured`; `ctMaxdensityPropagate` |
| `ctMaxdensityI64` | `sa` (g/kg), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `ctMaxdensityRatio` | `sa` (g/kg), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `dilutionCoefficientT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Dilution coefficient in J/g | float: `dilutionCoefficientTF32`; uncertain: `dilutionCoefficientTMeasured`; `dilutionCoefficientTPropagate` |
| `dilutionCoefficientTI64` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `dilutionCoefficientTRatio` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `dynamicEnthalpy` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | J/kg | float: `dynamicEnthalpyF32`; uncertain: `dynamicEnthalpyMeasured`; `dynamicEnthalpyPropagate` |
| `dynamicEnthalpyI64` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `dynamicEnthalpyRatio` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `enthalpy` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | float: `enthalpyF32`; uncertain: `enthalpyMeasured`; `enthalpyPropagate` |
| `enthalpyI64` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `enthalpyIce` | `t` (degrees C), `p` (dbar) | J/kg | float: `enthalpyIceF32`; uncertain: `enthalpyIceMeasured`; `enthalpyIcePropagate` |
| `enthalpyIceI64` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `enthalpyIceRatio` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `enthalpyRatio` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `enthalpyT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Specific enthalpy in J/kg | float: `enthalpyTF32`; uncertain: `enthalpyTMeasured`; `enthalpyTPropagate` |
| `enthalpyTI64` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `enthalpyTRatio` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `entropyFromCt` | `sa` (g/kg), `ct` (degrees C) | J/(kg K) | float: `entropyFromCtF32`; uncertain: `entropyFromCtMeasured`; `entropyFromCtPropagate` |
| `entropyFromCtI64` | `sa` (g/kg), `ct` (degrees C) | the value that the function name says (unit: see the C page) | none |
| `entropyFromCtRatio` | `sa` (g/kg), `ct` (degrees C) | the value that the function name says (unit: see the C page) | none |
| `entropyFromPt` | `sa` (g/kg), `pt` (degrees C) | J/(kg K) | float: `entropyFromPtF32`; uncertain: `entropyFromPtMeasured`; `entropyFromPtPropagate` |
| `entropyFromPtI64` | `sa` (g/kg), `pt` (degrees C) | the value that the function name says (unit: see the C page) | none |
| `entropyFromPtRatio` | `sa` (g/kg), `pt` (degrees C) | the value that the function name says (unit: see the C page) | none |
| `entropyIce` | `t` (degrees C), `p` (dbar) | J/(kg K) | float: `entropyIceF32`; uncertain: `entropyIceMeasured`; `entropyIcePropagate` |
| `entropyIceI64` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `entropyIceRatio` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `entropyT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Specific entropy in J/(kg K) | float: `entropyTF32`; uncertain: `entropyTMeasured`; `entropyTPropagate` |
| `entropyTI64` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `entropyTRatio` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `frazilProperties` | `sa_bulk` (g/kg), `h_bulk` (J/kg), `p` (dbar) | the value that the function name says (unit: see the C page) | float: `frazilPropertiesF32`; uncertain: `frazilPropertiesMeasured`; `frazilPropertiesPropagate` |
| `frazilPropertiesPotential` | `sa_bulk` (g/kg), `h_pot_bulk` (J/kg), `p` (dbar) | the value that the function name says (unit: see the C page) | float: `frazilPropertiesPotentialF32`; uncertain: `frazilPropertiesPotentialMeasured`; `frazilPropertiesPotentialPropagate` |
| `frazilRatiosAdiabatic` | `sa` (g/kg), `p` (dbar), `w_ih` (kg/kg) | the value that the function name says (unit: see the C page) | float: `frazilRatiosAdiabaticF32`; uncertain: `frazilRatiosAdiabaticMeasured`; `frazilRatiosAdiabaticPropagate` |
| `geoStrfDynHeightTrapz` | `sa` (list, g/kg), `ct` (list, degrees C), `p` (list, dbar), `p_ref` (dbar) | the value that the function name says (unit: see the C page) | float: `geoStrfDynHeightTrapzF32` |
| `geoStrfMontgomeryTrapz` | `sa` (list, g/kg), `ct` (list, degrees C), `p` (list, dbar), `p_ref` (dbar) | the value that the function name says (unit: see the C page) | float: `geoStrfMontgomeryTrapzF32` |
| `geostrophicVelocity` | `strf_a` (no unit), `strf_b` (no unit), `distance` (m), `lat` (degrees) | the value that the function name says (unit: see the C page) | float: `geostrophicVelocityF32`; uncertain: `geostrophicVelocityMeasured`; `geostrophicVelocityPropagate` |
| `geostrophicVelocityI64` | `strf_a` (no unit), `strf_b` (no unit), `distance` (m), `lat` (degrees) | the value that the function name says (unit: see the C page) | none |
| `geostrophicVelocityRatio` | `strf_a` (no unit), `strf_b` (no unit), `distance` (m), `lat` (degrees) | the value that the function name says (unit: see the C page) | none |
| `gibbs` | `ns` (integer order), `nt` (integer order), `np` (integer order), `sa` (g/kg), `t` (degrees C), `p` (dbar) | The Gibbs energy in J/kg, or the chosen rate of change | float: `gibbsF32`; uncertain: `gibbsMeasured`; `gibbsPropagate` |
| `gibbsI64` | `ns` (integer order), `nt` (integer order), `np` (integer order), `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `gibbsIce` | `nt` (integer order), `np` (integer order), `t` (degrees C), `p` (dbar) | The Gibbs energy of ice in J/kg, or the chosen rate of change | float: `gibbsIceF32`; uncertain: `gibbsIceMeasured`; `gibbsIcePropagate` |
| `gibbsIceI64` | `nt` (integer order), `np` (integer order), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `gibbsIceRatio` | `nt` (integer order), `np` (integer order), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `gibbsRatio` | `ns` (integer order), `nt` (integer order), `np` (integer order), `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `grav` | `lat` (degrees), `z` (m) | the value that the function name says (unit: see the C page) | float: `gravF32`; uncertain: `gravMeasured`; `gravPropagate` |
| `gravI64` | `lat` (degrees), `z` (m) | the value that the function name says (unit: see the C page) | none |
| `gravRatio` | `lat` (degrees), `z` (m) | the value that the function name says (unit: see the C page) | none |
| `helmholtzEnergyIce` | `t` (degrees C), `p` (dbar) | J/kg | float: `helmholtzEnergyIceF32`; uncertain: `helmholtzEnergyIceMeasured`; `helmholtzEnergyIcePropagate` |
| `helmholtzEnergyIceI64` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `helmholtzEnergyIceRatio` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `internalEnergy` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | float: `internalEnergyF32`; uncertain: `internalEnergyMeasured`; `internalEnergyPropagate` |
| `internalEnergyI64` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `internalEnergyIce` | `t` (degrees C), `p` (dbar) | J/kg | float: `internalEnergyIceF32`; uncertain: `internalEnergyIceMeasured`; `internalEnergyIcePropagate` |
| `internalEnergyIceI64` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `internalEnergyIceRatio` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `internalEnergyRatio` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `internalEnergyT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Specific internal energy in J/kg | float: `internalEnergyTF32`; uncertain: `internalEnergyTMeasured`; `internalEnergyTPropagate` |
| `internalEnergyTI64` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `internalEnergyTRatio` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `kappa` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | float: `kappaF32`; uncertain: `kappaMeasured`; `kappaPropagate` |
| `kappaConstT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Isothermal compressibility in 1/Pa | float: `kappaConstTF32`; uncertain: `kappaConstTMeasured`; `kappaConstTPropagate` |
| `kappaConstTI64` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `kappaConstTRatio` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `kappaI64` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `kappaIce` | `t` (degrees C), `p` (dbar) | 1/Pa | float: `kappaIceF32`; uncertain: `kappaIceMeasured`; `kappaIcePropagate` |
| `kappaIceI64` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `kappaIceRatio` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `kappaRatio` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `kappaT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Isentropic compressibility in 1/Pa | float: `kappaTF32`; uncertain: `kappaTMeasured`; `kappaTPropagate` |
| `kappaTI64` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `kappaTIce` | `t` (degrees C), `p` (dbar) | 1/Pa | float: `kappaTIceF32`; uncertain: `kappaTIceMeasured`; `kappaTIcePropagate` |
| `kappaTIceI64` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `kappaTIceRatio` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `kappaTRatio` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `latentheatMelting` | `sa` (g/kg), `p` (dbar) | the value that the function name says (unit: see the C page) | float: `latentheatMeltingF32`; uncertain: `latentheatMeltingMeasured`; `latentheatMeltingPropagate` |
| `latentheatMeltingI64` | `sa` (g/kg), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `latentheatMeltingRatio` | `sa` (g/kg), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `meltingIceEquilibriumSaCtRatio` | `sa` (g/kg), `p` (dbar) | the value that the function name says (unit: see the C page) | float: `meltingIceEquilibriumSaCtRatioF32`; uncertain: `meltingIceEquilibriumSaCtRatioMeasured`; `meltingIceEquilibriumSaCtRatioPropagate` |
| `meltingIceEquilibriumSaCtRatioI64` | `sa` (g/kg), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `meltingIceEquilibriumSaCtRatioRatio` | `sa` (g/kg), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `meltingIceIntoSeawater` | `sa` (g/kg), `ct` (degrees C), `p` (dbar), `w_ih` (kg/kg), `t_ih` (degrees C) | the value that the function name says (unit: see the C page) | float: `meltingIceIntoSeawaterF32`; uncertain: `meltingIceIntoSeawaterMeasured`; `meltingIceIntoSeawaterPropagate` |
| `meltingIceSaCtRatio` | `sa` (g/kg), `ct` (degrees C), `p` (dbar), `t_ih` (degrees C) | the value that the function name says (unit: see the C page) | float: `meltingIceSaCtRatioF32`; uncertain: `meltingIceSaCtRatioMeasured`; `meltingIceSaCtRatioPropagate` |
| `meltingIceSaCtRatioI64` | `sa` (g/kg), `ct` (degrees C), `p` (dbar), `t_ih` (degrees C) | the value that the function name says (unit: see the C page) | none |
| `meltingIceSaCtRatioRatio` | `sa` (g/kg), `ct` (degrees C), `p` (dbar), `t_ih` (degrees C) | the value that the function name says (unit: see the C page) | none |
| `nSquared` | `sa1` (g/kg), `ct1` (degrees C), `p1` (dbar), `sa2` (g/kg), `ct2` (degrees C), `p2` (dbar), `grav` (m/s^2) | The squared buoyancy frequency in 1/s^2 | float: `nSquaredF32`; uncertain: `nSquaredMeasured`; `nSquaredPropagate` |
| `nSquaredI64` | `sa1` (g/kg), `ct1` (degrees C), `p1` (dbar), `sa2` (g/kg), `ct2` (degrees C), `p2` (dbar), `grav` (m/s^2) | the value that the function name says (unit: see the C page) | none |
| `nSquaredProfile` | `sa` (list, g/kg), `ct` (list, degrees C), `p` (list, dbar), `grav` (m/s^2) | Nothing. It writes the stability of each pair into `n2` and the middle pressure into `p_mid` | float: `nSquaredProfileF32` |
| `nSquaredRatio` | `sa1` (g/kg), `ct1` (degrees C), `p1` (dbar), `sa2` (g/kg), `ct2` (degrees C), `p2` (dbar), `grav` (m/s^2) | the value that the function name says (unit: see the C page) | none |
| `potEnthalpyFromPt` | `sa` (g/kg), `pt` (degrees C) | Potential enthalpy in J/kg | float: `potEnthalpyFromPtF32`; uncertain: `potEnthalpyFromPtMeasured`; `potEnthalpyFromPtPropagate` |
| `potEnthalpyFromPtI64` | `sa` (g/kg), `pt` (degrees C) | the value that the function name says (unit: see the C page) | none |
| `potEnthalpyFromPtRatio` | `sa` (g/kg), `pt` (degrees C) | the value that the function name says (unit: see the C page) | none |
| `potEnthalpyIceFreezing` | `sa` (g/kg), `p` (dbar) | the value that the function name says (unit: see the C page) | float: `potEnthalpyIceFreezingF32`; uncertain: `potEnthalpyIceFreezingMeasured`; `potEnthalpyIceFreezingPropagate` |
| `potEnthalpyIceFreezingI64` | `sa` (g/kg), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `potEnthalpyIceFreezingRatio` | `sa` (g/kg), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `pressureCoefficientIce` | `t` (degrees C), `p` (dbar) | Pa/K | float: `pressureCoefficientIceF32`; uncertain: `pressureCoefficientIceMeasured`; `pressureCoefficientIcePropagate` |
| `pressureCoefficientIceI64` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `pressureCoefficientIceRatio` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `pressureFreezingCt` | `sa` (g/kg), `ct` (degrees C) | the value that the function name says (unit: see the C page) | float: `pressureFreezingCtF32`; uncertain: `pressureFreezingCtMeasured`; `pressureFreezingCtPropagate` |
| `pressureFreezingCtI64` | `sa` (g/kg), `ct` (degrees C) | the value that the function name says (unit: see the C page) | none |
| `pressureFreezingCtRatio` | `sa` (g/kg), `ct` (degrees C) | the value that the function name says (unit: see the C page) | none |
| `pt0FromT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Potential temperature at sea pressure 0, in degrees C | float: `pt0FromTF32`; uncertain: `pt0FromTMeasured`; `pt0FromTPropagate` |
| `pt0FromTI64` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `pt0FromTIce` | `t` (degrees C), `p` (dbar) | degrees C | float: `pt0FromTIceF32`; uncertain: `pt0FromTIceMeasured`; `pt0FromTIcePropagate` |
| `pt0FromTIceI64` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `pt0FromTIceRatio` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `pt0FromTRatio` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `ptFirstDerivatives` | `sa` (g/kg), `ct` (degrees C) | K per (g/kg) and K per K | float: `ptFirstDerivativesF32`; uncertain: `ptFirstDerivativesMeasured`; `ptFirstDerivativesPropagate` |
| `ptFromCt` | `sa` (g/kg), `ct` (degrees C) | Potential temperature in degrees C | float: `ptFromCtF32`; uncertain: `ptFromCtMeasured`; `ptFromCtPropagate` |
| `ptFromCtI64` | `sa` (g/kg), `ct` (degrees C) | the value that the function name says (unit: see the C page) | none |
| `ptFromCtRatio` | `sa` (g/kg), `ct` (degrees C) | the value that the function name says (unit: see the C page) | none |
| `ptFromEntropy` | `sa` (g/kg), `entropy` (J/(kg K)) | degrees C | float: `ptFromEntropyF32`; uncertain: `ptFromEntropyMeasured`; `ptFromEntropyPropagate` |
| `ptFromEntropyI64` | `sa` (g/kg), `entropy` (J/(kg K)) | the value that the function name says (unit: see the C page) | none |
| `ptFromEntropyRatio` | `sa` (g/kg), `entropy` (J/(kg K)) | the value that the function name says (unit: see the C page) | none |
| `ptFromT` | `sa` (g/kg), `t` (degrees C), `p` (dbar), `p_ref` (dbar) | Potential temperature in degrees C | float: `ptFromTF32`; uncertain: `ptFromTMeasured`; `ptFromTPropagate` |
| `ptFromTI64` | `sa` (g/kg), `t` (degrees C), `p` (dbar), `p_ref` (dbar) | the value that the function name says (unit: see the C page) | none |
| `ptFromTIce` | `t` (degrees C), `p` (dbar), `p_ref` (dbar) | degrees C | float: `ptFromTIceF32`; uncertain: `ptFromTIceMeasured`; `ptFromTIcePropagate` |
| `ptFromTIceI64` | `t` (degrees C), `p` (dbar), `p_ref` (dbar) | the value that the function name says (unit: see the C page) | none |
| `ptFromTIceRatio` | `t` (degrees C), `p` (dbar), `p_ref` (dbar) | the value that the function name says (unit: see the C page) | none |
| `ptFromTRatio` | `sa` (g/kg), `t` (degrees C), `p` (dbar), `p_ref` (dbar) | the value that the function name says (unit: see the C page) | none |
| `rho` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | Density in kg/m^3 | float: `rhoF32`; uncertain: `rhoMeasured`; `rhoPropagate` |
| `rhoI64` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `rhoIce` | `t` (degrees C), `p` (dbar) | Density in kg/m^3 | float: `rhoIceF32`; uncertain: `rhoIceMeasured`; `rhoIcePropagate` |
| `rhoIceI64` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `rhoIceRatio` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `rhoRatio` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `rhoT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Density in kg/m^3 | float: `rhoTF32`; uncertain: `rhoTMeasured`; `rhoTPropagate` |
| `rhoTI64` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `rhoTRatio` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `saFreezingFromCt` | `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | float: `saFreezingFromCtF32`; uncertain: `saFreezingFromCtMeasured`; `saFreezingFromCtPropagate` |
| `saFreezingFromCtI64` | `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `saFreezingFromCtRatio` | `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `saFreezingFromT` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | float: `saFreezingFromTF32`; uncertain: `saFreezingFromTMeasured`; `saFreezingFromTPropagate` |
| `saFreezingFromTI64` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `saFreezingFromTRatio` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `saFromRho` | `rho` (kg/m^3), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | float: `saFromRhoF32`; uncertain: `saFromRhoMeasured`; `saFromRhoPropagate` |
| `saFromRhoI64` | `rho` (kg/m^3), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `saFromRhoRatio` | `rho` (kg/m^3), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `saFromSp` | `sp` (no unit), `delta_sa` (g/kg) | Absolute Salinity in g/kg | float: `saFromSpF32`; uncertain: `saFromSpMeasured`; `saFromSpPropagate` |
| `saFromSpI64` | `sp` (no unit), `delta_sa` (g/kg) | the value that the function name says (unit: see the C page) | none |
| `saFromSpRatio` | `sp` (no unit), `delta_sa` (g/kg) | the value that the function name says (unit: see the C page) | none |
| `sigma0` | `sa` (g/kg), `ct` (degrees C) | Potential density anomaly in kg/m^3 | float: `sigma0F32`; uncertain: `sigma0Measured`; `sigma0Propagate` |
| `sigma0I64` | `sa` (g/kg), `ct` (degrees C) | the value that the function name says (unit: see the C page) | none |
| `sigma0Ratio` | `sa` (g/kg), `ct` (degrees C) | the value that the function name says (unit: see the C page) | none |
| `sigma1` | `sa` (g/kg), `ct` (degrees C) | kg/m^3 | float: `sigma1F32`; uncertain: `sigma1Measured`; `sigma1Propagate` |
| `sigma1I64` | `sa` (g/kg), `ct` (degrees C) | the value that the function name says (unit: see the C page) | none |
| `sigma1Ratio` | `sa` (g/kg), `ct` (degrees C) | the value that the function name says (unit: see the C page) | none |
| `sigma2` | `sa` (g/kg), `ct` (degrees C) | kg/m^3 | float: `sigma2F32`; uncertain: `sigma2Measured`; `sigma2Propagate` |
| `sigma2I64` | `sa` (g/kg), `ct` (degrees C) | the value that the function name says (unit: see the C page) | none |
| `sigma2Ratio` | `sa` (g/kg), `ct` (degrees C) | the value that the function name says (unit: see the C page) | none |
| `sigma3` | `sa` (g/kg), `ct` (degrees C) | kg/m^3 | float: `sigma3F32`; uncertain: `sigma3Measured`; `sigma3Propagate` |
| `sigma3I64` | `sa` (g/kg), `ct` (degrees C) | the value that the function name says (unit: see the C page) | none |
| `sigma3Ratio` | `sa` (g/kg), `ct` (degrees C) | the value that the function name says (unit: see the C page) | none |
| `sigma4` | `sa` (g/kg), `ct` (degrees C) | kg/m^3 | float: `sigma4F32`; uncertain: `sigma4Measured`; `sigma4Propagate` |
| `sigma4I64` | `sa` (g/kg), `ct` (degrees C) | the value that the function name says (unit: see the C page) | none |
| `sigma4Ratio` | `sa` (g/kg), `ct` (degrees C) | the value that the function name says (unit: see the C page) | none |
| `soundSpeed` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | Sound speed in m/s | float: `soundSpeedF32`; uncertain: `soundSpeedMeasured`; `soundSpeedPropagate` |
| `soundSpeedI64` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `soundSpeedIce` | `t` (degrees C), `p` (dbar) | m/s | float: `soundSpeedIceF32`; uncertain: `soundSpeedIceMeasured`; `soundSpeedIcePropagate` |
| `soundSpeedIceI64` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `soundSpeedIceRatio` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `soundSpeedRatio` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `soundSpeedT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Sound speed in m/s | float: `soundSpeedTF32`; uncertain: `soundSpeedTMeasured`; `soundSpeedTPropagate` |
| `soundSpeedTI64` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `soundSpeedTRatio` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `spFromSa` | `sa` (g/kg), `delta_sa` (g/kg) | Practical Salinity, with no unit | float: `spFromSaF32`; uncertain: `spFromSaMeasured`; `spFromSaPropagate` |
| `spFromSaI64` | `sa` (g/kg), `delta_sa` (g/kg) | the value that the function name says (unit: see the C page) | none |
| `spFromSaRatio` | `sa` (g/kg), `delta_sa` (g/kg) | the value that the function name says (unit: see the C page) | none |
| `spFromSr` | `sr` (g/kg) | Practical Salinity, with no unit | float: `spFromSrF32`; uncertain: `spFromSrMeasured`; `spFromSrPropagate` |
| `spFromSrI64` | `sr` (g/kg) | the value that the function name says (unit: see the C page) | none |
| `spFromSrRatio` | `sr` (g/kg) | the value that the function name says (unit: see the C page) | none |
| `specvol` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | Specific volume in m^3/kg | float: `specvolF32`; uncertain: `specvolMeasured`; `specvolPropagate` |
| `specvolAnomStandard` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | float: `specvolAnomStandardF32`; uncertain: `specvolAnomStandardMeasured`; `specvolAnomStandardPropagate` |
| `specvolAnomStandardI64` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `specvolAnomStandardRatio` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `specvolI64` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `specvolIce` | `t` (degrees C), `p` (dbar) | m^3/kg | float: `specvolIceF32`; uncertain: `specvolIceMeasured`; `specvolIcePropagate` |
| `specvolIceI64` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `specvolIceRatio` | `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `specvolRatio` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `specvolT` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | Specific volume in m^3/kg | float: `specvolTF32`; uncertain: `specvolTMeasured`; `specvolTPropagate` |
| `specvolTI64` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `specvolTRatio` | `sa` (g/kg), `t` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `srFromSp` | `sp` (no unit) | Reference Salinity in g/kg | float: `srFromSpF32`; uncertain: `srFromSpMeasured`; `srFromSpPropagate` |
| `srFromSpI64` | `sp` (no unit) | the value that the function name says (unit: see the C page) | none |
| `srFromSpRatio` | `sp` (no unit) | the value that the function name says (unit: see the C page) | none |
| `stabilityRatio` | `sa1` (g/kg), `ct1` (degrees C), `p1` (dbar), `sa2` (g/kg), `ct2` (degrees C), `p2` (dbar) | the value that the function name says (unit: see the C page) | float: `stabilityRatioF32`; uncertain: `stabilityRatioMeasured`; `stabilityRatioPropagate` |
| `stabilityRatioI64` | `sa1` (g/kg), `ct1` (degrees C), `p1` (dbar), `sa2` (g/kg), `ct2` (degrees C), `p2` (dbar) | the value that the function name says (unit: see the C page) | none |
| `stabilityRatioRatio` | `sa1` (g/kg), `ct1` (degrees C), `p1` (dbar), `sa2` (g/kg), `ct2` (degrees C), `p2` (dbar) | the value that the function name says (unit: see the C page) | none |
| `tFreezing` | `sa` (g/kg), `p` (dbar) | Freezing temperature in degrees C | float: `tFreezingF32`; uncertain: `tFreezingMeasured`; `tFreezingPropagate` |
| `tFreezingAir` | `sa` (g/kg), `p` (dbar), `saturation_fraction` (no unit) | Freezing temperature in degrees C | float: `tFreezingAirF32`; uncertain: `tFreezingAirMeasured`; `tFreezingAirPropagate` |
| `tFreezingAirI64` | `sa` (g/kg), `p` (dbar), `saturation_fraction` (no unit) | the value that the function name says (unit: see the C page) | none |
| `tFreezingAirRatio` | `sa` (g/kg), `p` (dbar), `saturation_fraction` (no unit) | the value that the function name says (unit: see the C page) | none |
| `tFreezingDp` | `sa` (g/kg), `p` (dbar) | the value that the function name says (unit: see the C page) | float: `tFreezingDpF32`; uncertain: `tFreezingDpMeasured`; `tFreezingDpPropagate` |
| `tFreezingDpI64` | `sa` (g/kg), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `tFreezingDpRatio` | `sa` (g/kg), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `tFreezingDsa` | `sa` (g/kg), `p` (dbar) | the value that the function name says (unit: see the C page) | float: `tFreezingDsaF32`; uncertain: `tFreezingDsaMeasured`; `tFreezingDsaPropagate` |
| `tFreezingDsaI64` | `sa` (g/kg), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `tFreezingDsaRatio` | `sa` (g/kg), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `tFreezingI64` | `sa` (g/kg), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `tFreezingRatio` | `sa` (g/kg), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `tFromCt` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | In-situ temperature in degrees C | float: `tFromCtF32`; uncertain: `tFromCtMeasured`; `tFromCtPropagate` |
| `tFromCtI64` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `tFromCtRatio` | `sa` (g/kg), `ct` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `tFromPt0Ice` | `pt0` (degrees C), `p` (dbar) | degrees C | float: `tFromPt0IceF32`; uncertain: `tFromPt0IceMeasured`; `tFromPt0IcePropagate` |
| `tFromPt0IceI64` | `pt0` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `tFromPt0IceRatio` | `pt0` (degrees C), `p` (dbar) | the value that the function name says (unit: see the C page) | none |
| `turnerAngle` | `sa1` (g/kg), `ct1` (degrees C), `p1` (dbar), `sa2` (g/kg), `ct2` (degrees C), `p2` (dbar) | the value that the function name says (unit: see the C page) | float: `turnerAngleF32`; uncertain: `turnerAngleMeasured`; `turnerAnglePropagate` |
| `turnerAngleI64` | `sa1` (g/kg), `ct1` (degrees C), `p1` (dbar), `sa2` (g/kg), `ct2` (degrees C), `p2` (dbar) | the value that the function name says (unit: see the C page) | none |
| `turnerAngleRatio` | `sa1` (g/kg), `ct1` (degrees C), `p1` (dbar), `sa2` (g/kg), `ct2` (degrees C), `p2` (dbar) | the value that the function name says (unit: see the C page) | none |
| `turnerProfile` | `sa` (list, g/kg), `ct` (list, degrees C), `p` (list, dbar) | the value that the function name says (unit: see the C page) | float: `turnerProfileF32` |

### adiabaticLapseRateIce

`Teos10::adiabaticLapseRateIce(float $t, float $p)`

**In plain words:** The adiabatic lapse rate of ice.

### alpha

`Teos10::alpha(float $sa, float $ct, float $p)`

**In plain words:** Tells you how much the water expands when its Conservative Temperature rises.

### alphaOnBeta

`Teos10::alphaOnBeta(float $sa, float $ct, float $p)`

**In plain words:** The ratio of thermal expansion to haline contraction.

### alphaWrtT

`Teos10::alphaWrtT(float $sa, float $t, float $p)`

**In plain words:** Tells you how much the water expands when it gets warmer.

### alphaWrtTIce

`Teos10::alphaWrtTIce(float $t, float $p)`

**In plain words:** The thermal expansion coefficient of ice.

### beta

`Teos10::beta(float $sa, float $ct, float $p)`

**In plain words:** Tells you how much the water shrinks when you add salt and keep Conservative Temperature constant.

### betaConstT

`Teos10::betaConstT(float $sa, float $t, float $p)`

**In plain words:** Tells you how much the water shrinks when you add salt.

### chemPotentialRelativeT

`Teos10::chemPotentialRelativeT(float $sa, float $t, float $p)`

**In plain words:** Tells you the chemical potential of the salt relative to the water.

### chemPotentialWaterIce

`Teos10::chemPotentialWaterIce(float $t, float $p)`

**In plain words:** The chemical potential of water in ice.

### chemPotentialWaterT

`Teos10::chemPotentialWaterT(float $sa, float $t, float $p)`

**In plain words:** Tells you the chemical potential of the water itself in seawater.

### cpIce

`Teos10::cpIce(float $t, float $p)`

**In plain words:** The isobaric heat capacity of ice.

### cpT

`Teos10::cpT(float $sa, float $t, float $p)`

**In plain words:** Tells you how much heat 1 kg of water takes in to warm up by 1 degree at a constant pressure.

### ctFirstDerivatives

`Teos10::ctFirstDerivatives(float $sa, float $pt)`

**In plain words:** The two first derivatives of Conservative Temperature with Absolute Salinity and potential temperature.

### ctFirstDerivativesWrtT

`Teos10::ctFirstDerivativesWrtT(float $sa, float $t, float $p)`

**In plain words:** The three first derivatives of Conservative Temperature with Absolute Salinity, in-situ temperature and pressure.

### ctFreezing

`Teos10::ctFreezing(float $sa, float $p)`

**In plain words:** Tells you the freezing point of seawater as a Conservative Temperature.

### ctFreezingAir

`Teos10::ctFreezingAir(float $sa, float $p, float $saturation_fraction)`

**In plain words:** The same freezing point as a Conservative Temperature. Plain call: `ct_freezing_air(sa, p, 1.0)`.

### ctFreezingFirstDerivatives

`Teos10::ctFreezingFirstDerivatives(float $sa, float $p)`

**In plain words:** The derivatives of the Conservative freezing temperature with respect to salinity and pressure.

### ctFromEnthalpy

`Teos10::ctFromEnthalpy(float $sa, float $h, float $p)`

**In plain words:** The Conservative Temperature from specific enthalpy.

### ctFromEntropy

`Teos10::ctFromEntropy(float $sa, float $entropy)`

**In plain words:** The Conservative Temperature from specific entropy.

### ctFromPt

`Teos10::ctFromPt(float $sa, float $pt)`

**In plain words:** Changes potential temperature into Conservative Temperature. Use Conservative Temperature when you track heat in the ocean.

### ctFromT

`Teos10::ctFromT(float $sa, float $t, float $p)`

**In plain words:** Changes the temperature that you measure into Conservative Temperature.

### ctMaxdensity

`Teos10::ctMaxdensity(float $sa, float $p)`

**In plain words:** The Conservative Temperature at maximum density.

### dilutionCoefficientT

`Teos10::dilutionCoefficientT(float $sa, float $t, float $p)`

**In plain words:** Tells you how the chemical potential of the water changes when you add salt.

### dynamicEnthalpy

`Teos10::dynamicEnthalpy(float $sa, float $ct, float $p)`

**In plain words:** The specific enthalpy minus the potential enthalpy.

### enthalpyIce

`Teos10::enthalpyIce(float $t, float $p)`

**In plain words:** The specific enthalpy of ice.

### enthalpyT

`Teos10::enthalpyT(float $sa, float $t, float $p)`

**In plain words:** Tells you the heat content of the water at its pressure.

### entropyFromCt

`Teos10::entropyFromCt(float $sa, float $ct)`

**In plain words:** The specific entropy from Conservative Temperature.

### entropyFromPt

`Teos10::entropyFromPt(float $sa, float $pt)`

**In plain words:** The specific entropy from potential temperature.

### entropyIce

`Teos10::entropyIce(float $t, float $p)`

**In plain words:** The specific entropy of ice.

### entropyT

`Teos10::entropyT(float $sa, float $t, float $p)`

**In plain words:** Tells you the entropy of the water. Entropy is a measure of the heat that the water cannot turn into work.

### gibbs

`Teos10::gibbs(int $ns, int $nt, int $np, float $sa, float $t, float $p)`

**In plain words:** Gives the Gibbs energy of seawater, or one of its rates of change. You need it when you want a property that has no function of its own.

### gibbsIce

`Teos10::gibbsIce(int $nt, int $np, float $t, float $p)`

**In plain words:** Gives the Gibbs energy of ice, or one of its rates of change. You need it for a property of ice that has no function of its own.

### helmholtzEnergyIce

`Teos10::helmholtzEnergyIce(float $t, float $p)`

**In plain words:** The Helmholtz energy of ice.

### internalEnergyIce

`Teos10::internalEnergyIce(float $t, float $p)`

**In plain words:** The specific internal energy of ice.

### internalEnergyT

`Teos10::internalEnergyT(float $sa, float $t, float $p)`

**In plain words:** Tells you the energy that is stored inside the water, without the work of the pressure.

### kappaConstT

`Teos10::kappaConstT(float $sa, float $t, float $p)`

**In plain words:** Tells you how much the water shrinks when you squeeze it at a constant temperature.

### kappaIce

`Teos10::kappaIce(float $t, float $p)`

**In plain words:** The isentropic compressibility of ice.

### kappaT

`Teos10::kappaT(float $sa, float $t, float $p)`

**In plain words:** Tells you how much the water shrinks when you squeeze it fast, so that no heat flows in or out.

### kappaTIce

`Teos10::kappaTIce(float $t, float $p)`

**In plain words:** The isothermal compressibility of ice.

### nSquared

`Teos10::nSquared(float $sa1, float $ct1, float $p1, float $sa2, float $ct2, float $p2, float $grav)`

**In plain words:** Tells you how stable the layering of the water is between two measurements. A positive number means stable layers.

### nSquaredProfile

`Teos10::nSquaredProfile(array $sa, array $ct, array $p, float $grav)`

**In plain words:** Gives the stability for a whole column of measurements in one call. You need it for a full profile from a ship or a float.

### potEnthalpyFromPt

`Teos10::potEnthalpyFromPt(float $sa, float $pt)`

**In plain words:** Tells you the heat content of water at the sea surface, from its potential temperature. You need it as a step towards Conservative Temperature.

### pressureCoefficientIce

`Teos10::pressureCoefficientIce(float $t, float $p)`

**In plain words:** The pressure coefficient of ice.

### pt0FromT

`Teos10::pt0FromT(float $sa, float $t, float $p)`

**In plain words:** Tells you what temperature a water parcel would have at the sea surface. You need it to compare water from different depths.

### pt0FromTIce

`Teos10::pt0FromTIce(float $t, float $p)`

**In plain words:** The potential temperature of ice at zero sea pressure.

### ptFirstDerivatives

`Teos10::ptFirstDerivatives(float $sa, float $ct)`

**In plain words:** The two first derivatives of potential temperature with Absolute Salinity and Conservative Temperature.

### ptFromCt

`Teos10::ptFromCt(float $sa, float $ct)`

**In plain words:** Changes Conservative Temperature into potential temperature.

### ptFromEntropy

`Teos10::ptFromEntropy(float $sa, float $entropy)`

**In plain words:** The potential temperature from specific entropy.

### ptFromT

`Teos10::ptFromT(float $sa, float $t, float $p, float $p_ref)`

**In plain words:** Tells you what temperature a water parcel would have if you moved it, without heat exchange, to another pressure. You need it to compare water from different depths.

### ptFromTIce

`Teos10::ptFromTIce(float $t, float $p, float $p_ref)`

**In plain words:** The potential temperature of ice at a reference pressure.

### rho

`Teos10::rho(float $sa, float $ct, float $p)`

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

### rhoIce

`Teos10::rhoIce(float $t, float $p)`

**In plain words:** Tells you the density of ice. You need it to know how much ice floats above the water.

### rhoT

`Teos10::rhoT(float $sa, float $t, float $p)`

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

### saFromSp

`Teos10::saFromSp(float $sp, float $delta_sa)`

**In plain words:** Changes the salinity that an instrument reports into Absolute Salinity, when you know the local anomaly. Most other functions of this library need Absolute Salinity.

### sigma0

`Teos10::sigma0(float $sa, float $ct)`

**In plain words:** Tells you the density that the water would have at the surface, minus 1000 kg/m^3. Oceanographers use it to see which water floats on which.

### sigma1

`Teos10::sigma1(float $sa, float $ct)`

**In plain words:** The potential density anomaly at 1000 dbar.

### sigma2

`Teos10::sigma2(float $sa, float $ct)`

**In plain words:** The potential density anomaly at 2000 dbar.

### sigma3

`Teos10::sigma3(float $sa, float $ct)`

**In plain words:** The potential density anomaly at 3000 dbar.

### sigma4

`Teos10::sigma4(float $sa, float $ct)`

**In plain words:** The potential density anomaly at 4000 dbar.

### soundSpeed

`Teos10::soundSpeed(float $sa, float $ct, float $p)`

**In plain words:** Tells you how fast sound travels in the water.

### soundSpeedIce

`Teos10::soundSpeedIce(float $t, float $p)`

**In plain words:** The speed of sound in ice.

### soundSpeedT

`Teos10::soundSpeedT(float $sa, float $t, float $p)`

**In plain words:** Tells you how fast sound travels in the water. You need it for sonar and for acoustic work.

### spFromSa

`Teos10::spFromSa(float $sa, float $delta_sa)`

**In plain words:** Changes Absolute Salinity into the salinity that an instrument reports, when you know the local anomaly.

### spFromSr

`Teos10::spFromSr(float $sr)`

**In plain words:** Changes Reference Salinity back into the salinity that an instrument reports.

### specvol

`Teos10::specvol(float $sa, float $ct, float $p)`

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills.

### specvolIce

`Teos10::specvolIce(float $t, float $p)`

**In plain words:** The specific volume of ice.

### specvolT

`Teos10::specvolT(float $sa, float $t, float $p)`

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills. It is the inverse of density.

### srFromSp

`Teos10::srFromSp(float $sp)`

**In plain words:** Changes the salinity that an instrument reports into Reference Salinity, a value in g/kg.

### tFreezing

`Teos10::tFreezing(float $sa, float $p)`

**In plain words:** Tells you the temperature at which seawater starts to freeze. You need it to know if sea water is near ice.

### tFreezingAir

`Teos10::tFreezingAir(float $sa, float $p, float $saturation_fraction)`

**In plain words:** Tells you the freezing point of seawater that holds dissolved air. Plain call: `t_freezing_air(sa, p, 1.0)` for fully air-saturated water. With fraction 0 you get `t_freezing`.

### tFromCt

`Teos10::tFromCt(float $sa, float $ct, float $p)`

**In plain words:** Changes Conservative Temperature back into the temperature that a thermometer reads at a given depth.

### tFromPt0Ice

`Teos10::tFromPt0Ice(float $pt0, float $p)`

**In plain words:** The in-situ temperature of ice from its potential temperature at zero sea pressure.

### gibbsPropagate (`gibbs_propagate`)

**In plain words:** Gives the Gibbs energy of seawater, the spread of the result and the full gradient, from arrays of values and standard deviations.

### gibbsMeasured (`gibbs_u`)

**In plain words:** Gives the Gibbs energy of seawater for inputs that come with a spread, and gives the spread of the result. Use it when each input is a measured number.

<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
