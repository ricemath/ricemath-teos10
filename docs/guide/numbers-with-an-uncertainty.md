# Numbers with an uncertainty: give a standard deviation, get one back

**Languages:** [Rust](https://github.com/ricemath/ricemath-teos10/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-teos10/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-teos10/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-teos10/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-teos10/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-teos10/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-teos10/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-teos10/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-teos10/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-teos10/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-teos10/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-teos10/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-teos10/blob/main/cobol/README.md)

Use this page when an input is a measurement with a known spread and you want the spread of the result. You give each measured input as a pair: the value and its standard deviation (std_dev). You get the value of the result and its std_dev.

If you have plain numbers and want a plain result, you do not need this page. The calls on the other pages are enough.

## When to use it

- A temperature, a salinity or a pressure comes from an instrument with a stated error.
- You want to know how much that error moves the density, the sound speed or another result.
- You want a warning when an input is close to the edge of its range.

## Without uncertainty nothing changes

Plain calls do not change. A plain call has the same name, the same arguments, the same type of result and the same speed as before. It has no new argument. You install nothing more. The value of an uncertain result has the same bits as the plain result.

## What std_dev means

The std_dev of an input is its standard deviation, in the unit of the input. For a temperature it is a difference: 0.1 means 0.1 degrees C, not a temperature of 0.1 degrees C. A std_dev of 0 means that the input is exact. A std_dev that is negative, infinite or NaN gives an error that names `std_dev`.

The std_dev of the result is in the unit of the result. The library finds it with the first-order method: it multiplies the slope of the result in each input by the std_dev of that input and adds the squares. The method is first order, so it is good when the std_dev is small against the scale on which the function bends.

## Worked example: density

`rho_t` is the most used function. It takes Absolute Salinity `sa` in g/kg, in-situ temperature `t` in degrees C and sea pressure `p` in dbar. Here `t` is 10.0 with a std_dev of 0.1 and the other inputs are exact.

### Python

The plain call:

```python
import pyrmathteos10 as rm

plain = rm.rho_t(35.0, 10.0, 1000.0)
print(f"plain: {plain:.6f}")
```

```text
plain: 1031.305621
```

The uncertain call. It has the same name and one measured number in place of `t`. The class `Measured` is a small class for this page. Use the class of your own package of uncertain numbers. The library imports no such package.

```python
import pyrmathteos10 as rm


class Measured:
    """A measured number: a nominal value and a std_dev."""

    def __init__(self, nominal, std_dev, slope=1.0):
        self.nominal = nominal
        self.source = std_dev
        self.slope = slope

    @property
    def std_dev(self):
        return abs(self.slope) * self.source

    def __sub__(self, other):
        return Measured(self.nominal - other, self.source, self.slope)

    def __radd__(self, other):
        return Measured(other + self.nominal, self.source, self.slope)

    def __rmul__(self, factor):
        return Measured(factor * self.nominal, self.source, factor * self.slope)


plain = rm.rho_t(35.0, 10.0, 1000.0)
print(f"plain: {plain:.6f}")
x = Measured(10.0, 0.1)
result = rm.rho_t(35.0, x, 1000.0)
print(f"uncertain: {result.nominal:.6f} +- {result.std_dev:.6f}")
```

```text
plain: 1031.305621
uncertain: 1031.305621 +- 0.018953
```

### R

The plain call:

```r
library(ricemathteos10)

plain <- rho_t(35, 10, 1000)
cat(sprintf("plain: %.6f\n", plain))
```

```text
plain: 1031.305621
```

The uncertain call:

```r
library(ricemathteos10)

measured <- function(nominal, std_dev, slope = 1) {
  structure(list(nominal = nominal, source = std_dev, slope = slope), class = "uncertain")
}
nominal.uncertain <- function(x) x$nominal
std_dev.uncertain <- function(x) abs(x$slope) * x$source
Ops.uncertain <- function(e1, e2) {
  x <- if (inherits(e1, "uncertain")) e1 else e2
  k <- if (inherits(e1, "uncertain")) e2 else e1
  if (.Generic == "*") {
    x$nominal <- k * x$nominal
    x$slope <- k * x$slope
  } else if (.Generic == "+") {
    x$nominal <- k + x$nominal
  } else if (.Generic == "-") {
    x$nominal <- x$nominal - k
  } else {
    stop("operator not in this small class")
  }
  x
}

plain <- rho_t(35, 10, 1000)
cat(sprintf("plain: %.6f\n", plain))
x <- measured(10, 0.1)
result <- rho_t(35, x, 1000)
cat(sprintf("uncertain: %.6f +- %.6f\n", nominal.uncertain(result), std_dev.uncertain(result)))
```

```text
plain: 1031.305621
uncertain: 1031.305621 +- 0.018953
```

### Rust, Java, C#, Go, JavaScript, Perl, MATLAB, Ada, Fortran, COBOL and Excel

Each language has the same change: one measured number (value, std_dev) in place of each plain input, in the order of the plain function. The example of each language is on its own page, next to the plain call:

- Rust: [README](../../README.md), the section `Uncertain numbers`.
- Java: [java/README.md](../../java/README.md), the section `Plain and uncertain calls side by side`.
- C#: [csharp/README.md](../../csharp/README.md), the section `Plain and uncertain calls side by side`. `Teos10.RhoT(new Measured(35.0, 0.1), new Measured(10.0, 0.05), new Measured(1000.0, 1.0))` gives a `Result` with `Value`, `StdDev`, `Gradient` and `Warnings`.
- JavaScript: [wasm/js/README.md](../../wasm/js/README.md), the section `Uncertainty`. The inputs count as independent. For inputs that are not independent, use the gradient and the correlation, as the page says.
- Perl: [docs/perl.md](../perl.md), the section `Uncertainty`. The inputs count as independent.
- MATLAB and Octave: [docs/matlab.md](../matlab.md), the section `Uncertainty`. The inputs count as independent.
- Go, Ada, Fortran, COBOL and Excel: see [docs/go.md](../go.md), [docs/ada.md](../ada.md), [docs/fortran.md](../fortran.md), [cobol/README.md](../../cobol/README.md) and [docs/excel.md](../excel.md).

## How a warning looks

A warning means: the value plus or minus 2 std_dev of an input leaves the range of that input. You still get the full result, and the warning names the input. It is never silent and it is not an error. A value that is outside the range is an error, as in the plain call.

- Python: the warning class `NearLimitWarning`.
- R: a warning of class `near_limit`.
- Rust, Java and C#: a `near_limit` warning in the result (`warning` in Rust, `warnings()` in Java, `Warnings` in C#).
- JavaScript and Perl: the text `near_limit: sa` in the list `warnings`.
- MATLAB and Octave: the warning with the identifier `ricemath:teos10:near_limit`.

Some functions change their formula at a place inside the range. When that place is within 2 std_dev of your value, the library checks the step of the value across it. If the step is small against the std_dev (a corner), you get the result with the near_limit warning. Near a corner the larger std_dev is given, so the result never looks more exact than it is.

## An output that is unavailable

When the step across such a place is large (a jump), the std_dev of that output is unavailable. The result then says why. The other outputs of the same call stay normal. A function with one output gives an error. A slope that is infinite, for example the slope in `sa` at `sa` = 0, gives the same.

What to do: make the input exact (std_dev 0) if it has no real spread, move the nominal value away from the place, or use the plain call and take the spread from your own test.

## Correlated inputs

The library takes the inputs as independent unless you give a correlation. Two inputs from one instrument are often correlated. Then the std_dev of the result can be larger or smaller. The variance of the result is the sum over i and j of g[i] g[j] u[i] u[j] r[i][j]: g are the slopes, u the std_dev values and r the correlation matrix. With no matrix given, r is the identity. The `_propagate` form of a function takes the correlation matrix and gives the gradient. In Python and R, the class of your uncertain number keeps the correlation if it has a `covariance` function.

## Release notes

This page is new. Plain calls are the same as before.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Rust: one type for all ricemath libraries

In Rust, the measured number is the type `Measured` of the shared crate `ricemath-core`. Each ricemath library uses it, so a value from one library goes into a `_u` function of another with no conversion. This is a Rust API change for release 0.2.0.
