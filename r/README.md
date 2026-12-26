# ricemathteos10

ricemathteos10 is the R package of ricemath-teos10, a library for people who work with seawater. It calculates the properties of seawater and ice with the TEOS-10 standard. You give it the salt content, the temperature and the depth of the water. It tells you, for example, how heavy the water is, how fast sound travels in it and at what temperature it freezes.

The package calls the C library of ricemath-teos10 (`libricemath_teos10_capi`). Build that library first with `cargo build --release -p ricemath-teos10-capi`, then install the package from the `r/` folder with `R CMD INSTALL r`.

## Quick start

This program calculates the in-situ density of seawater at SA = 35 g/kg, 10 °C and 1000 dbar.

```r
library(ricemathteos10)

cat(sprintf("rho_t: %.6f\n", rho_t(35, 10, 1000)))
```

```text
rho_t: 1031.305621
```

Each function also has an `_f32` form. Units: `sa` in g/kg, `sp` has no unit, `t`, `ct` and `pt` in °C (ITS-90), `p` in dbar (sea pressure). A bad input stops with an error of class `teos10_error`.

## Uncertain numbers

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-teos10/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side.

Plain calls do not change. This section is for a reader who has a measured number with a standard deviation (std_dev) and wants the std_dev of the result.

A function takes an object of the S3 class `uncertain` in the place of a plain number. The call has the same name. The package needs three things from the class: the accessors `nominal(x)` and `std_dev(x)` and the arithmetic operators `+`, `-` and `*`. The result is an object of the same class. Its nominal value is the plain result and its std_dev is the std_dev that follows from the std_dev of the input. This program shows the plain call and the uncertain call side by side. The class in it is a small class for this page; use the class of your own package of uncertain numbers instead. The library loads no such package.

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

Read the result with these rules:

- The std_dev of the result has the unit of the result (here kg/m^3). The std_dev of an input has the unit of that input. For a temperature it is a difference: 0.1 here means 0.1 °C, a difference of temperature, not a temperature.
- Near a limit of an input or a corner of the valid range the function still gives the result, and it signals a warning of class `near_limit`, the near_limit warning. A std_dev near such a point can be too small or too large.
- A function with more than one output returns an object of class `teos10_uncertain_result`. When the std_dev of one field is not available at the point, that field is `NA` and the attribute `unavailable` maps its name to the reason.
- A function that takes an array (a batch function) does not take an uncertain number. It stops with an error of class `teos10_type_error`, the type error for batch arrays. Pass plain numbers.
- A std_dev of 0 is an exact input. A negative, infinite or NaN std_dev stops with an error of class `teos10_invalid_std_dev`.
- When two inputs come from one measured number, the correlation is kept if the class has a `covariance(x, y)` function.

## Bulk call: one call for a whole column

`teos10_bulk("rho", sa, ct, p)` runs a function for all rows with one call into the C library.
The inputs are numeric vectors or data frame columns; a vector of length 1 is used for every row.
It gives `list(values, status)`. A failed row has `NA` in `values` and its code in `status`; a
good row has status 0 and the bits of the plain function. `teos10_bulk_column(df, "rho",
c("sa", "ct", "p"))` takes the columns of a data frame and gives the values with the status in
the attribute `"status"`.
