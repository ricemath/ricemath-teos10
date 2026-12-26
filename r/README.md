# ricemathteos10

**Languages:** [Rust](https://github.com/ricemath/ricemath-teos10/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-teos10/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-teos10/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-teos10/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-teos10/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-teos10/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-teos10/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-teos10/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-teos10/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-teos10/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-teos10/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-teos10/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-teos10/blob/main/cobol/README.md)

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

## Errors

A bad input stops with an error. Its class list starts with `teos10_error`, then the kind, for example `teos10_invalid_input`. The message names the field that is wrong. Catch it with `tryCatch`:

```r
library(ricemathteos10)

r <- tryCatch(rho_t(-1, 10, 0), teos10_error = function(e) e)
cat("class:", class(r)[[2]], "\n")
cat("message:", conditionMessage(r), "\n")
```

```text
class: teos10_invalid_input 
message: invalid_input in sa: must be finite and at least 0 
```

An argument that is not one number (a text, or a vector of more than one value) stops with the message `each argument must be one number`. An error in a function never crosses the C call: R gets a plain error and the session goes on.

## New in this release

The package has now the ice functions (`cp_ice`, `sound_speed_ice`, `specvol_ice`, `pt_from_t_ice`, `pt0_from_t_ice` and the others), the entropy and Conservative Temperature functions (`entropy_from_ct`, `ct_from_entropy`, `ct_first_derivatives` and the others), `sigma2`, `sigma3`, `sigma4`, `coriolis`, `geostrophic_velocity` and the two streamfunctions. This program shows five of them:

```r
library(ricemathteos10)

cat(sprintf("sound_speed_ice: %.6f\n", sound_speed_ice(-10, 100)))
cat(sprintf("cp_ice: %.6f\n", cp_ice(-10, 100)))
cat(sprintf("pt_from_t_ice: %.6f\n", pt_from_t_ice(-10, 100, 0)))
cat(sprintf("sigma2: %.6f\n", sigma2(35, 10)))
cat(sprintf("coriolis: %.6e\n", coriolis(30)))
```

```text
sound_speed_ice: 3110.442567
cp_ice: 2022.945437
pt_from_t_ice: -10.021929
sigma2: 35.638908
coriolis: 7.292115e-05
```

## Functions

Every function takes one number for each input and gives a number. A function with several results gives a numeric vector in the order of the list of results. Each function has an `_f32` form. An input that is not a finite number gives an error. The input limits are in the lists below.

### adiabatic_lapse_rate_ice

**In plain words:** The adiabatic lapse rate of ice.

**Inputs:**

- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.

**Result:** K/Pa.

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`adiabatic_lapse_rate_ice_f32` takes and gives 32-bit numbers.

### alpha

**In plain words:** Tells you how much the water expands when its Conservative Temperature rises.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Thermal expansion coefficient in 1/K.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

`alpha_f32` takes and gives 32-bit numbers.

### alpha_on_beta

**In plain words:** The ratio of the thermal expansion to the saline contraction.

**Inputs:** | Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity. | 0 or more. |
| `ct` | `float` | °C | Conservative Temperature. | Any finite number. |
| `p` | `float` | dbar | sea pressure. | 0 or more. |

**Result:** `float`. Unit: g/kg per K.

`alpha_on_beta_f32` takes and gives 32-bit numbers.

### alpha_wrt_t

**In plain words:** Tells you how much the water expands when it gets warmer.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Thermal expansion coefficient in 1/K.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

`alpha_wrt_t_f32` takes and gives 32-bit numbers.

### alpha_wrt_t_ice

**In plain words:** The thermal expansion coefficient of ice.

**Inputs:**

- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.

**Result:** 1/K.

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`alpha_wrt_t_ice_f32` takes and gives 32-bit numbers.

### beta

**In plain words:** Tells you how much the water shrinks when you add salt and keep Conservative Temperature constant.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Haline contraction coefficient in kg/g.

**It fails when:** an input is not a finite number, `sa` is 0 or below, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

`beta_f32` takes and gives 32-bit numbers.

### beta_const_t

**In plain words:** Tells you how much the water shrinks when you add salt.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Haline contraction coefficient in kg/g.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

`beta_const_t_f32` takes and gives 32-bit numbers.

### chem_potential_relative_t

**In plain words:** Tells you the chemical potential of the salt relative to the water.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Relative chemical potential in J/g.

**It fails when:** an input is not a finite number, `sa` is 0 or below, or `p` is below 0; or the result is too large for the number type.

`chem_potential_relative_t_f32` takes and gives 32-bit numbers.

### chem_potential_water_ice

**In plain words:** The chemical potential of water in ice.

**Inputs:**

- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.

**Result:** J/kg.

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`chem_potential_water_ice_f32` takes and gives 32-bit numbers.

### chem_potential_water_t

**In plain words:** Tells you the chemical potential of the water itself in seawater.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Chemical potential in J/g.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

`chem_potential_water_t_f32` takes and gives 32-bit numbers.

### coriolis

**In plain words:** Gives the Coriolis parameter at a latitude.

**Inputs:** `lat` in degrees, from -90 to 90.

**Result:** Coriolis parameter in 1/s.

`coriolis_f32` takes and gives 32-bit numbers.

### cp_ice

**In plain words:** The isobaric heat capacity of ice.

**Inputs:**

- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.

**Result:** J/(kg K).

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`cp_ice_f32` takes and gives 32-bit numbers.

### cp_t

**In plain words:** Tells you how much heat 1 kg of water takes in to warm up by 1 degree at a constant pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isobaric heat capacity in J/(kg K).

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

`cp_t_f32` takes and gives 32-bit numbers.

### ct_first_derivatives

**In plain words:** The two first derivatives of Conservative Temperature with Absolute Salinity and potential temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. 0 or more.
- `pt`: potential temperature in degrees C. Finite.

**Result:** K per (g/kg) and K per K.

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`ct_first_derivatives_f32` takes and gives 32-bit numbers.

### ct_first_derivatives_wrt_t

**In plain words:** The three first derivatives of Conservative Temperature with Absolute Salinity, in-situ temperature and pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. 0 or more.
- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.

**Result:** K per (g/kg), K per K and K per Pa.

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`ct_first_derivatives_wrt_t_f32` takes and gives 32-bit numbers.

### ct_freezing

**In plain words:** Tells you the freezing point of seawater as a Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Freezing Conservative Temperature in degrees C.

**It fails when:** `sa` or `p` is not a finite number or is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

`ct_freezing_f32` takes and gives 32-bit numbers.

### ct_freezing_air

**In plain words:** The same freezing point as a Conservative Temperature. Plain call: `ct_freezing_air(sa, p, 1.0)`.

**Inputs:** as `t_freezing_air`.

**Result:** Freezing Conservative Temperature in degrees C.

**It fails when:** as `t_freezing_air`.

`ct_freezing_air_f32` takes and gives 32-bit numbers.

### ct_freezing_first_derivatives

**In plain words:** The two first derivatives of the Conservative Temperature at freezing, as a tuple.

**Inputs:** | Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity. | 0 or more. |
| `p` | `float` | dbar | sea pressure. | 0 or more. |

**Result:** `tuple[float, float]`. Unit: °C per g/kg and °C per dbar.

`ct_freezing_first_derivatives_f32` takes and gives 32-bit numbers.

### ct_from_enthalpy

**In plain words:** The Conservative Temperature from specific enthalpy.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. 0 or more.
- `h`: specific enthalpy in J/kg. Finite.
- `p`: sea pressure in dbar. 0 or more.

**Result:** degrees C.

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`ct_from_enthalpy_f32` takes and gives 32-bit numbers.

### ct_from_entropy

**In plain words:** The Conservative Temperature from specific entropy.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. 0 or more.
- `entropy`: specific entropy in J/(kg K). Finite.

**Result:** degrees C.

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`ct_from_entropy_f32` takes and gives 32-bit numbers.

### ct_from_pt

**In plain words:** Changes potential temperature into Conservative Temperature. Use Conservative Temperature when you track heat in the ocean.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `pt`: potential temperature in degrees C. Any finite number.

**Result:** Conservative Temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0; or the result is too large for the number type.

`ct_from_pt_f32` takes and gives 32-bit numbers.

### ct_from_t

**In plain words:** Changes the temperature that you measure into Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Conservative Temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

`ct_from_t_f32` takes and gives 32-bit numbers.

### ct_maxdensity

**In plain words:** The Conservative Temperature of maximum density.

**Inputs:** | Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity. | 0 or more. |
| `p` | `float` | dbar | sea pressure. | 0 or more. |

**Result:** `float`. Unit: °C.

`ct_maxdensity_f32` takes and gives 32-bit numbers.

### dilution_coefficient_t

**In plain words:** Tells you how the chemical potential of the water changes when you add salt.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Dilution coefficient in J/g.

**It fails when:** an input is not a finite number, `sa` is 0 or below, or `p` is below 0; or the result is too large for the number type.

`dilution_coefficient_t_f32` takes and gives 32-bit numbers.

### dynamic_enthalpy

**In plain words:** The dynamic enthalpy.

**Inputs:** | Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity. | 0 or more. |
| `ct` | `float` | °C | Conservative Temperature. | Any finite number. |
| `p` | `float` | dbar | sea pressure. | 0 or more. |

**Result:** `float`. Unit: J/kg.

`dynamic_enthalpy_f32` takes and gives 32-bit numbers.

### enthalpy_ice

**In plain words:** The specific enthalpy of ice.

**Inputs:**

- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.

**Result:** J/kg.

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`enthalpy_ice_f32` takes and gives 32-bit numbers.

### enthalpy_t

**In plain words:** Tells you the heat content of the water at its pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific enthalpy in J/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

`enthalpy_t_f32` takes and gives 32-bit numbers.

### entropy_from_ct

**In plain words:** The specific entropy from Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. 0 or more.
- `ct`: Conservative Temperature in degrees C. Finite.

**Result:** J/(kg K).

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`entropy_from_ct_f32` takes and gives 32-bit numbers.

### entropy_from_pt

**In plain words:** The specific entropy from potential temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. 0 or more.
- `pt`: potential temperature in degrees C. Finite.

**Result:** J/(kg K).

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`entropy_from_pt_f32` takes and gives 32-bit numbers.

### entropy_ice

**In plain words:** The specific entropy of ice.

**Inputs:**

- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.

**Result:** J/(kg K).

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`entropy_ice_f32` takes and gives 32-bit numbers.

### entropy_t

**In plain words:** Tells you the entropy of the water. Entropy is a measure of the heat that the water cannot turn into work.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific entropy in J/(kg K).

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

`entropy_t_f32` takes and gives 32-bit numbers.

### frazil_properties

**In plain words:** Gives the seawater and ice fraction when frazil ice forms from a bulk enthalpy.

**Inputs:** `sa_bulk` in g/kg, more than 0; `h_bulk` in J/kg; `p` in Pa, 0 or more.

**Result:** Absolute Salinity (g/kg), Conservative Temperature (°C) and ice mass fraction (kg/kg).

`frazil_properties_f32` takes and gives 32-bit numbers.

### frazil_properties_potential

**In plain words:** Gives the seawater and ice fraction when frazil ice forms from a bulk potential enthalpy.

**Inputs:** `sa_bulk` in g/kg, more than 0; `h_pot_bulk` in J/kg; `p` in Pa, 0 or more.

**Result:** Absolute Salinity (g/kg), Conservative Temperature (°C) and ice mass fraction (kg/kg).

`frazil_properties_potential_f32` takes and gives 32-bit numbers.

### frazil_ratios_adiabatic

**In plain words:** Gives how salinity and temperature change when frazil ice forms without heat exchange.

**Inputs:** `sa` in g/kg, more than 0; `p` in Pa, 0 or more; `w_ih` in kg/kg, from 0 to less than 1.

**Result:** dSA/dCT (g/kg per °C), dSA/dP (g/kg per Pa) and dCT/dP (°C per Pa).

`frazil_ratios_adiabatic_f32` takes and gives 32-bit numbers.

### geo_strf_dyn_height_trapz

**In plain words:** Gives the dynamic height anomaly of each level of a profile.

**Inputs:** lists of equal length `sa` (g/kg), `ct` (°C), `p` (dbar); `p_ref` in dbar.

**Result:** Dynamic height anomaly of each level in m²/s², trapezoidal rule.

`geo_strf_dyn_height_trapz_f32` takes and gives 32-bit numbers.

### geo_strf_montgomery_trapz

**In plain words:** Gives the Montgomery streamfunction of each level of a profile.

**Inputs:** lists of equal length `sa` (g/kg), `ct` (°C), `p` (dbar); `p_ref` in dbar.

**Result:** Montgomery streamfunction of each level in m²/s², trapezoidal rule.

`geo_strf_montgomery_trapz_f32` takes and gives 32-bit numbers.

### geostrophic_velocity

**In plain words:** Gives the current speed between two stations from their streamfunctions.

**Inputs:** `strf_a`, `strf_b` in m²/s²; `distance` in m, more than 0; `lat` in degrees, from -90 to 90.

**Result:** Geostrophic velocity in m/s.

`geostrophic_velocity_f32` takes and gives 32-bit numbers.

### gibbs

**In plain words:** Gives the Gibbs energy of seawater, or one of its rates of change. You need it when you want a property that has no function of its own.

**Inputs:**

- `ns`, `nt`, `np`: how many times to take the rate of change with respect to salinity, temperature and pressure. Whole numbers; `ns + nt + np` is at most 2.
- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** The Gibbs energy in J/kg, or the chosen rate of change.

**It fails when:** `ns + nt + np` is more than 2; an input is not a finite number; `sa` or `p` is below 0; `sa` is 0 and `ns` is 1 or more; or the result is too large for the number type.

`gibbs_f32` takes and gives 32-bit numbers.

### gibbs_ice

**In plain words:** Gives the Gibbs energy of ice, or one of its rates of change. You need it for a property of ice that has no function of its own.

**Inputs:**

- `nt`, `np`: how many times to take the rate of change with respect to temperature and pressure. Whole numbers; `nt + np` is at most 2.
- `t`: ice temperature in degrees C (ITS-90). Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** The Gibbs energy of ice in J/kg, or the chosen rate of change.

**It fails when:** `nt + np` is more than 2; `t` is not a finite number; `p` is not finite or is below 0; or the result is too large for the number type.

`gibbs_ice_f32` takes and gives 32-bit numbers.

### helmholtz_energy_ice

**In plain words:** The Helmholtz energy of ice.

**Inputs:**

- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.

**Result:** J/kg.

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`helmholtz_energy_ice_f32` takes and gives 32-bit numbers.

### internal_energy_ice

**In plain words:** The specific internal energy of ice.

**Inputs:**

- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.

**Result:** J/kg.

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`internal_energy_ice_f32` takes and gives 32-bit numbers.

### internal_energy_t

**In plain words:** Tells you the energy that is stored inside the water, without the work of the pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific internal energy in J/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

`internal_energy_t_f32` takes and gives 32-bit numbers.

### kappa_const_t

**In plain words:** Tells you how much the water shrinks when you squeeze it at a constant temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isothermal compressibility in 1/Pa.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

`kappa_const_t_f32` takes and gives 32-bit numbers.

### kappa_ice

**In plain words:** The isentropic compressibility of ice.

**Inputs:**

- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.

**Result:** 1/Pa.

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`kappa_ice_f32` takes and gives 32-bit numbers.

### kappa_t

**In plain words:** Tells you how much the water shrinks when you squeeze it fast, so that no heat flows in or out.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isentropic compressibility in 1/Pa.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

`kappa_t_f32` takes and gives 32-bit numbers.

### kappa_t_ice

**In plain words:** The isothermal compressibility of ice.

**Inputs:**

- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.

**Result:** 1/Pa.

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`kappa_t_ice_f32` takes and gives 32-bit numbers.

### latentheat_melting

**In plain words:** The latent heat of melting of ice into seawater.

**Inputs:** | Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity. | 0 or more. |
| `p` | `float` | dbar | sea pressure. | 0 or more. |

**Result:** `float`. Unit: J/kg.

`latentheat_melting_f32` takes and gives 32-bit numbers.

### melting_ice_equilibrium_sa_ct_ratio

**In plain words:** The SA to CT ratio of the equilibrium of melting ice and seawater.

**Inputs:** | Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity. | 0 or more. |
| `p` | `float` | dbar | sea pressure. | 0 or more. |

**Result:** `float`. Unit: g/kg per °C.

`melting_ice_equilibrium_sa_ct_ratio_f32` takes and gives 32-bit numbers.

### melting_ice_into_seawater

**In plain words:** The final SA and CT after ice melts into seawater, as a tuple.

**Inputs:** | Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity. | 0 or more. |
| `ct` | `float` | °C | Conservative Temperature. | Any finite number. |
| `p` | `float` | dbar | sea pressure. | 0 or more. |
| `w_ih` | `float` | 1 | mass fraction of ice that melts. | Any finite number. |
| `t_ih` | `float` | °C | temperature of the ice. | Any finite number. |

**Result:** `tuple[float, float]`. Unit: g/kg and °C.

`melting_ice_into_seawater_f32` takes and gives 32-bit numbers.

### melting_ice_sa_ct_ratio

**In plain words:** The ratio of the SA change to the CT change when ice melts into seawater.

**Inputs:** | Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity. | 0 or more. |
| `ct` | `float` | °C | Conservative Temperature. | Any finite number. |
| `p` | `float` | dbar | sea pressure. | 0 or more. |
| `t_ih` | `float` | °C | temperature of the ice. | Any finite number. |

**Result:** `float`. Unit: g/kg per °C.

`melting_ice_sa_ct_ratio_f32` takes and gives 32-bit numbers.

### n_squared

**In plain words:** Tells you how stable the layering of the water is between two measurements. A positive number means stable layers.

**Inputs:**

- `sa1`, `sa2`: Absolute Salinity in g/kg at the upper and the lower point. Finite numbers, more than 0.
- `ct1`, `ct2`: Conservative Temperature in degrees C at the two points. Finite numbers.
- `p1`, `p2`: sea pressure in dbar at the two points. `p1` is 0 or more, and `p2` is more than `p1`.
- `grav`: gravity in m/s^2. A finite number, more than 0.

**Result:** The squared buoyancy frequency in 1/s^2.

**It fails when:** an input is not a finite number, `sa1` or `sa2` is 0 or below, `p1` is below 0, `p2` is not more than `p1`, or `grav` is 0 or below; the internal search for a temperature does not settle; or the result is too large for the number type.

`n_squared_f32` takes and gives 32-bit numbers.

### n_squared_profile

**In plain words:** Gives the stability for a whole column of measurements in one call. You need it for a full profile from a ship or a float.

**Inputs:**

- `sa`, `ct`, `p`: lists with the same length, at least 2, in the units of `n_squared`.
- `grav`: gravity in m/s^2. A finite number, more than 0.
- `n2`, `p_mid`: output lists. Each one has one place less than `sa`.

**Result:** Nothing. It writes the stability of each pair into `n2` and the middle pressure into `p_mid`.

**It fails when:** a list is too short or the lists have different lengths; or one pair fails like `n_squared`. The pairs before the failure stay written.

`n_squared_profile_f32` takes and gives 32-bit numbers.

### pot_enthalpy_from_pt

**In plain words:** Tells you the heat content of water at the sea surface, from its potential temperature. You need it as a step towards Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `pt`: potential temperature in degrees C. Any finite number.

**Result:** Potential enthalpy in J/kg.

**It fails when:** an input is not a finite number, `sa` is below 0; or the result is too large for the number type.

`pot_enthalpy_from_pt_f32` takes and gives 32-bit numbers.

### pot_enthalpy_ice_freezing

**In plain words:** The potential enthalpy of ice at the freezing point.

**Inputs:** | Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity. | 0 or more. |
| `p` | `float` | dbar | sea pressure. | 0 or more. |

**Result:** `float`. Unit: J/kg.

`pot_enthalpy_ice_freezing_f32` takes and gives 32-bit numbers.

### pressure_coefficient_ice

**In plain words:** The pressure coefficient of ice.

**Inputs:**

- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.

**Result:** Pa/K.

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`pressure_coefficient_ice_f32` takes and gives 32-bit numbers.

### pt0_from_t

**In plain words:** Tells you what temperature a water parcel would have at the sea surface. You need it to compare water from different depths.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Potential temperature at sea pressure 0, in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

`pt0_from_t_f32` takes and gives 32-bit numbers.

### pt0_from_t_ice

**In plain words:** The potential temperature of ice at zero sea pressure.

**Inputs:**

- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.

**Result:** degrees C.

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`pt0_from_t_ice_f32` takes and gives 32-bit numbers.

### pt_first_derivatives

**In plain words:** The two first derivatives of potential temperature with Absolute Salinity and Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. 0 or more.
- `ct`: Conservative Temperature in degrees C. Finite.

**Result:** K per (g/kg) and K per K.

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`pt_first_derivatives_f32` takes and gives 32-bit numbers.

### pt_from_ct

**In plain words:** Changes Conservative Temperature into potential temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.

**Result:** Potential temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

`pt_from_ct_f32` takes and gives 32-bit numbers.

### pt_from_entropy

**In plain words:** The potential temperature from specific entropy.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. 0 or more.
- `entropy`: specific entropy in J/(kg K). Finite.

**Result:** degrees C.

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`pt_from_entropy_f32` takes and gives 32-bit numbers.

### pt_from_t

**In plain words:** Tells you what temperature a water parcel would have if you moved it, without heat exchange, to another pressure. You need it to compare water from different depths.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.
- `p_ref`: reference sea pressure in dbar. Any finite number, 0 or more.

**Result:** Potential temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0, or `p_ref` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

`pt_from_t_f32` takes and gives 32-bit numbers.

### pt_from_t_ice

**In plain words:** The potential temperature of ice at a reference pressure.

**Inputs:**

- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.
- `p_ref`: reference sea pressure in dbar. 0 or more.

**Result:** degrees C.

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`pt_from_t_ice_f32` takes and gives 32-bit numbers.

### rho

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

`rho_f32` takes and gives 32-bit numbers.

### rho_ice

**In plain words:** Tells you the density of ice. You need it to know how much ice floats above the water.

**Inputs:**

- `t`: ice temperature in degrees C (ITS-90). Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**It fails when:** `t` is not a finite number; `p` is not finite or is below 0; or the result is too large for the number type.

`rho_ice_f32` takes and gives 32-bit numbers.

### rho_t

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

`rho_t_f32` takes and gives 32-bit numbers.

### sa_from_rho

**In plain words:** The Absolute Salinity that gives a stated in-situ density.

**Inputs:** | Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rho` | `float` | kg/m³ | in-situ density. | Finite and above 0. |
| `ct` | `float` | °C | Conservative Temperature. | Any finite number. |
| `p` | `float` | dbar | sea pressure. | 0 or more. |

**Result:** `float`. Unit: g/kg.

`sa_from_rho_f32` takes and gives 32-bit numbers.

### sa_from_sp

**In plain words:** Changes the salinity that an instrument reports into Absolute Salinity, when you know the local anomaly. Most other functions of this library need Absolute Salinity.

**Inputs:**

- `sp`: Practical Salinity. It has no unit. Any finite number, 0 or more.
- `delta_sa`: the Absolute Salinity Anomaly in g/kg. You supply it. Any finite number.

**Result:** Absolute Salinity in g/kg.

**It fails when:** `sp` is not a finite number or is below 0; `delta_sa` is not a finite number; the result is below 0; or the result is too large for the number type.

`sa_from_sp_f32` takes and gives 32-bit numbers.

### sigma0

**In plain words:** Tells you the density that the water would have at the surface, minus 1000 kg/m^3. Oceanographers use it to see which water floats on which.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.

**Result:** Potential density anomaly in kg/m^3.

**It fails when:** an input is not a finite number, or `sa` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

`sigma0_f32` takes and gives 32-bit numbers.

### sigma1

**In plain words:** The potential density anomaly at 1000 dbar.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. 0 or more.
- `ct`: Conservative Temperature in degrees C. Finite.

**Result:** kg/m^3.

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`sigma1_f32` takes and gives 32-bit numbers.

### sigma2

**In plain words:** The potential density anomaly at 2000 dbar.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. 0 or more.
- `ct`: Conservative Temperature in degrees C. Finite.

**Result:** kg/m^3.

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`sigma2_f32` takes and gives 32-bit numbers.

### sigma3

**In plain words:** The potential density anomaly at 3000 dbar.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. 0 or more.
- `ct`: Conservative Temperature in degrees C. Finite.

**Result:** kg/m^3.

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`sigma3_f32` takes and gives 32-bit numbers.

### sigma4

**In plain words:** The potential density anomaly at 4000 dbar.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. 0 or more.
- `ct`: Conservative Temperature in degrees C. Finite.

**Result:** kg/m^3.

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`sigma4_f32` takes and gives 32-bit numbers.

### sound_speed

**In plain words:** Tells you how fast sound travels in the water.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Sound speed in m/s.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

`sound_speed_f32` takes and gives 32-bit numbers.

### sound_speed_ice

**In plain words:** The speed of sound in ice.

**Inputs:**

- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.

**Result:** m/s.

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`sound_speed_ice_f32` takes and gives 32-bit numbers.

### sound_speed_t

**In plain words:** Tells you how fast sound travels in the water. You need it for sonar and for acoustic work.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Sound speed in m/s.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

`sound_speed_t_f32` takes and gives 32-bit numbers.

### sp_from_sa

**In plain words:** Changes Absolute Salinity into the salinity that an instrument reports, when you know the local anomaly.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `delta_sa`: the Absolute Salinity Anomaly in g/kg. You supply it. Any finite number.

**Result:** Practical Salinity, with no unit.

**It fails when:** `sa` is not a finite number or is below 0; `delta_sa` is not a finite number; `sa - delta_sa` is below 0; or the result is too large for the number type.

`sp_from_sa_f32` takes and gives 32-bit numbers.

### sp_from_sr

**In plain words:** Changes Reference Salinity back into the salinity that an instrument reports.

**Inputs:**

- `sr`: Reference Salinity in g/kg. Any finite number, 0 or more.

**Result:** Practical Salinity, with no unit.

**It fails when:** `sr` is not a finite number or is below 0; or the result is too large for the number type.

`sp_from_sr_f32` takes and gives 32-bit numbers.

### specvol

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific volume in m^3/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

`specvol_f32` takes and gives 32-bit numbers.

### specvol_anom_standard

**In plain words:** The specific volume anomaly against the standard ocean (SA 35.16504 g/kg, CT 0 °C).

**Inputs:** | Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity. | 0 or more. |
| `ct` | `float` | °C | Conservative Temperature. | Any finite number. |
| `p` | `float` | dbar | sea pressure. | 0 or more. |

**Result:** `float`. Unit: m³/kg.

`specvol_anom_standard_f32` takes and gives 32-bit numbers.

### specvol_ice

**In plain words:** The specific volume of ice.

**Inputs:**

- `t`: in-situ temperature in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.

**Result:** m^3/kg.

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`specvol_ice_f32` takes and gives 32-bit numbers.

### specvol_t

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills. It is the inverse of density.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific volume in m^3/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

`specvol_t_f32` takes and gives 32-bit numbers.

### sr_from_sp

**In plain words:** Changes the salinity that an instrument reports into Reference Salinity, a value in g/kg.

**Inputs:**

- `sp`: Practical Salinity. It has no unit. Any finite number, 0 or more.

**Result:** Reference Salinity in g/kg.

**It fails when:** `sp` is not a finite number or is below 0; or the result is too large for the number type.

`sr_from_sp_f32` takes and gives 32-bit numbers.

### stability_ratio

**In plain words:** The stability ratio between two bottles.

**Inputs:** | Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa1` | `float` | g/kg | Absolute Salinity of bottle 1. | 0 or more. |
| `ct1` | `float` | °C | Conservative Temperature of bottle 1. | Any finite number. |
| `p1` | `float` | dbar | sea pressure of bottle 1. | 0 or more. |
| `sa2` | `float` | g/kg | Absolute Salinity of bottle 2. | 0 or more. |
| `ct2` | `float` | °C | Conservative Temperature of bottle 2. | Any finite number. |
| `p2` | `float` | dbar | sea pressure of bottle 2. | 0 or more. |

**Result:** `float`. Unit: dimensionless.

`stability_ratio_f32` takes and gives 32-bit numbers.

### t_freezing

**In plain words:** Tells you the temperature at which seawater starts to freeze. You need it to know if sea water is near ice.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Freezing temperature in degrees C.

**It fails when:** `sa` or `p` is not a finite number or is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

`t_freezing_f32` takes and gives 32-bit numbers.

### t_freezing_air

**In plain words:** Tells you the freezing point of seawater that holds dissolved air. Plain call: `t_freezing_air(sa, p, 1.0)` for fully air-saturated water. With fraction 0 you get `t_freezing`.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. Finite, 0 or more.
- `p`: sea pressure in dbar. Finite, 0 or more.
- `saturation_fraction`: air saturation from 0 (air-free) to 1 (saturated).

**Result:** Freezing temperature in degrees C.

**It fails when:** an input is not finite, `sa` or `p` is below 0, or `saturation_fraction` is outside 0 to 1.

`t_freezing_air_f32` takes and gives 32-bit numbers.

### t_freezing_dp

**In plain words:** The rate of change of the freezing temperature with pressure.

**Inputs:** | Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity. | 0 or more. |
| `p` | `float` | dbar | sea pressure. | 0 or more. |

**Result:** `float`. Unit: K/Pa.

`t_freezing_dp_f32` takes and gives 32-bit numbers.

### t_freezing_dsa

**In plain words:** The rate of change of the freezing temperature with Absolute Salinity.

**Inputs:** | Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity. | 0 or more. |
| `p` | `float` | dbar | sea pressure. | 0 or more. |

**Result:** `float`. Unit: K kg/g.

`t_freezing_dsa_f32` takes and gives 32-bit numbers.

### t_from_ct

**In plain words:** Changes Conservative Temperature back into the temperature that a thermometer reads at a given depth.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** In-situ temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

`t_from_ct_f32` takes and gives 32-bit numbers.

### t_from_pt0_ice

**In plain words:** The in-situ temperature of ice from its potential temperature at zero sea pressure.

**Inputs:**

- `pt0`: potential temperature at zero sea pressure in degrees C. Finite.
- `p`: sea pressure in dbar. 0 or more.

**Result:** degrees C.

**It fails when:** an input is not a finite number or is outside its limit; the error names the field.

`t_from_pt0_ice_f32` takes and gives 32-bit numbers.

### turner_angle

**In plain words:** The Turner angle between two bottles.

**Inputs:** | Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa1` | `float` | g/kg | Absolute Salinity of bottle 1. | 0 or more. |
| `ct1` | `float` | °C | Conservative Temperature of bottle 1. | Any finite number. |
| `p1` | `float` | dbar | sea pressure of bottle 1. | 0 or more. |
| `sa2` | `float` | g/kg | Absolute Salinity of bottle 2. | 0 or more. |
| `ct2` | `float` | °C | Conservative Temperature of bottle 2. | Any finite number. |
| `p2` | `float` | dbar | sea pressure of bottle 2. | 0 or more. |

**Result:** `float`. Unit: °.

`turner_angle_f32` takes and gives 32-bit numbers.

Not in this language: gibbs_propagate, gibbs_u.

### enthalpy

**In plain words:** Gives the specific enthalpy of seawater.

**Inputs:**

- `sa`: g/kg. One finite number.
- `ct`: °C. One finite number.
- `p`: dbar. One finite number.

**Result:** J/kg.

`enthalpy_f32` takes and gives 32-bit numbers.

### internal_energy

**In plain words:** Gives the specific internal energy of seawater.

**Inputs:**

- `sa`: g/kg. One finite number.
- `ct`: °C. One finite number.
- `p`: dbar. One finite number.

**Result:** J/kg.

`internal_energy_f32` takes and gives 32-bit numbers.

### kappa

**In plain words:** Gives the isentropic compressibility of seawater.

**Inputs:**

- `sa`: g/kg. One finite number.
- `ct`: °C. One finite number.
- `p`: dbar. One finite number.

**Result:** 1/Pa.

`kappa_f32` takes and gives 32-bit numbers.

### grav

**In plain words:** Gives the acceleration due to gravity at a latitude and a height.

**Inputs:**

- `lat`: degrees, from -90 to 90. One finite number.
- `z`: m (0 or below, negative downwards). One finite number.

**Result:** m/s^2.

`grav_f32` takes and gives 32-bit numbers.

### sa_freezing_from_t

**In plain words:** Gives the Absolute Salinity at which seawater freezes at a temperature and a pressure.

**Inputs:**

- `t`: °C. One finite number.
- `p`: dbar. One finite number.

**Result:** g/kg.

`sa_freezing_from_t_f32` takes and gives 32-bit numbers.

### sa_freezing_from_ct

**In plain words:** Gives the Absolute Salinity at which seawater freezes at a Conservative Temperature and a pressure.

**Inputs:**

- `ct`: °C. One finite number.
- `p`: dbar. One finite number.

**Result:** g/kg.

`sa_freezing_from_ct_f32` takes and gives 32-bit numbers.

### pressure_freezing_ct

**In plain words:** Gives the sea pressure at which seawater freezes at a salinity and a Conservative Temperature.

**Inputs:**

- `sa`: g/kg. One finite number.
- `ct`: °C. One finite number.

**Result:** dbar.

`pressure_freezing_ct_f32` takes and gives 32-bit numbers.

### turner_profile

**In plain words:** Gives the Turner angle, the density ratio and the mid pressure for each pair of neighbour levels of a profile.

**Inputs:**

- `sa`: g/kg. Numeric vector of equal length for each argument, at least 2 levels.
- `ct`: °C. Numeric vector of equal length for each argument, at least 2 levels.
- `p`: dbar. Numeric vector of equal length for each argument, at least 2 levels.

**Result:** a list with `tu` (degrees), `rsubrho` (no unit) and `p_mid` (dbar), each a numeric vector with one value less than the profile has levels.

`turner_profile_f32` takes and gives 32-bit numbers.

## Release notes

This is the first page of the R package. The ice functions, the entropy functions, `sigma2`, `sigma3`, `sigma4` and the geostrophy functions are new on it. `gibbs_propagate` and `gibbs_u` are for the C library and have no R form.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
