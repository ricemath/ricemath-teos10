# teos10, for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-teos10/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-teos10/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-teos10/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-teos10/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-teos10/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-teos10/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-teos10/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-teos10/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-teos10/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-teos10/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-teos10/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-teos10/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-teos10/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-teos10/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-teos10/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-teos10/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-teos10/blob/main/cobol/README.md)

ricemath-teos10 is a library for people who work with seawater. It turns a few measurements into useful numbers. You give it the salt content, the temperature and the depth of the water. It tells you, for example, how heavy the water is, how fast sound travels in it and at what temperature it freezes. Ocean scientists, ship designers and sonar engineers need these numbers. The numbers follow TEOS-10, the international standard for seawater. Example: you measure water at a depth of 1000 m with a salinity of 35 g/kg and a temperature of 10 degrees C. The library tells you that one cubic metre of it weighs about 1031 kg.

This page is for the Kotlin package `com.ricemath.teos10.kotlin`. It is a thin layer over the Java package of this library. It adds named arguments, default arguments and results with field names. It does no calculation of its own. The Java package calls the C library of this project.

The package is for the desktop and server JVM, with Java 22 or later. It does not run on Android.

## Install

The package is not on a package index. Build it from the source.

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

## Functions

Units: Absolute Salinity in g/kg, Practical Salinity has no unit, temperatures in degrees C, sea pressure in dbar, gravity in m/s^2. `Teos10.version()` returns the version of the C library. Each line is one function. The `Float` form and the `Measured` form take the same inputs and use the same units. A `Measured` call takes each real input as `Measured` and gives an `Uncertain` result in the same unit.

<!-- functions:begin (written by tools/gen_kotlin.py) -->

<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
