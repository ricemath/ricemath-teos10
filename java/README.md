# teos10, for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-teos10/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-teos10/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-teos10/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-teos10/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-teos10/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-teos10/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-teos10/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-teos10/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-teos10/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-teos10/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-teos10/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-teos10/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-teos10/blob/main/cobol/README.md)

ricemath-teos10 is a library for people who work with seawater. It turns a few measurements into useful numbers. You give it the salt content, the temperature and the depth of the water. It tells you, for example, how heavy the water is, how fast sound travels in it and at what temperature it freezes. Ocean scientists, ship designers and sonar engineers need these numbers. The numbers follow TEOS-10, the international standard for seawater. Example: you measure water at a depth of 1000 m with a salinity of 35 g/kg and a temperature of 10 degrees C. The library tells you that one cubic metre of it weighs about 1031 kg.

This page is for the Java package `com.ricemath.teos10`. It needs Java 22 or later. It has no other package. It calls the C library of this project through the Foreign Function and Memory API of Java.

## Install

The package requires Java 22 or later. It is not on Maven Central yet.

Until then, build it from the source. You need a copy of this repository, the Rust toolchain and a JDK 22 or later. Run these steps in the folder of the copy:

1. Build the C library:

```sh
cargo build --release -p ricemath-teos10-capi
```

   The library is in `target/release/` (`libricemath_teos10_capi.so` on Linux, `libricemath_teos10_capi.dylib` on macOS, `ricemath_teos10_capi.dll` on Windows).

2. Compile the Java files:

```sh
mkdir -p build/classes
javac --release 22 -d build/classes $(find java/src/main/java -name '*.java')
```

3. Make the jar:

```sh
jar --create --file ricemath-teos10.jar -C build/classes .
```

4. Run your program with the jar, and name the C library with the system property `ricemath.teos10.lib`:

```sh
java --enable-native-access=ALL-UNNAMED -Dricemath.teos10.lib=/path/to/target/release/libricemath_teos10_capi.so -cp ricemath-teos10.jar:. MyProgram
```

When the package is on Maven Central, this command installs it:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-teos10</artifactId>
  <version>0.1.2</version>
</dependency>
```

For Gradle (Kotlin or Groovy):

```kotlin
repositories { mavenCentral() }
dependencies { implementation("com.ricemath:ricemath-teos10:0.1.2") }
```

The jar includes the C library for these platforms. No separate C installation is needed:

| System | Architectures |
| --- | --- |
| Linux (glibc) | x86_64, aarch64 |
| macOS | x86_64, aarch64 |
| Windows | x86_64 |

Enable native access when running your application:

```sh
java --enable-native-access=ALL-UNNAMED -cp ricemath-teos10-0.1.2.jar:. MyProgram
```

The loader reads `native/<os>-<arch>/<file>` from the jar, copies it into a private temporary directory, and loads it. At normal process exit it closes the native library and removes the file and directory. Forced termination may leave temporary files. Windows ARM64 is not bundled.

To use a separate native build, set the system property `ricemath.teos10.lib` or the environment variable `RICEMATH_TEOS10_LIB` to its file path. The property takes priority, followed by the environment variable, then the bundled library. A missing platform error names the platform and the property.

## Quick start

This program calls `rhoT` and prints the result:

```java
import com.ricemath.teos10.Teos10;

public class Example {
    public static void main(String[] args) {
        double rho = Teos10.rhoT(35.0, 10.0, 1000.0);
        System.out.println("density: " + rho + " kg/m^3");
    }
}
```

Output:

```text
density: 1031.305621388466 kg/m^3
```

Salinity is 35 g/kg, temperature is 10 degrees C and pressure is 1000 dbar.

Each function has an f64 form with `double` arguments and an f32 form with `float` arguments. Write `35.0` for a double and `35.0f` for a float. A whole-number literal such as `35` picks the float form.

## Statistics in a bulk call

`Bulk.call` stays as it is. `Bulk.callWithStats(name, inputs, out, status, options)` is a second function that also returns a `BulkStatistics` value. The C library counts; no statistic is calculated in Java. The statistics describe the results of the formula, not the uncertainty of the inputs. A failed row is counted in `failed` and left out of the other statistics.

```java
BulkOptions options = BulkOptions.NONE.withLimits(1025.0).withHistogram(1000.0, 1050.0, 5);
BulkStatistics s = Bulk.callWithStats("rho", new double[][] {sa, ct, p}, out, status, options);
long good = s.summary().count();
BulkStatistics both = s.merge(other); // the statistics of the joined input
```

`BulkOptions.NONE` asks for the summary only. The options also take group numbers (`withGroups`) and the row number of row 0 (`withFirstRow`). `merge` needs equal limits, histogram and number of groups, else it throws `IllegalArgumentException`.

## Errors

A function that rejects its input throws `Teos10Exception`. It is an unchecked exception. Read it like this:

```java
import com.ricemath.teos10.Teos10;
import com.ricemath.teos10.Teos10Exception;

public class ErrorExample {
    public static void main(String[] args) {
        try {
            Teos10.rhoT(-1.0, 10.0, 0.0);
        } catch (Teos10Exception e) {
            System.out.println(e.kind() + " in " + e.field() + ": " + e.reason());
        }
    }
}
```

Output:

```text
INVALID_INPUT in sa: must be finite and at least 0
```

- `kind()`: an `ErrorKind`: `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
- `position()`: the zero-based position of the failed argument, or -1.
- `field()` and `reason()`: the name of the failed argument and the reason in plain words.
- `expected()`, `found()`, `index()`, `expectedValue()`, `foundValue()`: extra numbers, or null when the library gave none.

A call that fails does not stop the program. The package never gives a status code to the caller.

## Number types and results

- A function with one result returns a `double` or a `float`.
- A function with two or three results returns a record: `Teos10.Pair` or `Teos10.Triple` (f32: `PairF32`, `TripleF32`).
- A function for a profile takes `double[]` or `float[]` and returns arrays. `nSquaredProfile` returns `Teos10.Profile` and `turnerProfile` returns `Teos10.TurnerProfile`. The arrays of a profile must have the same length.
- `gibbs` and `gibbsIce` take the orders of the rates of change as `int`.
- The library has no callback function, so no method takes a functional interface.
- Each call has its own memory. A method keeps no memory after the call. Methods are safe to call from more than one thread.

## Functions that are not in Java

- `rm_teos10_error_kind` and `rm_teos10_error_kind_name` of the C library: the package turns a status code into `Teos10Exception` and never gives a status code back, so there is nothing to decode.

## Functions

Units: Absolute Salinity in g/kg, Practical Salinity has no unit, temperatures in degrees C, sea pressure in dbar, gravity in m/s^2. `Teos10.version()` returns the version of the C library.

### adiabaticLapseRateIce

`double adiabaticLapseRateIce(double t, double p)`

`float adiabaticLapseRateIce(float t, float p)`

**Inputs:**

- `t`: in-situ temperature in degrees C.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### alpha

`double alpha(double sa, double ct, double p)`

`float alpha(float sa, float ct, float p)`

**In plain words:** Tells you how much the water expands when its Conservative Temperature rises.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Thermal expansion coefficient in 1/K.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### alphaOnBeta

`double alphaOnBeta(double sa, double ct, double p)`

`float alphaOnBeta(float sa, float ct, float p)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `ct`: Conservative Temperature in degrees C.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### alphaWrtT

`double alphaWrtT(double sa, double t, double p)`

`float alphaWrtT(float sa, float t, float p)`

**In plain words:** Tells you how much the water expands when it gets warmer.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Thermal expansion coefficient in 1/K.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It divides a mixed temperature and pressure derivative of the Gibbs function by the specific volume.

### alphaWrtTIce

`double alphaWrtTIce(double t, double p)`

`float alphaWrtTIce(float t, float p)`

**Inputs:**

- `t`: in-situ temperature in degrees C.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### beta

`double beta(double sa, double ct, double p)`

`float beta(float sa, float ct, float p)`

**In plain words:** Tells you how much the water shrinks when you add salt and keep Conservative Temperature constant.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Haline contraction coefficient in kg/g.

**It fails when:** an input is not a finite number, `sa` is 0 or below, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### betaConstT

`double betaConstT(double sa, double t, double p)`

`float betaConstT(float sa, float t, float p)`

**In plain words:** Tells you how much the water shrinks when you add salt.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Haline contraction coefficient in kg/g.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It divides a mixed salinity and pressure derivative of the Gibbs function by the specific volume, with a minus sign.

### chemPotentialRelativeT

`double chemPotentialRelativeT(double sa, double t, double p)`

`float chemPotentialRelativeT(float sa, float t, float p)`

**In plain words:** Tells you the chemical potential of the salt relative to the water.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Relative chemical potential in J/g.

**It fails when:** an input is not a finite number, `sa` is 0 or below, or `p` is below 0; or the result is too large for the number type.

**Method:** It takes the salinity derivative of the Gibbs function.

### chemPotentialWaterIce

`double chemPotentialWaterIce(double t, double p)`

`float chemPotentialWaterIce(float t, float p)`

**Inputs:**

- `t`: in-situ temperature in degrees C.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### chemPotentialWaterT

`double chemPotentialWaterT(double sa, double t, double p)`

`float chemPotentialWaterT(float sa, float t, float p)`

**In plain words:** Tells you the chemical potential of the water itself in seawater.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Chemical potential in J/g.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It combines the Gibbs function with its salinity derivative.

### coriolis

`double coriolis(double lat)`

`float coriolis(float lat)`

**Inputs:**

- `lat`: latitude in degrees.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### cpIce

`double cpIce(double t, double p)`

`float cpIce(float t, float p)`

**Inputs:**

- `t`: in-situ temperature in degrees C.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### cpT

`double cpT(double sa, double t, double p)`

`float cpT(float sa, float t, float p)`

**In plain words:** Tells you how much heat 1 kg of water takes in to warm up by 1 degree at a constant pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isobaric heat capacity in J/(kg K).

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It multiplies the second temperature derivative of the Gibbs function by the absolute temperature, with a minus sign.

### ctFirstDerivatives

`Pair ctFirstDerivatives(double sa, double pt)`

`PairF32 ctFirstDerivatives(float sa, float pt)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `pt`: potential temperature in degrees C.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### ctFirstDerivativesWrtT

`Triple ctFirstDerivativesWrtT(double sa, double t, double p)`

`TripleF32 ctFirstDerivativesWrtT(float sa, float t, float p)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `t`: in-situ temperature in degrees C.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### ctFreezing

`double ctFreezing(double sa, double p)`

`float ctFreezing(float sa, float p)`

**In plain words:** Tells you the freezing point of seawater as a Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Freezing Conservative Temperature in degrees C.

**It fails when:** `sa` or `p` is not a finite number or is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It finds the freezing temperature, then converts it to Conservative Temperature.

### ctFreezingFirstDerivatives

`Pair ctFreezingFirstDerivatives(double sa, double p)`

`PairF32 ctFreezingFirstDerivatives(float sa, float p)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### ctFromEnthalpy

`double ctFromEnthalpy(double sa, double h, double p)`

`float ctFromEnthalpy(float sa, float h, float p)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `h`: enthalpy in J/kg.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### ctFromEntropy

`double ctFromEntropy(double sa, double entropy)`

`float ctFromEntropy(float sa, float entropy)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `entropy`: specific entropy in J/(kg K).

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### ctFromPt

`double ctFromPt(double sa, double pt)`

`float ctFromPt(float sa, float pt)`

**In plain words:** Changes potential temperature into Conservative Temperature. Use Conservative Temperature when you track heat in the ocean.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `pt`: potential temperature in degrees C. Any finite number.

**Result:** Conservative Temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0; or the result is too large for the number type.

**Method:** It divides the potential enthalpy by a fixed heat capacity.

### ctFromT

`double ctFromT(double sa, double t, double p)`

`float ctFromT(float sa, float t, float p)`

**In plain words:** Changes the temperature that you measure into Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Conservative Temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It finds the potential temperature first, then converts it.

### ctMaxdensity

`double ctMaxdensity(double sa, double p)`

`float ctMaxdensity(float sa, float p)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### dilutionCoefficientT

`double dilutionCoefficientT(double sa, double t, double p)`

`float dilutionCoefficientT(float sa, float t, float p)`

**In plain words:** Tells you how the chemical potential of the water changes when you add salt.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Dilution coefficient in J/g.

**It fails when:** an input is not a finite number, `sa` is 0 or below, or `p` is below 0; or the result is too large for the number type.

**Method:** It combines the second salinity derivative of the Gibbs function with the salinity.

### dynamicEnthalpy

`double dynamicEnthalpy(double sa, double ct, double p)`

`float dynamicEnthalpy(float sa, float ct, float p)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `ct`: Conservative Temperature in degrees C.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### enthalpy

`double enthalpy(double sa, double ct, double p)`

`float enthalpy(float sa, float ct, float p)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `ct`: Conservative Temperature in degrees C.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### enthalpyIce

`double enthalpyIce(double t, double p)`

`float enthalpyIce(float t, float p)`

**Inputs:**

- `t`: in-situ temperature in degrees C.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### enthalpyT

`double enthalpyT(double sa, double t, double p)`

`float enthalpyT(float sa, float t, float p)`

**In plain words:** Tells you the heat content of the water at its pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific enthalpy in J/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It subtracts the absolute temperature times the temperature derivative from the Gibbs function.

### entropyFromCt

`double entropyFromCt(double sa, double ct)`

`float entropyFromCt(float sa, float ct)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `ct`: Conservative Temperature in degrees C.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### entropyFromPt

`double entropyFromPt(double sa, double pt)`

`float entropyFromPt(float sa, float pt)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `pt`: potential temperature in degrees C.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### entropyIce

`double entropyIce(double t, double p)`

`float entropyIce(float t, float p)`

**Inputs:**

- `t`: in-situ temperature in degrees C.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### entropyT

`double entropyT(double sa, double t, double p)`

`float entropyT(float sa, float t, float p)`

**In plain words:** Tells you the entropy of the water. Entropy is a measure of the heat that the water cannot turn into work.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific entropy in J/(kg K).

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It takes the negative temperature derivative of the Gibbs function.

### frazilProperties

`Triple frazilProperties(double saBulk, double hBulk, double p)`

`TripleF32 frazilProperties(float saBulk, float hBulk, float p)`

**Inputs:**

- `saBulk`: bulk Absolute Salinity in g/kg.
- `hBulk`: bulk enthalpy in J/kg.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### frazilPropertiesPotential

`Triple frazilPropertiesPotential(double saBulk, double hPotBulk, double p)`

`TripleF32 frazilPropertiesPotential(float saBulk, float hPotBulk, float p)`

**Inputs:**

- `saBulk`: bulk Absolute Salinity in g/kg.
- `hPotBulk`: bulk potential enthalpy in J/kg.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### frazilRatiosAdiabatic

`Triple frazilRatiosAdiabatic(double sa, double p, double wIh)`

`TripleF32 frazilRatiosAdiabatic(float sa, float p, float wIh)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `p`: sea pressure in dbar.
- `wIh`: mass fraction of ice (no unit).

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### geoStrfDynHeightTrapz

`double[] geoStrfDynHeightTrapz(double[] sa, double[] ct, double[] p, double pRef)`

`float[] geoStrfDynHeightTrapz(float[] sa, float[] ct, float[] p, float pRef)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `ct`: Conservative Temperature in degrees C.
- `p`: sea pressure in dbar.
- `pRef`: reference pressure in dbar.

**Result:** arrays with one value for each level or pair of levels; the units follow the inputs.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### geoStrfMontgomeryTrapz

`double[] geoStrfMontgomeryTrapz(double[] sa, double[] ct, double[] p, double pRef)`

`float[] geoStrfMontgomeryTrapz(float[] sa, float[] ct, float[] p, float pRef)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `ct`: Conservative Temperature in degrees C.
- `p`: sea pressure in dbar.
- `pRef`: reference pressure in dbar.

**Result:** arrays with one value for each level or pair of levels; the units follow the inputs.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### geostrophicVelocity

`double geostrophicVelocity(double strfA, double strfB, double distance, double lat)`

`float geostrophicVelocity(float strfA, float strfB, float distance, float lat)`

**Inputs:**

- `strfA`: geostrophic streamfunction at the first station in m^2/s^2.
- `strfB`: geostrophic streamfunction at the second station in m^2/s^2.
- `distance`: distance in m.
- `lat`: latitude in degrees.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### gibbs

`double gibbs(int ns, int nt, int np, double sa, double t, double p)`

`float gibbs(int ns, int nt, int np, float sa, float t, float p)`

**In plain words:** Gives the Gibbs energy of seawater, or one of its rates of change. You need it when you want a property that has no function of its own.

**Inputs:**

- `ns`, `nt`, `np`: how many times to take the rate of change with respect to salinity, temperature and pressure. Whole numbers; `ns + nt + np` is at most 2.
- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** The Gibbs energy in J/kg, or the chosen rate of change.

**It fails when:** `ns + nt + np` is more than 2; an input is not a finite number; `sa` or `p` is below 0; `sa` is 0 and `ns` is 1 or more; or the result is too large for the number type.

**Method:** It sums the terms of the TEOS-10 Gibbs polynomial and takes the requested derivative.

### gibbsIce

`double gibbsIce(int nt, int np, double t, double p)`

`float gibbsIce(int nt, int np, float t, float p)`

**In plain words:** Gives the Gibbs energy of ice, or one of its rates of change. You need it for a property of ice that has no function of its own.

**Inputs:**

- `nt`, `np`: how many times to take the rate of change with respect to temperature and pressure. Whole numbers; `nt + np` is at most 2.
- `t`: ice temperature in degrees C (ITS-90). Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** The Gibbs energy of ice in J/kg, or the chosen rate of change.

**It fails when:** `nt + np` is more than 2; `t` is not a finite number; `p` is not finite or is below 0; or the result is too large for the number type.

**Method:** It evaluates the IAPWS-06 Gibbs polynomial of ice Ih and its derivatives.

### grav

`double grav(double lat, double z)`

`float grav(float lat, float z)`

**Inputs:**

- `lat`: latitude in degrees.
- `z`: height in m (negative below the surface).

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### helmholtzEnergyIce

`double helmholtzEnergyIce(double t, double p)`

`float helmholtzEnergyIce(float t, float p)`

**Inputs:**

- `t`: in-situ temperature in degrees C.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### internalEnergy

`double internalEnergy(double sa, double ct, double p)`

`float internalEnergy(float sa, float ct, float p)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `ct`: Conservative Temperature in degrees C.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### internalEnergyIce

`double internalEnergyIce(double t, double p)`

`float internalEnergyIce(float t, float p)`

**Inputs:**

- `t`: in-situ temperature in degrees C.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### internalEnergyT

`double internalEnergyT(double sa, double t, double p)`

`float internalEnergyT(float sa, float t, float p)`

**In plain words:** Tells you the energy that is stored inside the water, without the work of the pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific internal energy in J/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It subtracts the pressure term from the specific enthalpy.

### kappa

`double kappa(double sa, double ct, double p)`

`float kappa(float sa, float ct, float p)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `ct`: Conservative Temperature in degrees C.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### kappaConstT

`double kappaConstT(double sa, double t, double p)`

`float kappaConstT(float sa, float t, float p)`

**In plain words:** Tells you how much the water shrinks when you squeeze it at a constant temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isothermal compressibility in 1/Pa.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It divides the second pressure derivative of the Gibbs function by the specific volume, with a minus sign.

### kappaIce

`double kappaIce(double t, double p)`

`float kappaIce(float t, float p)`

**Inputs:**

- `t`: in-situ temperature in degrees C.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### kappaT

`double kappaT(double sa, double t, double p)`

`float kappaT(float sa, float t, float p)`

**In plain words:** Tells you how much the water shrinks when you squeeze it fast, so that no heat flows in or out.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isentropic compressibility in 1/Pa.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It combines three second derivatives of the Gibbs function.

### kappaTIce

`double kappaTIce(double t, double p)`

`float kappaTIce(float t, float p)`

**Inputs:**

- `t`: in-situ temperature in degrees C.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### latentheatMelting

`double latentheatMelting(double sa, double p)`

`float latentheatMelting(float sa, float p)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### meltingIceEquilibriumSaCtRatio

`double meltingIceEquilibriumSaCtRatio(double sa, double p)`

`float meltingIceEquilibriumSaCtRatio(float sa, float p)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### meltingIceIntoSeawater

`Pair meltingIceIntoSeawater(double sa, double ct, double p, double wIh, double tIh)`

`PairF32 meltingIceIntoSeawater(float sa, float ct, float p, float wIh, float tIh)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `ct`: Conservative Temperature in degrees C.
- `p`: sea pressure in dbar.
- `wIh`: mass fraction of ice (no unit).
- `tIh`: ice temperature in degrees C.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### meltingIceSaCtRatio

`double meltingIceSaCtRatio(double sa, double ct, double p, double tIh)`

`float meltingIceSaCtRatio(float sa, float ct, float p, float tIh)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `ct`: Conservative Temperature in degrees C.
- `p`: sea pressure in dbar.
- `tIh`: ice temperature in degrees C.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### nSquared

`double nSquared(double sa1, double ct1, double p1, double sa2, double ct2, double p2, double grav)`

`float nSquared(float sa1, float ct1, float p1, float sa2, float ct2, float p2, float grav)`

**In plain words:** Tells you how stable the layering of the water is between two measurements. A positive number means stable layers.

**Inputs:**

- `sa1`, `sa2`: Absolute Salinity in g/kg at the upper and the lower point. Finite numbers, more than 0.
- `ct1`, `ct2`: Conservative Temperature in degrees C at the two points. Finite numbers.
- `p1`, `p2`: sea pressure in dbar at the two points. `p1` is 0 or more, and `p2` is more than `p1`.
- `grav`: gravity in m/s^2. A finite number, more than 0.

**Result:** The squared buoyancy frequency in 1/s^2.

**It fails when:** an input is not a finite number, `sa1` or `sa2` is 0 or below, `p1` is below 0, `p2` is not more than `p1`, or `grav` is 0 or below; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It averages `alpha`, `beta` and density at the midpoint and multiplies by the changes of salinity and temperature.

### nSquaredProfile

`Profile nSquaredProfile(double[] sa, double[] ct, double[] p, double grav)`

`ProfileF32 nSquaredProfile(float[] sa, float[] ct, float[] p, float grav)`

**In plain words:** Gives the stability for a whole column of measurements in one call. You need it for a full profile from a ship or a float.

**Inputs:**

- `sa`, `ct`, `p`: lists with the same length, at least 2, in the units of `n_squared`.
- `grav`: gravity in m/s^2. A finite number, more than 0.
- `n2`, `p_mid`: output lists. Each one has one place less than `sa`.

**Result:** Nothing. It writes the stability of each pair into `n2` and the middle pressure into `p_mid`.

**It fails when:** a list is too short or the lists have different lengths; or one pair fails like `n_squared`. The pairs before the failure stay written.

**Method:** It calls `n_squared` for each pair of neighbouring points.

## Additional functions

### potEnthalpyFromPt

`double potEnthalpyFromPt(double sa, double pt)`

`float potEnthalpyFromPt(float sa, float pt)`

**In plain words:** Tells you the heat content of water at the sea surface, from its potential temperature. You need it as a step towards Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `pt`: potential temperature in degrees C. Any finite number.

**Result:** Potential enthalpy in J/kg.

**It fails when:** an input is not a finite number, `sa` is below 0; or the result is too large for the number type.

**Method:** It evaluates the Gibbs function and its temperature derivative at pressure 0.

### potEnthalpyIceFreezing

`double potEnthalpyIceFreezing(double sa, double p)`

`float potEnthalpyIceFreezing(float sa, float p)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### pressureCoefficientIce

`double pressureCoefficientIce(double t, double p)`

`float pressureCoefficientIce(float t, float p)`

**Inputs:**

- `t`: in-situ temperature in degrees C.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### pressureFreezingCt

`double pressureFreezingCt(double sa, double ct)`

`float pressureFreezingCt(float sa, float ct)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `ct`: Conservative Temperature in degrees C.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### pt0FromT

`double pt0FromT(double sa, double t, double p)`

`float pt0FromT(float sa, float t, float p)`

**In plain words:** Tells you what temperature a water parcel would have at the sea surface. You need it to compare water from different depths.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Potential temperature at sea pressure 0, in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It calls `pt_from_t` with a reference pressure of 0.

### pt0FromTIce

`double pt0FromTIce(double t, double p)`

`float pt0FromTIce(float t, float p)`

**Inputs:**

- `t`: in-situ temperature in degrees C.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### ptFirstDerivatives

`Pair ptFirstDerivatives(double sa, double ct)`

`PairF32 ptFirstDerivatives(float sa, float ct)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `ct`: Conservative Temperature in degrees C.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### ptFromCt

`double ptFromCt(double sa, double ct)`

`float ptFromCt(float sa, float ct)`

**In plain words:** Changes Conservative Temperature into potential temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.

**Result:** Potential temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It solves the `ct_from_pt` relation for the potential temperature with a Newton search.

### ptFromEntropy

`double ptFromEntropy(double sa, double entropy)`

`float ptFromEntropy(float sa, float entropy)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `entropy`: specific entropy in J/(kg K).

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### ptFromT

`double ptFromT(double sa, double t, double p, double pRef)`

`float ptFromT(float sa, float t, float p, float pRef)`

**In plain words:** Tells you what temperature a water parcel would have if you moved it, without heat exchange, to another pressure. You need it to compare water from different depths.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.
- `p_ref`: reference sea pressure in dbar. Any finite number, 0 or more.

**Result:** Potential temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0, or `p_ref` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It keeps entropy constant and finds the temperature with a Newton search.

### ptFromTIce

`double ptFromTIce(double t, double p, double pRef)`

`float ptFromTIce(float t, float p, float pRef)`

**Inputs:**

- `t`: in-situ temperature in degrees C.
- `p`: sea pressure in dbar.
- `pRef`: reference pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### rho

`double rho(double sa, double ct, double p)`

`float rho(float sa, float ct, float p)`

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It converts to in-situ temperature, then takes 1 divided by the first pressure derivative of the Gibbs function.

### rhoIce

`double rhoIce(double t, double p)`

`float rhoIce(float t, float p)`

**In plain words:** Tells you the density of ice. You need it to know how much ice floats above the water.

**Inputs:**

- `t`: ice temperature in degrees C (ITS-90). Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**It fails when:** `t` is not a finite number; `p` is not finite or is below 0; or the result is too large for the number type.

**Method:** It takes 1 divided by the first pressure derivative of the Gibbs function of ice.

### rhoT

`double rhoT(double sa, double t, double p)`

`float rhoT(float sa, float t, float p)`

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It takes 1 divided by the first pressure derivative of the Gibbs function.

### saFreezingFromCt

`double saFreezingFromCt(double ct, double p)`

`float saFreezingFromCt(float ct, float p)`

**Inputs:**

- `ct`: Conservative Temperature in degrees C.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### saFreezingFromT

`double saFreezingFromT(double t, double p)`

`float saFreezingFromT(float t, float p)`

**Inputs:**

- `t`: in-situ temperature in degrees C.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### saFromRho

`double saFromRho(double rho, double ct, double p)`

`float saFromRho(float rho, float ct, float p)`

**Inputs:**

- `rho`: density in kg/m^3.
- `ct`: Conservative Temperature in degrees C.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### saFromSp

`double saFromSp(double sp, double deltaSa)`

`float saFromSp(float sp, float deltaSa)`

**In plain words:** Changes the salinity that an instrument reports into Absolute Salinity, when you know the local anomaly. Most other functions of this library need Absolute Salinity.

**Inputs:**

- `sp`: Practical Salinity. It has no unit. Any finite number, 0 or more.
- `delta_sa`: the Absolute Salinity Anomaly in g/kg. You supply it. Any finite number.

**Result:** Absolute Salinity in g/kg.

**It fails when:** `sp` is not a finite number or is below 0; `delta_sa` is not a finite number; the result is below 0; or the result is too large for the number type.

**Method:** It multiplies Practical Salinity by a fixed factor and adds the anomaly.

### sigma0

`double sigma0(double sa, double ct)`

`float sigma0(float sa, float ct)`

**In plain words:** Tells you the density that the water would have at the surface, minus 1000 kg/m^3. Oceanographers use it to see which water floats on which.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.

**Result:** Potential density anomaly in kg/m^3.

**It fails when:** an input is not a finite number, or `sa` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It calls `rho` at pressure 0 and subtracts 1000.

### sigma1

`double sigma1(double sa, double ct)`

`float sigma1(float sa, float ct)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `ct`: Conservative Temperature in degrees C.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### sigma2

`double sigma2(double sa, double ct)`

`float sigma2(float sa, float ct)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `ct`: Conservative Temperature in degrees C.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### sigma3

`double sigma3(double sa, double ct)`

`float sigma3(float sa, float ct)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `ct`: Conservative Temperature in degrees C.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### sigma4

`double sigma4(double sa, double ct)`

`float sigma4(float sa, float ct)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `ct`: Conservative Temperature in degrees C.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### soundSpeed

`double soundSpeed(double sa, double ct, double p)`

`float soundSpeed(float sa, float ct, float p)`

**In plain words:** Tells you how fast sound travels in the water.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Sound speed in m/s.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### soundSpeedIce

`double soundSpeedIce(double t, double p)`

`float soundSpeedIce(float t, float p)`

**Inputs:**

- `t`: in-situ temperature in degrees C.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### soundSpeedT

`double soundSpeedT(double sa, double t, double p)`

`float soundSpeedT(float sa, float t, float p)`

**In plain words:** Tells you how fast sound travels in the water. You need it for sonar and for acoustic work.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Sound speed in m/s.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It combines the specific volume with three second derivatives of the Gibbs function.

### spFromSa

`double spFromSa(double sa, double deltaSa)`

`float spFromSa(float sa, float deltaSa)`

**In plain words:** Changes Absolute Salinity into the salinity that an instrument reports, when you know the local anomaly.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `delta_sa`: the Absolute Salinity Anomaly in g/kg. You supply it. Any finite number.

**Result:** Practical Salinity, with no unit.

**It fails when:** `sa` is not a finite number or is below 0; `delta_sa` is not a finite number; `sa - delta_sa` is below 0; or the result is too large for the number type.

**Method:** It subtracts the anomaly and divides by a fixed factor.

### spFromSr

`double spFromSr(double sr)`

`float spFromSr(float sr)`

**In plain words:** Changes Reference Salinity back into the salinity that an instrument reports.

**Inputs:**

- `sr`: Reference Salinity in g/kg. Any finite number, 0 or more.

**Result:** Practical Salinity, with no unit.

**It fails when:** `sr` is not a finite number or is below 0; or the result is too large for the number type.

**Method:** It divides Reference Salinity by a fixed factor.

### specvol

`double specvol(double sa, double ct, double p)`

`float specvol(float sa, float ct, float p)`

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific volume in m^3/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It converts to in-situ temperature, then takes the first pressure derivative of the Gibbs function.

### specvolAnomStandard

`double specvolAnomStandard(double sa, double ct, double p)`

`float specvolAnomStandard(float sa, float ct, float p)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `ct`: Conservative Temperature in degrees C.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### specvolIce

`double specvolIce(double t, double p)`

`float specvolIce(float t, float p)`

**Inputs:**

- `t`: in-situ temperature in degrees C.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### specvolT

`double specvolT(double sa, double t, double p)`

`float specvolT(float sa, float t, float p)`

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills. It is the inverse of density.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific volume in m^3/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It takes the first pressure derivative of the Gibbs function.

### srFromSp

`double srFromSp(double sp)`

`float srFromSp(float sp)`

**In plain words:** Changes the salinity that an instrument reports into Reference Salinity, a value in g/kg.

**Inputs:**

- `sp`: Practical Salinity. It has no unit. Any finite number, 0 or more.

**Result:** Reference Salinity in g/kg.

**It fails when:** `sp` is not a finite number or is below 0; or the result is too large for the number type.

**Method:** It multiplies Practical Salinity by a fixed factor.

### stabilityRatio

`double stabilityRatio(double sa1, double ct1, double p1, double sa2, double ct2, double p2)`

`float stabilityRatio(float sa1, float ct1, float p1, float sa2, float ct2, float p2)`

**Inputs:**

- `sa1`: Absolute Salinity in g/kg at level 1.
- `ct1`: Conservative Temperature in degrees C at level 1.
- `p1`: sea pressure in dbar at level 1.
- `sa2`: Absolute Salinity in g/kg at level 2.
- `ct2`: Conservative Temperature in degrees C at level 2.
- `p2`: sea pressure in dbar at level 2.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### tFreezing

`double tFreezing(double sa, double p)`

`float tFreezing(float sa, float p)`

**In plain words:** Tells you the temperature at which seawater starts to freeze. You need it to know if sea water is near ice.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Freezing temperature in degrees C.

**It fails when:** `sa` or `p` is not a finite number or is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It finds the temperature at which the water and the ice have the same chemical potential, with a Newton search.

### tFreezingDp

`double tFreezingDp(double sa, double p)`

`float tFreezingDp(float sa, float p)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### tFreezingDsa

`double tFreezingDsa(double sa, double p)`

`float tFreezingDsa(float sa, float p)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### tFromCt

`double tFromCt(double sa, double ct, double p)`

`float tFromCt(float sa, float ct, float p)`

**In plain words:** Changes Conservative Temperature back into the temperature that a thermometer reads at a given depth.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** In-situ temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It finds the potential temperature first, then moves it to the pressure `p` with a Newton search.

### tFromPt0Ice

`double tFromPt0Ice(double pt0, double p)`

`float tFromPt0Ice(float pt0, float p)`

**Inputs:**

- `pt0`: potential temperature at 0 dbar in degrees C.
- `p`: sea pressure in dbar.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### turnerAngle

`double turnerAngle(double sa1, double ct1, double p1, double sa2, double ct2, double p2)`

`float turnerAngle(float sa1, float ct1, float p1, float sa2, float ct2, float p2)`

**Inputs:**

- `sa1`: Absolute Salinity in g/kg at level 1.
- `ct1`: Conservative Temperature in degrees C at level 1.
- `p1`: sea pressure in dbar at level 1.
- `sa2`: Absolute Salinity in g/kg at level 2.
- `ct2`: Conservative Temperature in degrees C at level 2.
- `p2`: sea pressure in dbar at level 2.

**Result:** the value that the function name says; the unit follows the inputs, as in the table of units above.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

### turnerProfile

`TurnerProfile turnerProfile(double[] sa, double[] ct, double[] p)`

`TurnerProfileF32 turnerProfile(float[] sa, float[] ct, float[] p)`

**Inputs:**

- `sa`: Absolute Salinity in g/kg.
- `ct`: Conservative Temperature in degrees C.
- `p`: sea pressure in dbar.

**Result:** arrays with one value for each level or pair of levels; the units follow the inputs.

**It fails when:** an input is outside the domain of the function or the result has no value; the method throws `Teos10Exception`.

## Accuracy

The results are the results of the C library, which uses the same calculation steps as the Rust code. The tests compare each Java result with a reference value from an independent calculation. A result passes when its error is within the same bound as in the other languages.


## Freezing with dissolved air

### tFreezingAir

Plain call: `Teos10.tFreezingAir(sa, p, 1.0)`.

**In plain words:** Tells you the freezing point of seawater that holds dissolved air. Plain call: `t_freezing_air(sa, p, 1.0)` for fully air-saturated water. With fraction 0 you get `t_freezing`.

`sa` is Absolute Salinity in g/kg and `p` is sea pressure in dbar. Both must be finite and nonnegative. The third input is a finite saturation fraction from 0 to 1. The result is in degrees C.

The air lowering is a linear approximation through 2.4 mK at zero salinity and 1.9 mK at 35.16504 g/kg. It has no pressure term. Fraction 0 preserves the air-free result.

Invalid input, no value, or failed convergence throws `Teos10Exception`.

Options: the `float` overload, `Teos10.tFreezingAir(sa, p, saturationFraction)`, computes in single precision. The `double` overload uses double precision.

```java
System.out.printf(java.util.Locale.ROOT, "%.12f%n", Teos10.tFreezingAir(35.16504, 0.0, 1.0));
```

```text
-1.921014315441
```

### ctFreezingAir

Plain call: `Teos10.ctFreezingAir(sa, p, 1.0)`.

**In plain words:** The same freezing point as a Conservative Temperature. Plain call: `ct_freezing_air(sa, p, 1.0)`.

`sa` is Absolute Salinity in g/kg and `p` is sea pressure in dbar. Both must be finite and nonnegative. The third input is a finite saturation fraction from 0 to 1. The result is in degrees C.

The air lowering is a linear approximation through 2.4 mK at zero salinity and 1.9 mK at 35.16504 g/kg. It has no pressure term. Fraction 0 preserves the air-free result.

Invalid input, no value, or failed convergence throws `Teos10Exception`.

Options: the `float` overload, `Teos10.ctFreezingAir(sa, p, saturationFraction)`, computes in single precision. The `double` overload uses double precision.

```java
System.out.printf(java.util.Locale.ROOT, "%.12f%n", Teos10.ctFreezingAir(35.16504, 0.0, 1.0));
```

```text
-1.918431173806
```

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-teos10/blob/main/CHANGELOG.md).

- **Java package 0.1.2 (not released yet).** The package has a method for every function of the C library, the error type `Teos10Exception` and the loader.
- **Rust crate 0.1.1 (2026-12-08).** The 38 functions are the same as in 0.1.0.
- **Rust crate 0.1.0 (2026-12-08).** First release. It has 38 seawater functions from the TEOS-10 Gibbs function. They work for `f32` and `f64`.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-teos10/issues).

The source of this page is at https://github.com/ricemath/ricemath-teos10/tree/main/java .

## Technical notes

This part is for maintainers.

### Licence

MIT OR Apache-2.0. See [LICENSE-MIT](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) and [LICENSE-APACHE](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

Not in this language: gibbs_u, gibbs_propagate, gibbs_ice_u, gibbs_ice_propagate.

## Uncertain numbers (foundation)

`Measured(value, stdDev)`, `Result`, `Propagate` (`call`, `rhoTPropagate`, `variance`, `seam`) and the error kinds `INVALID_STD_DEV` and `STD_DEV_UNAVAILABLE` give standard deviations through the C `_propagate` functions.

## Plain and uncertain calls side by side

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-teos10/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side.

A plain call takes numbers and gives a number. The uncertain call has the same name, takes `Measured` values (a value and a standard deviation) and gives a `Result`:

```java
import com.ricemath.teos10.Measured;
import com.ricemath.teos10.Result;
import com.ricemath.teos10.Teos10;

public class SideBySide {
    public static void main(String[] args) {
        double plain = Teos10.rhoT(35.0, 10.0, 1000.0);
        Result uncertain = Teos10.rhoT(new Measured(35.0, 0.1), new Measured(10.0, 0.05),
                new Measured(1000.0, 1.0));
        System.out.println(plain + " and " + uncertain.value() + " +/- " + uncertain.stdDev());
    }
}
```

`uncertain.value()` has the same bits as `plain`. `uncertain.gradient()` gives the rate of change of the result for each input, in the order of the arguments. Plain calls do not change: a call with `double` or `float` arguments compiles and runs as before, with no cast.

A call that fails throws `Teos10Exception` that names the reason and the input or output. Near a corner or an input limit the result is given with the `near_limit` warning in `uncertain.warnings()`.

## Technical notes

The offline project gate (`nice -n 10 tools/gate.sh`) uses `javac`, `javadoc` and `jar` to package and replay the host library without downloads. Its host jar is `target/java/ricemath-teos10.jar`. A direct `mvn -f java/pom.xml package` needs its build plugins available and bundles only the libraries already staged under `java/src/main/resources/native/`; the release workflow stages all five platforms first.

The Maven workflow builds and tests on a manual run. Only a `v*` tag can publish, after all five platforms pass. The `maven-central` environment must provide `MAVEN_CENTRAL_USERNAME`, `MAVEN_CENTRAL_PASSWORD`, `MAVEN_GPG_PRIVATE_KEY` (armored signing key) and `MAVEN_GPG_PASSPHRASE`. An existing version is skipped. No account or secret is created by the workflow.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
