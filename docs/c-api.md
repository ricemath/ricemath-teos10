# ricemath-teos10, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-teos10/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-teos10/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-teos10/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-teos10/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-teos10/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-teos10/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-teos10/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-teos10/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-teos10/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-teos10/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-teos10/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-teos10/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-teos10/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-teos10/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-teos10/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-teos10/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-teos10/blob/main/cobol/README.md)

ricemath-teos10 is a library for people who work with seawater. It turns a few measurements into useful numbers. You give it the salt content, the temperature and the depth of the water. It tells you, for example, how heavy the water is, how fast sound travels in it and at what temperature it freezes. Ocean scientists, ship designers and sonar engineers need these numbers. The numbers follow TEOS-10, the international standard for seawater. Example: you measure water at a depth of 1000 m with a salinity of 35 g/kg and a temperature of 10 degrees C. The library tells you that one cubic metre of it weighs about 1031 kg.

The C library gives the functions of the Rust crate `ricemath-teos10` to C programs. It has a header file and a library. The header also works in C++.

## Install

The C library is in this repository. It is in no package registry. Build it from a checkout of the repository.

- You need a C99 compiler (`cc`) and Rust 1.85 or newer with `cargo`.
- Linux is the tested platform. The library has no state and no other dependency.
- For a microcontroller, you can build it without the Rust standard library (see Technical notes).

Build the static library and the shared library from the repository root:

```sh
cargo build --release -p ricemath-teos10-capi
```

Compile a program with the static library on Linux:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_teos10_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and set its search path when you run the program:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_teos10_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The shared library names itself as `libricemath_teos10_capi.so` on Linux and `@rpath/libricemath_teos10_capi.dylib` on macOS, so a program finds it through the search path or the rpath it was linked with, or in a standard library folder, not in the build folder.

The include line is:

```c
#include "ricemath_teos10.h"
```

The header is [`capi/include/ricemath_teos10.h`](https://github.com/ricemath/ricemath-teos10/blob/main/capi/include/ricemath_teos10.h). It is C99. It also works in C++.

## Quick start

This program turns Practical Salinity 35 into Absolute Salinity. Then it finds the density of the water at 10 °C and 1000 dbar. The text block after the program is its output.

```c
#include "ricemath_teos10.h"
#include <stdio.h>

int main(void)
{
    double sa = 0;
    double rho = 0;
    int32_t code = rm_teos10_sa_from_sp(35, 0, &sa, NULL);
    if (code != 0) {
        return 1;
    }
    code = rm_teos10_rho_t(sa, 10, 1000, &rho, NULL);
    if (code != 0) {
        return 1;
    }
    printf("sa = %.15g g/kg\n", sa);
    printf("rho = %.15g kg/m^3\n", rho);
    return 0;
}
```

```text
sa = 35.16504 g/kg
rho = 1031.43276276798 kg/m^3
```

This program gives a wrong salinity (-1). It shows how to read the error. The text block after the program is its output.

```c
#include "ricemath_teos10.h"
#include <stdio.h>

int main(void)
{
    double rho = 0;
    rm_teos10_error_detail detail;
    int32_t code = rm_teos10_rho_t(-1, 10, 1000, &rho, &detail);
    if (code != 0) {
        printf("code = %d\n", (int)code);
        printf("kind = %d (%s)\n", (int)rm_teos10_error_kind(code),
               rm_teos10_error_kind_name(code));
        printf("argument position = %d\n", (int)(code / 256 - 1));
        printf("field = %s\n", detail.field);
        printf("reason = %s\n", detail.reason);
    }
    return 0;
}
```

```text
code = 257
kind = 1 (invalid_input)
argument position = 0
field = sa
reason = must be finite and at least 0
```

The file [`capi/examples/example.c`](https://github.com/ricemath/ricemath-teos10/blob/main/capi/examples/example.c) calls more functions. Its output is:

<!-- expected output of capi/examples/example.c -->
```text
sa_from_sp: 35.16504
rho_t: 1031.43276276798
ct_from_t: 9.86901688173201
rho: 1031.43276276798
t_freezing: -2.68330617581412
n_squared: 7.53080773326336e-06
rho_t_f32: 1031.432
error: code=257 kind=1 name=invalid_input position=0 field=sa
```

## Number types

Most functions have more than the `double` form. Add an ending to the name to choose the form:

- `_f32`: `float` in, `float` out.
- `_ratio`: each real input is an `rm_ratio`, a struct `{ int64_t num; int64_t den; }`. The library rounds each ratio one time to `double`. A denominator of 0 is an error.
- `_i64`: each real input is an `int64_t`. An integer that `double` holds is taken. An integer that `double` cannot hold, such as 2^53 + 1, is an error and is never rounded. The `_i64` form is there because C changes an `int64_t` to `double` with no message, also above 2^53. An `int32_t` goes into `_i64` with no loss.

The result of `_ratio` and `_i64` is a `double`: the core functions give a rounded number, not an exact ratio, so no result is an `rm_ratio` and no result "does not fit". Other inputs, such as the derivative orders of `rm_teos10_gibbs`, keep their type.

```c
#include "ricemath_teos10.h"
#include <stdio.h>

int main(void)
{
    double out = 0;
    rm_teos10_error_detail detail;
    float out32 = 0;
    rm_ratio sa = {3516504, 100000};
    rm_ratio t = {10, 1};
    rm_ratio p = {1000, 1};
    (void)rm_teos10_rho_t_f32(35.16504f, 10.0f, 1000.0f, &out32, NULL);
    printf("f32: %.7g\n", (double)out32);
    (void)rm_teos10_rho_t_ratio(sa, t, p, &out, NULL);
    printf("ratio: %.15g\n", out);
    (void)rm_teos10_rho_t_i64(35, 10, 1000, &out, NULL);
    printf("i64: %.15g\n", out);
    int32_t code = rm_teos10_rho_t_i64(9007199254740993, 10, 1000, &out, &detail);
    printf("i64 above 2^53: code=%d field=%s\n", (int)code, detail.field);
    return 0;
}
```

```text
f32: 1031.432
ratio: 1031.43276276798
i64: 1031.30562138847
i64 above 2^53: code=257 field=sa
```

These functions have no `_ratio` and `_i64` form, because their input or output is an array or a group of results, which the form cannot carry with no allocation by the library:

- `rm_teos10_ct_first_derivatives`: the result is a group of values in an array.
- `rm_teos10_ct_first_derivatives_wrt_t`: the result is a group of values in an array.
- `rm_teos10_ct_freezing_first_derivatives`: the result is a group of values in an array.
- `rm_teos10_frazil_properties`: the result is a group of values in an array.
- `rm_teos10_frazil_properties_potential`: the result is a group of values in an array.
- `rm_teos10_melting_ice_into_seawater`: the result is a group of values in an array.
- `rm_teos10_pt_first_derivatives`: the result is a group of values in an array.
- `rm_teos10_frazil_ratios_adiabatic`: the result is a group of values.
- `rm_teos10_n_squared_profile`, `rm_teos10_turner_profile`, `rm_teos10_geo_strf_dyn_height_trapz`, `rm_teos10_geo_strf_montgomery_trapz`: the input is an array, and the list marks them with `-`.

The functions of the list `docs/number-forms.tsv` that have `-` in a column have no such form. The functions with an uncertainty (`_u`) and the profile and array functions keep their own pages below. Other languages get their forms with their own tasks.

## Functions

Each function has two forms. The name `rm_teos10_<function>` computes in `double`. The name `rm_teos10_<function>_f32` computes in `float`, also for the result.

**Pointer rules**

- Each result pointer (`out`) must not be NULL.
- The `detail` pointer may be NULL.
- A pointer that is not NULL must have the right alignment, size and lifetime. The library cannot check this.
- Output memory must not overlap another argument.
- A result is written only when the call succeeds. After a failure the result memory stays as it was.
- The library keeps no pointer after the call returns. The library has no state. You can call it from many threads at once with separate outputs.

The index lists the functions that have their own section.

| Function | C name | Result |
|---|---|---|
| [`gibbs`](#gibbs) | `rm_teos10_gibbs` | The Gibbs energy in J/kg, or the chosen rate of change |
| [`pt_from_t`](#pt_from_t) | `rm_teos10_pt_from_t` | Potential temperature in degrees C |
| [`pt0_from_t`](#pt0_from_t) | `rm_teos10_pt0_from_t` | Potential temperature at sea pressure 0, in degrees C |
| [`pot_enthalpy_from_pt`](#pot_enthalpy_from_pt) | `rm_teos10_pot_enthalpy_from_pt` | Potential enthalpy in J/kg |
| [`ct_from_pt`](#ct_from_pt) | `rm_teos10_ct_from_pt` | Conservative Temperature in degrees C |
| [`pt_from_ct`](#pt_from_ct) | `rm_teos10_pt_from_ct` | Potential temperature in degrees C |
| [`ct_from_t`](#ct_from_t) | `rm_teos10_ct_from_t` | Conservative Temperature in degrees C |
| [`t_from_ct`](#t_from_ct) | `rm_teos10_t_from_ct` | In-situ temperature in degrees C |
| [`rho_t`](#rho_t) | `rm_teos10_rho_t` | Density in kg/m^3 |
| [`specvol_t`](#specvol_t) | `rm_teos10_specvol_t` | Specific volume in m^3/kg |
| [`alpha_wrt_t`](#alpha_wrt_t) | `rm_teos10_alpha_wrt_t` | Thermal expansion coefficient in 1/K |
| [`beta_const_t`](#beta_const_t) | `rm_teos10_beta_const_t` | Haline contraction coefficient in kg/g |
| [`kappa_t`](#kappa_t) | `rm_teos10_kappa_t` | Isentropic compressibility in 1/Pa |
| [`kappa_const_t`](#kappa_const_t) | `rm_teos10_kappa_const_t` | Isothermal compressibility in 1/Pa |
| [`sound_speed_t`](#sound_speed_t) | `rm_teos10_sound_speed_t` | Sound speed in m/s |
| [`entropy_t`](#entropy_t) | `rm_teos10_entropy_t` | Specific entropy in J/(kg K) |
| [`enthalpy_t`](#enthalpy_t) | `rm_teos10_enthalpy_t` | Specific enthalpy in J/kg |
| [`internal_energy_t`](#internal_energy_t) | `rm_teos10_internal_energy_t` | Specific internal energy in J/kg |
| [`cp_t`](#cp_t) | `rm_teos10_cp_t` | Isobaric heat capacity in J/(kg K) |
| [`rho`](#rho) | `rm_teos10_rho` | Density in kg/m^3 |
| [`specvol`](#specvol) | `rm_teos10_specvol` | Specific volume in m^3/kg |
| [`alpha`](#alpha) | `rm_teos10_alpha` | Thermal expansion coefficient in 1/K |
| [`beta`](#beta) | `rm_teos10_beta` | Haline contraction coefficient in kg/g |
| [`sound_speed`](#sound_speed) | `rm_teos10_sound_speed` | Sound speed in m/s |
| [`sigma0`](#sigma0) | `rm_teos10_sigma0` | Potential density anomaly in kg/m^3 |
| [`sr_from_sp`](#sr_from_sp) | `rm_teos10_sr_from_sp` | Reference Salinity in g/kg |
| [`sp_from_sr`](#sp_from_sr) | `rm_teos10_sp_from_sr` | Practical Salinity, with no unit |
| [`sa_from_sp`](#sa_from_sp) | `rm_teos10_sa_from_sp` | Absolute Salinity in g/kg |
| [`sp_from_sa`](#sp_from_sa) | `rm_teos10_sp_from_sa` | Practical Salinity, with no unit |
| [`chem_potential_water_t`](#chem_potential_water_t) | `rm_teos10_chem_potential_water_t` | Chemical potential in J/g |
| [`chem_potential_relative_t`](#chem_potential_relative_t) | `rm_teos10_chem_potential_relative_t` | Relative chemical potential in J/g |
| [`dilution_coefficient_t`](#dilution_coefficient_t) | `rm_teos10_dilution_coefficient_t` | Dilution coefficient in J/g |
| [`gibbs_ice`](#gibbs_ice) | `rm_teos10_gibbs_ice` | The Gibbs energy of ice in J/kg, or the chosen rate of change |
| [`rho_ice`](#rho_ice) | `rm_teos10_rho_ice` | Density in kg/m^3 |
| [`t_freezing`](#t_freezing) | `rm_teos10_t_freezing` | Freezing temperature in degrees C |
| [`ct_freezing`](#ct_freezing) | `rm_teos10_ct_freezing` | Freezing Conservative Temperature in degrees C |
| [`n_squared`](#n_squared) | `rm_teos10_n_squared` | The squared buoyancy frequency in 1/s^2 |
| [`n_squared_profile`](#n_squared_profile) | `rm_teos10_n_squared_profile` | Nothing |

### `gibbs`

- **In plain words:** Gives the Gibbs energy of seawater, or one of its rates of change. You need it when you want a property that has no function of its own.
- **Call:**

  ```c
  int32_t rm_teos10_gibbs(uint32_t ns, uint32_t nt, uint32_t np, double sa, double t, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_gibbs_f32(uint32_t ns, uint32_t nt, uint32_t np, float sa, float t, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ns` | `uint32_t` | - | how many times to take the rate of change with respect to salinity, temperature and pressure. | Whole numbers; `ns + nt + np` is at most 2 |
| `nt` | `uint32_t` | - | how many times to take the rate of change with respect to salinity, temperature and pressure. | Whole numbers; `ns + nt + np` is at most 2 |
| `np` | `uint32_t` | - | how many times to take the rate of change with respect to salinity, temperature and pressure. | Whole numbers; `ns + nt + np` is at most 2 |
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `t` | `double` | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** The Gibbs energy in J/kg, or the chosen rate of change. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when `ns + nt + np` is more than 2; an input is not a finite number; `sa` or `p` is below 0; `sa` is 0 and `ns` is 1 or more; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_gibbs(0, 0, 1, 35, 10, 1000, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.000969644671046863
  ```

- **Method:** It sums the terms of the TEOS-10 Gibbs polynomial and takes the requested derivative.

### `pt_from_t`

- **In plain words:** Tells you what temperature a water parcel would have if you moved it, without heat exchange, to another pressure. You need it to compare water from different depths.
- **Call:**

  ```c
  int32_t rm_teos10_pt_from_t(double sa, double t, double p, double p_ref, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_pt_from_t_f32(float sa, float t, float p, float p_ref, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `t` | `double` | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `p_ref` | `double` | dbar | reference sea pressure in dbar. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Potential temperature in degrees C. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa` is below 0, or `p` is below 0, or `p_ref` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_pt_from_t(35, 10, 1000, 0, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  9.87938007278162
  ```

- **Method:** It keeps entropy constant and finds the temperature with a Newton search.

### `pt0_from_t`

- **In plain words:** Tells you what temperature a water parcel would have at the sea surface. You need it to compare water from different depths.
- **Call:**

  ```c
  int32_t rm_teos10_pt0_from_t(double sa, double t, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_pt0_from_t_f32(float sa, float t, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `t` | `double` | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Potential temperature at sea pressure 0, in degrees C. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_pt0_from_t(35, 10, 1000, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  9.87938007278162
  ```

- **Method:** It calls `pt_from_t` with a reference pressure of 0.

### `pot_enthalpy_from_pt`

- **In plain words:** Tells you the heat content of water at the sea surface, from its potential temperature. You need it as a step towards Conservative Temperature.
- **Call:**

  ```c
  int32_t rm_teos10_pot_enthalpy_from_pt(double sa, double pt, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_pot_enthalpy_from_pt_f32(float sa, float pt, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `pt` | `double` | degrees C | potential temperature in degrees C. | Any finite number |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Potential enthalpy in J/kg. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa` is below 0; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_pot_enthalpy_from_pt(35, 10, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  39890.1566959926
  ```

- **Method:** It evaluates the Gibbs function and its temperature derivative at pressure 0.

### `ct_from_pt`

- **In plain words:** Changes potential temperature into Conservative Temperature. Use Conservative Temperature when you track heat in the ocean.
- **Call:**

  ```c
  int32_t rm_teos10_ct_from_pt(double sa, double pt, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_ct_from_pt_f32(float sa, float pt, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `pt` | `double` | degrees C | potential temperature in degrees C. | Any finite number |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Conservative Temperature in degrees C. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa` is below 0; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_ct_from_pt(35, 10, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  9.99285475483907
  ```

- **Method:** It divides the potential enthalpy by a fixed heat capacity.

### `pt_from_ct`

- **In plain words:** Changes Conservative Temperature into potential temperature.
- **Call:**

  ```c
  int32_t rm_teos10_pt_from_ct(double sa, double ct, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_pt_from_ct_f32(float sa, float ct, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `ct` | `double` | degrees C | Conservative Temperature in degrees C. | Any finite number |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Potential temperature in degrees C. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_pt_from_ct(35, 10, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  10.0071469066455
  ```

- **Method:** It solves the `ct_from_pt` relation for the potential temperature with a Newton search.

### `ct_from_t`

- **In plain words:** Changes the temperature that you measure into Conservative Temperature.
- **Call:**

  ```c
  int32_t rm_teos10_ct_from_t(double sa, double t, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_ct_from_t_f32(float sa, float t, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `t` | `double` | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Conservative Temperature in degrees C. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_ct_from_t(35, 10, 1000, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  9.8722639559086
  ```

- **Method:** It finds the potential temperature first, then converts it.

### `t_from_ct`

- **In plain words:** Changes Conservative Temperature back into the temperature that a thermometer reads at a given depth.
- **Call:**

  ```c
  int32_t rm_teos10_t_from_ct(double sa, double ct, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_t_from_ct_f32(float sa, float ct, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `ct` | `double` | degrees C | Conservative Temperature in degrees C. | Any finite number |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** In-situ temperature in degrees C. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_t_from_ct(35, 10, 1000, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  10.1286728608939
  ```

- **Method:** It finds the potential temperature first, then moves it to the pressure `p` with a Newton search.

### `rho_t`

- **In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.
- **Call:**

  ```c
  int32_t rm_teos10_rho_t(double sa, double t, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_rho_t_f32(float sa, float t, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `t` | `double` | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Density in kg/m^3. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_rho_t(35, 10, 1000, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  1031.30562138847
  ```

- **Method:** It takes 1 divided by the first pressure derivative of the Gibbs function.

### `specvol_t`

- **In plain words:** Tells you how many cubic metres one kilogram of seawater fills. It is the inverse of density.
- **Call:**

  ```c
  int32_t rm_teos10_specvol_t(double sa, double t, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_specvol_t_f32(float sa, float t, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `t` | `double` | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Specific volume in m^3/kg. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_specvol_t(35, 10, 1000, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.000969644671046863
  ```

- **Method:** It takes the first pressure derivative of the Gibbs function.

### `alpha_wrt_t`

- **In plain words:** Tells you how much the water expands when it gets warmer.
- **Call:**

  ```c
  int32_t rm_teos10_alpha_wrt_t(double sa, double t, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_alpha_wrt_t_f32(float sa, float t, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `t` | `double` | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Thermal expansion coefficient in 1/K. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_alpha_wrt_t(35, 10, 1000, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.000183773478611831
  ```

- **Method:** It divides a mixed temperature and pressure derivative of the Gibbs function by the specific volume.

### `beta_const_t`

- **In plain words:** Tells you how much the water shrinks when you add salt.
- **Call:**

  ```c
  int32_t rm_teos10_beta_const_t(double sa, double t, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_beta_const_t_f32(float sa, float t, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `t` | `double` | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Haline contraction coefficient in kg/g. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_beta_const_t(35, 10, 1000, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.000746962358289201
  ```

- **Method:** It divides a mixed salinity and pressure derivative of the Gibbs function by the specific volume, with a minus sign.

### `kappa_t`

- **In plain words:** Tells you how much the water shrinks when you squeeze it fast, so that no heat flows in or out.
- **Call:**

  ```c
  int32_t rm_teos10_kappa_t(double sa, double t, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_kappa_t_f32(float sa, float t, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `t` | `double` | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Isentropic compressibility in 1/Pa. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_kappa_t(35, 10, 1000, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  4.27562332631837e-10
  ```

- **Method:** It combines three second derivatives of the Gibbs function.

### `kappa_const_t`

- **In plain words:** Tells you how much the water shrinks when you squeeze it at a constant temperature.
- **Call:**

  ```c
  int32_t rm_teos10_kappa_const_t(double sa, double t, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_kappa_const_t_f32(float sa, float t, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `t` | `double` | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Isothermal compressibility in 1/Pa. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_kappa_const_t(35, 10, 1000, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  4.29901242871439e-10
  ```

- **Method:** It divides the second pressure derivative of the Gibbs function by the specific volume, with a minus sign.

### `sound_speed_t`

- **In plain words:** Tells you how fast sound travels in the water. You need it for sonar and for acoustic work.
- **Call:**

  ```c
  int32_t rm_teos10_sound_speed_t(double sa, double t, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_sound_speed_t_f32(float sa, float t, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `t` | `double` | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Sound speed in m/s. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_sound_speed_t(35, 10, 1000, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  1505.93625391185
  ```

- **Method:** It combines the specific volume with three second derivatives of the Gibbs function.

### `entropy_t`

- **In plain words:** Tells you the entropy of the water. Entropy is a measure of the heat that the water cannot turn into work.
- **Call:**

  ```c
  int32_t rm_teos10_entropy_t(double sa, double t, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_entropy_t_f32(float sa, float t, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `t` | `double` | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Specific entropy in J/(kg K). The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_entropy_t(35, 10, 1000, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  141.765747745325
  ```

- **Method:** It takes the negative temperature derivative of the Gibbs function.

### `enthalpy_t`

- **In plain words:** Tells you the heat content of the water at its pressure.
- **Call:**

  ```c
  int32_t rm_teos10_enthalpy_t(double sa, double t, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_enthalpy_t_f32(float sa, float t, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `t` | `double` | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Specific enthalpy in J/kg. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_enthalpy_t(35, 10, 1000, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  49126.1660841525
  ```

- **Method:** It subtracts the absolute temperature times the temperature derivative from the Gibbs function.

### `internal_energy_t`

- **In plain words:** Tells you the energy that is stored inside the water, without the work of the pressure.
- **Call:**

  ```c
  int32_t rm_teos10_internal_energy_t(double sa, double t, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_internal_energy_t_f32(float sa, float t, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `t` | `double` | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Specific internal energy in J/kg. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_internal_energy_t(35, 10, 1000, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  39331.4701273901
  ```

- **Method:** It subtracts the pressure term from the specific enthalpy.

### `cp_t`

- **In plain words:** Tells you how much heat 1 kg of water takes in to warm up by 1 degree at a constant pressure.
- **Call:**

  ```c
  int32_t rm_teos10_cp_t(double sa, double t, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_cp_t_f32(float sa, float t, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `t` | `double` | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Isobaric heat capacity in J/(kg K). The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_cp_t(35, 10, 1000, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  3964.43496614991
  ```

- **Method:** It multiplies the second temperature derivative of the Gibbs function by the absolute temperature, with a minus sign.

### `rho`

- **In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.
- **Call:**

  ```c
  int32_t rm_teos10_rho(double sa, double ct, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_rho_f32(float sa, float ct, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `ct` | `double` | degrees C | Conservative Temperature in degrees C. | Any finite number |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Density in kg/m^3. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_rho(35, 10, 1000, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  1031.28115624531
  ```

- **Method:** It converts to in-situ temperature, then takes 1 divided by the first pressure derivative of the Gibbs function.

### `specvol`

- **In plain words:** Tells you how many cubic metres one kilogram of seawater fills.
- **Call:**

  ```c
  int32_t rm_teos10_specvol(double sa, double ct, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_specvol_f32(float sa, float ct, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `ct` | `double` | degrees C | Conservative Temperature in degrees C. | Any finite number |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Specific volume in m^3/kg. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_specvol(35, 10, 1000, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.000969667673984076
  ```

- **Method:** It converts to in-situ temperature, then takes the first pressure derivative of the Gibbs function.

### `alpha`

- **In plain words:** Tells you how much the water expands when its Conservative Temperature rises.
- **Call:**

  ```c
  int32_t rm_teos10_alpha(double sa, double ct, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_alpha_f32(float sa, float ct, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `ct` | `double` | degrees C | Conservative Temperature in degrees C. | Any finite number |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Thermal expansion coefficient in 1/K. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_alpha(35, 10, 1000, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.000186309805585787
  ```

- **Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### `beta`

- **In plain words:** Tells you how much the water shrinks when you add salt and keep Conservative Temperature constant.
- **Call:**

  ```c
  int32_t rm_teos10_beta(double sa, double ct, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_beta_f32(float sa, float ct, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, more than 0 |
| `ct` | `double` | degrees C | Conservative Temperature in degrees C. | Any finite number |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Haline contraction coefficient in kg/g. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa` is 0 or below, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_beta(35, 10, 1000, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.000743029888711199
  ```

- **Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### `sound_speed`

- **In plain words:** Tells you how fast sound travels in the water.
- **Call:**

  ```c
  int32_t rm_teos10_sound_speed(double sa, double ct, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_sound_speed_f32(float sa, float ct, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `ct` | `double` | degrees C | Conservative Temperature in degrees C. | Any finite number |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Sound speed in m/s. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_sound_speed(35, 10, 1000, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  1506.39970333089
  ```

- **Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### `sigma0`

- **In plain words:** Tells you the density that the water would have at the surface, minus 1000 kg/m^3. Oceanographers use it to see which water floats on which.
- **Call:**

  ```c
  int32_t rm_teos10_sigma0(double sa, double ct, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_sigma0_f32(float sa, float ct, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `ct` | `double` | degrees C | Conservative Temperature in degrees C. | Any finite number |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Potential density anomaly in kg/m^3. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, or `sa` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_sigma0(35, 10, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  26.824640926365
  ```

- **Method:** It calls `rho` at pressure 0 and subtracts 1000.

### `sr_from_sp`

- **In plain words:** Changes the salinity that an instrument reports into Reference Salinity, a value in g/kg.
- **Call:**

  ```c
  int32_t rm_teos10_sr_from_sp(double sp, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_sr_from_sp_f32(float sp, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sp` | `double` | none | Practical Salinity. It has no unit. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Reference Salinity in g/kg. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when `sp` is not a finite number or is below 0; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_sr_from_sp(35, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  35.16504
  ```

- **Method:** It multiplies Practical Salinity by a fixed factor.

### `sp_from_sr`

- **In plain words:** Changes Reference Salinity back into the salinity that an instrument reports.
- **Call:**

  ```c
  int32_t rm_teos10_sp_from_sr(double sr, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_sp_from_sr_f32(float sr, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sr` | `double` | g/kg | Reference Salinity in g/kg. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Practical Salinity, with no unit. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when `sr` is not a finite number or is below 0; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_sp_from_sr(35.16504, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  35
  ```

- **Method:** It divides Reference Salinity by a fixed factor.

### `sa_from_sp`

- **In plain words:** Changes the salinity that an instrument reports into Absolute Salinity, when you know the local anomaly. Most other functions of this library need Absolute Salinity.
- **Call:**

  ```c
  int32_t rm_teos10_sa_from_sp(double sp, double delta_sa, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_sa_from_sp_f32(float sp, float delta_sa, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sp` | `double` | none | Practical Salinity. It has no unit. | Any finite number, 0 or more |
| `delta_sa` | `double` | g/kg | the Absolute Salinity Anomaly in g/kg. You supply it. | Any finite number |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Absolute Salinity in g/kg. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when `sp` is not a finite number or is below 0; `delta_sa` is not a finite number; the result is below 0; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_sa_from_sp(35, 0, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  35.16504
  ```

- **Method:** It multiplies Practical Salinity by a fixed factor and adds the anomaly.

### `sp_from_sa`

- **In plain words:** Changes Absolute Salinity into the salinity that an instrument reports, when you know the local anomaly.
- **Call:**

  ```c
  int32_t rm_teos10_sp_from_sa(double sa, double delta_sa, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_sp_from_sa_f32(float sa, float delta_sa, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `delta_sa` | `double` | g/kg | the Absolute Salinity Anomaly in g/kg. You supply it. | Any finite number |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Practical Salinity, with no unit. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when `sa` is not a finite number or is below 0; `delta_sa` is not a finite number; `sa - delta_sa` is below 0; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_sp_from_sa(35, 0, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  34.8357345818461
  ```

- **Method:** It subtracts the anomaly and divides by a fixed factor.

### `chem_potential_water_t`

- **In plain words:** Tells you the chemical potential of the water itself in seawater.
- **Call:**

  ```c
  int32_t rm_teos10_chem_potential_water_t(double sa, double t, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_chem_potential_water_t_f32(float sa, float t, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `t` | `double` | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Chemical potential in J/g. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_chem_potential_water_t(35, 10, 1000, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  6.87247104517477
  ```

- **Method:** It combines the Gibbs function with its salinity derivative.

### `chem_potential_relative_t`

- **In plain words:** Tells you the chemical potential of the salt relative to the water.
- **Call:**

  ```c
  int32_t rm_teos10_chem_potential_relative_t(double sa, double t, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_chem_potential_relative_t_f32(float sa, float t, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, more than 0 |
| `t` | `double` | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Relative chemical potential in J/g. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa` is 0 or below, or `p` is below 0; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_chem_potential_relative_t(35, 10, 1000, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  60.3635304254035
  ```

- **Method:** It takes the salinity derivative of the Gibbs function.

### `dilution_coefficient_t`

- **In plain words:** Tells you how the chemical potential of the water changes when you add salt.
- **Call:**

  ```c
  int32_t rm_teos10_dilution_coefficient_t(double sa, double t, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_dilution_coefficient_t_f32(float sa, float t, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, more than 0 |
| `t` | `double` | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Dilution coefficient in J/g. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa` is 0 or below, or `p` is below 0; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_dilution_coefficient_t(35, 10, 1000, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  73.7187554889864
  ```

- **Method:** It combines the second salinity derivative of the Gibbs function with the salinity.

### `gibbs_ice`

- **In plain words:** Gives the Gibbs energy of ice, or one of its rates of change. You need it for a property of ice that has no function of its own.
- **Call:**

  ```c
  int32_t rm_teos10_gibbs_ice(uint32_t nt, uint32_t np, double t, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_gibbs_ice_f32(uint32_t nt, uint32_t np, float t, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nt` | `uint32_t` | - | how many times to take the rate of change with respect to temperature and pressure. | Whole numbers; `nt + np` is at most 2 |
| `np` | `uint32_t` | - | how many times to take the rate of change with respect to temperature and pressure. | Whole numbers; `nt + np` is at most 2 |
| `t` | `double` | degrees C | ice temperature in degrees C (ITS-90). | Any finite number |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** The Gibbs energy of ice in J/kg, or the chosen rate of change. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when `nt + np` is more than 2; `t` is not a finite number; `p` is not finite or is below 0; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_gibbs_ice(0, 1, -5, 100, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  0.0010898512408627
  ```

- **Method:** It evaluates the IAPWS-06 Gibbs polynomial of ice Ih and its derivatives.

### `rho_ice`

- **In plain words:** Tells you the density of ice. You need it to know how much ice floats above the water.
- **Call:**

  ```c
  int32_t rm_teos10_rho_ice(double t, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_rho_ice_f32(float t, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `double` | degrees C | ice temperature in degrees C (ITS-90). | Any finite number |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Density in kg/m^3. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when `t` is not a finite number; `p` is not finite or is below 0; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_rho_ice(-5, 100, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  917.556417340431
  ```

- **Method:** It takes 1 divided by the first pressure derivative of the Gibbs function of ice.

### `t_freezing`

- **In plain words:** Tells you the temperature at which seawater starts to freeze. You need it to know if sea water is near ice.
- **Call:**

  ```c
  int32_t rm_teos10_t_freezing(double sa, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_t_freezing_f32(float sa, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Freezing temperature in degrees C. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when `sa` or `p` is not a finite number or is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_t_freezing(35, 1000, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  -2.67387452185731
  ```

- **Method:** It finds the temperature at which the water and the ice have the same chemical potential, with a Newton search.

### `ct_freezing`

- **In plain words:** Tells you the freezing point of seawater as a Conservative Temperature.
- **Call:**

  ```c
  int32_t rm_teos10_ct_freezing(double sa, double p, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_ct_freezing_f32(float sa, float p, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `double` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more |
| `p` | `double` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Freezing Conservative Temperature in degrees C. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when `sa` or `p` is not a finite number or is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_ct_freezing(35, 1000, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  -2.69099996992844
  ```

- **Method:** It finds the freezing temperature, then converts it to Conservative Temperature.

### `n_squared`

- **In plain words:** Tells you how stable the layering of the water is between two measurements. A positive number means stable layers.
- **Call:**

  ```c
  int32_t rm_teos10_n_squared(double sa1, double ct1, double p1, double sa2, double ct2, double p2, double grav, double *out, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_n_squared_f32(float sa1, float ct1, float p1, float sa2, float ct2, float p2, float grav, float *out, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa1` | `double` | g/kg at the upper and the lower point | Absolute Salinity in g/kg at the upper and the lower point. | Finite numbers, more than 0 |
| `ct1` | `double` | degrees C at the two points | Conservative Temperature in degrees C at the two points. | Finite numbers |
| `p1` | `double` | dbar at the two points | sea pressure in dbar at the two points. | `p1` is 0 or more, and `p2` is more than `p1` |
| `sa2` | `double` | g/kg at the upper and the lower point | Absolute Salinity in g/kg at the upper and the lower point. | Finite numbers, more than 0 |
| `ct2` | `double` | degrees C at the two points | Conservative Temperature in degrees C at the two points. | Finite numbers |
| `p2` | `double` | dbar at the two points | sea pressure in dbar at the two points. | `p1` is 0 or more, and `p2` is more than `p1` |
| `grav` | `double` | m/s^2 | gravity in m/s^2. | A finite number, more than 0 |
| `out` | `double *` | see Result | Address of the result. It is written only when the call succeeds. | Not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** The squared buoyancy frequency in 1/s^2. The call returns a status code: 0 is success. The result goes to `*out`. When the call fails, `*out` stays as it was.

- **Errors:** The call fails when an input is not a finite number, `sa1` or `sa2` is 0 or below, `p1` is below 0, `p2` is not more than `p1`, or `grav` is 0 or below; the internal search for a temperature does not settle; or the result is too large for the number type. The code is `invalid_input` (1) for a wrong input and `no_value` (2) when the result is not a finite number. Correct the input that breaks a limit in the table. If `out` is NULL, the code is `null_pointer` (4).

- **Example:** The call, then the text that it prints:

  ```c
  double out;
  int32_t code = rm_teos10_n_squared(35, 10, 0, 35, 5, 1000, 9.81, &out, NULL);
  if (code == 0) {
      printf("%.15g\n", out);
  }
  ```

  ```text
  7.50948100490779e-06
  ```

- **Method:** It averages `alpha`, `beta` and density at the midpoint and multiplies by the changes of salinity and temperature.

### `n_squared_profile`

- **In plain words:** Gives the stability for a whole column of measurements in one call. You need it for a full profile from a ship or a float.
- **Call:**

  ```c
  int32_t rm_teos10_n_squared_profile(const double *sa, const double *ct, const double *p, size_t n, double grav, double *n2, double *p_mid, rm_teos10_error_detail *detail);
  ```

  The single precision twin uses `float` for every number:

  ```c
  int32_t rm_teos10_n_squared_profile_f32(const float *sa, const float *ct, const float *p, size_t n, float grav, float *n2, float *p_mid, rm_teos10_error_detail *detail);
  ```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | `const double *` | g/kg | Absolute Salinity of each point. | `n` finite numbers, more than 0 |
| `ct` | `const double *` | degrees C | Conservative Temperature of each point. | `n` finite numbers |
| `p` | `const double *` | dbar | Sea pressure of each point. | `n` numbers in increasing order, the first 0 or more |
| `n` | `size_t` | none | Number of points. | At least 2 |
| `grav` | `double` | m/s^2 | Gravity. | A finite number, more than 0 |
| `n2` | `double *` | 1/s^2 | Output: the stability of each pair of points. | Room for `n - 1` values; not NULL |
| `p_mid` | `double *` | dbar | Output: the middle pressure of each pair. | Room for `n - 1` values; not NULL |
| `detail` | `rm_teos10_error_detail *` | none | Place for the error detail. | May be NULL |

- **Result:** Nothing. It writes the stability of each pair into `n2` and the middle pressure into `p_mid`. The call returns a status code: 0 is success. The pairs that were done stay written. The arrays `n2` and `p_mid` hold `n - 1` values each.

- **Errors:** The call fails when a list is too short or the lists have different lengths; or one pair fails like `n_squared`. The pairs before the failure stay written. The code is `invalid_input` (1) with the kind alone: the detail names the field of the pair (`sa1`, `ct1`, `p1`, `sa2`, `ct2`, `p2` or `grav`). Correct the lists or `grav`. If `sa`, `ct`, `p`, `n2` or `p_mid` is NULL, the code is `null_pointer` (4), even when `n` is less than 2.

- **Example:** The call, then the text that it prints:

  ```c
  double sa[3] = {35, 35, 35};
  double ct[3] = {10, 8, 5};
  double p[3] = {0, 500, 1000};
  double n2[2];
  double p_mid[2];
  int32_t code = rm_teos10_n_squared_profile(sa, ct, p, 3, 9.81, n2, p_mid, NULL);
  if (code == 0) {
      printf("%.15g %.15g\n", n2[0], n2[1]);
      printf("%.15g %.15g\n", p_mid[0], p_mid[1]);
  }
  ```

  ```text
  6.38659520400104e-06 8.74658271379034e-06
  250 750
  ```

- **Method:** It calls `n_squared` for each pair of neighbouring points.

**More functions in the header**

The table lists the original thermodynamic functions by Rust module. Names omit the
`rm_teos10_` prefix and optional `_f32` suffix; scalar arguments omit `out, detail`.
`sa`, `sr`, and `delta_sa` are in g/kg; `sp` is dimensionless Practical Salinity.
`t` is in-situ temperature, `ct` Conservative Temperature, and `pt` potential
temperature at zero sea pressure, all in degrees C (ITS-90). `p` and `p_ref` are
sea pressures in dbar (absolute pressure minus 10.1325 dbar). Derivatives with
respect to pressure use Pa. `grav` is caller-supplied gravity in m/s².

| Module | Function | Arguments | Result unit |
|---|---|---|---|
| salinity | `sr_from_sp` | `sp` | g/kg |
| salinity | `sp_from_sr` | `sr` | dimensionless |
| salinity | `sa_from_sp` | `sp, delta_sa` | g/kg |
| salinity | `sp_from_sa` | `sa, delta_sa` | dimensionless |
| potential | `pt_from_t` | `sa, t, p, p_ref` | °C at `p_ref` |
| potential | `pt0_from_t` | `sa, t, p` | °C at 0 dbar |
| density | `rho_t` | `sa, t, p` | kg/m³ |
| density | `specvol_t` | `sa, t, p` | m³/kg |
| density | `alpha_wrt_t` | `sa, t, p` | 1/K |
| density | `beta_const_t` | `sa, t, p` | kg/g |
| density | `kappa_t` | `sa, t, p` | 1/Pa (isentropic) |
| density | `kappa_const_t` | `sa, t, p` | 1/Pa (isothermal) |
| density | `sound_speed_t` | `sa, t, p` | m/s |
| gibbs | `gibbs` | `ns, nt, np, sa, t, p` | J/kg / ((g/kg)^ns K^nt Pa^np) |
| conservative | `pot_enthalpy_from_pt` | `sa, pt` | J/kg |
| conservative | `ct_from_pt` | `sa, pt` | °C |
| conservative | `pt_from_ct` | `sa, ct` | °C |
| conservative | `ct_from_t` | `sa, t, p` | °C |
| conservative | `t_from_ct` | `sa, ct, p` | °C |
| ct_props | `rho` | `sa, ct, p` | kg/m³ |
| ct_props | `specvol` | `sa, ct, p` | m³/kg |
| ct_props | `alpha` | `sa, ct, p` | 1/K (with respect to CT) |
| ct_props | `beta` | `sa, ct, p` | kg/g (at fixed CT) |
| ct_props | `sound_speed` | `sa, ct, p` | m/s |
| ct_props | `sigma0` | `sa, ct` | kg/m³ (density at 0 dbar minus 1000) |
| energy | `entropy_t` | `sa, t, p` | J/(kg K) |
| energy | `enthalpy_t` | `sa, t, p` | J/kg |
| energy | `internal_energy_t` | `sa, t, p` | J/kg |
| energy | `cp_t` | `sa, t, p` | J/(kg K) |
| chemical | `chem_potential_water_t` | `sa, t, p` | J/g |
| chemical | `chem_potential_relative_t` | `sa, t, p` | J/g |
| chemical | `dilution_coefficient_t` | `sa, t, p` | J/g |
| freezing | `t_freezing` | `sa, p` | °C (air-free) |
| freezing | `ct_freezing` | `sa, p` | °C (air-free CT) |
| ice | `rho_ice` | `t, p` | kg/m³ |
| ice | `entropy_ice` | `t, p` | J/(kg K) |
| ice | `enthalpy_ice` | `t, p` | J/kg |
| ice | `internal_energy_ice` | `t, p` | J/kg |
| ice | `cp_ice` | `t, p` | J/(kg K) |
| ice | `specvol_ice` | `t, p` | m³/kg |
| ice | `alpha_wrt_t_ice` | `t, p` | 1/K |
| ice | `kappa_t_ice` | `t, p` | 1/Pa (isothermal) |
| ice | `pt0_from_t_ice` | `t, p` | °C at 0 dbar |
| ice | `kappa_ice` | `t, p` | 1/Pa (isentropic) |
| ice | `sound_speed_ice` | `t, p` | m/s |
| ice | `adiabatic_lapse_rate_ice` | `t, p` | K/Pa |
| ice | `pressure_coefficient_ice` | `t, p` | Pa/K |
| ice | `helmholtz_energy_ice` | `t, p` | J/kg |
| ice | `chem_potential_water_ice` | `t, p` | J/kg |
| ice | `pt_from_t_ice` | `t, p, p_ref` | °C at `p_ref` |
| ice | `t_from_pt0_ice` | `pt0, p` | °C |
| ice | `gibbs_ice` | `nt, np, t, p` | J/kg / (K^nt Pa^np) |
| stability | `n_squared` | `sa1, ct1, p1, sa2, ct2, p2, grav` | 1/s² |
| stability | `n_squared_profile` | `sa, ct, p, n, grav, n2, p_mid, detail` | `n2`: 1/s²; `p_mid`: dbar |

Additional conservative functions use the same status, output and detail conventions:

| Function | Arguments | Result |
|---|---|---|
| `entropy_from_pt` | `sa, pt` | J/(kg K) |
| `pt_from_entropy` | `sa, entropy` | °C |
| `entropy_from_ct` | `sa, ct` | J/(kg K) |
| `ct_from_entropy` | `sa, entropy` | °C |
| `ct_from_enthalpy` | `sa, h, p` | °C; `h` in J/kg |
| `ct_first_derivatives` | `sa, pt` | `[CT_SA, CT_pt]`, per g/kg and K |
| `ct_first_derivatives_wrt_t` | `sa, t, p` | `[CT_SA, CT_t, CT_p]`, per g/kg, K and Pa |
| `pt_first_derivatives` | `sa, ct` | `[pt_SA, pt_CT]`, per g/kg and K |

The three derivative calls take `out` pointing to two or three consecutive values
in the listed order, with the same scalar type as the inputs. The entire result
is written only on success; on failure all output elements stay unchanged.
The buffer must be aligned, writable, and disjoint from `detail`.

For Gibbs derivatives, total order is at most two; all zero orders give Gibbs
energy. Input validity and physical ranges are those of the Rust functions.

`n_squared_profile` takes three input pointers (`sa`, `ct`, `p`) to `n` values,
where `n` is `size_t`, and two output pointers (`n2`, `p_mid`) to `n - 1` values.
Supply at least two bottles, in increasing pressure order. Temperatures are CT.
Each output pair is the two-bottle result and the arithmetic midpoint pressure.
If pair `i` fails, pairs before `i` remain written and subsequent pairs are
untouched. Pair errors encode the kind alone; the detail names the core pair
field (`sa1`, `ct1`, `p1`, `sa2`, `ct2`, `p2`, or `grav`).

All input and output array pointers must be non-null, even for `n < 2`; for
`n < 2` no array memory is accessed. Non-null pointers must have the correct
alignment, accessible length, and lifetime for the call. Output buffers must
not overlap another argument. The library checks null pointers, but cannot
check lengths, alignment, lifetime or overlap. Scalar `out` is written only on
success and stays unchanged on failure. Required null pointers return a
`null_pointer` code before input validation; `detail` is optional.

The header also lists CT properties `sigma1` through `sigma4`, `enthalpy`,
`internal_energy`, `kappa`, `alpha_on_beta`, `specvol_anom_standard`,
`dynamic_enthalpy`, `sa_from_rho`, and `ct_maxdensity`.
Freezing additions are `t_freezing_dsa`, `t_freezing_dp`, `latentheat_melting`,
`sa_freezing_from_t`, `melting_ice_sa_ct_ratio`, `melting_ice_equilibrium_sa_ct_ratio`,
`melting_ice_into_seawater`, `ct_freezing_first_derivatives`, `sa_freezing_from_ct`,
`pressure_freezing_ct`, and `pot_enthalpy_ice_freezing`.
Both precisions use Rust argument order and units. The two array results are
`[sa_f, ct_f]` and `[CT_SA, CT_p]` respectively, written entirely on success.

Stability adds `turner_angle` (degrees), `stability_ratio` (dimensionless),
`grav(lat, z)` (m/s²), and `turner_profile(sa, ct, p, n, tu, rsubrho, p_mid, detail)`.
The Turner profile outputs are angle, ratio, and midpoint pressure (dbar), each
with `n - 1` elements. Pointer rules and partial writes follow `n_squared_profile`.
All calls have an `_f32` twin and the existing status and detail conventions.

## Errors

Every thermodynamic call returns `int32_t`: zero is success. An error with a
known C argument position is `kind + 256 * (position + 1)`, where positions are
zero-based and include derivative orders and output pointers. An error without
a C position gives the kind alone. The core field `order` for invalid Gibbs
orders is not a C argument, so it gives kind 1 alone.

| Kind | Name | Meaning |
|---|---|---|
| 0 | `ok` | Success |
| 1 | `invalid_input` | Core input validation failed |
| 2 | `no_value` | Core cannot produce a finite or defined value |
| 3 | `no_convergence` | Core iteration did not converge |
| 4 | `null_pointer` | A required pointer is null |
| 5 | `panic` | A Rust panic was caught at the boundary |
| 6 | `unknown_error` | A core error variant unknown to this layer |

`rm_teos10_error_kind(code)` returns the low byte (`code & 255`).
`rm_teos10_error_kind_name(code)` returns its static NUL-terminated name, or
`"unknown"` for an unrecognized kind. For a code with a position, decode it as
`code / 256 - 1`; for a kind alone that expression gives -1.
`rm_teos10_version()` returns the core version as a static NUL-terminated string.
These three helper functions have no `detail` argument. Do not free their strings.

Pass `NULL` to omit details, or a pointer to one writable, aligned
`rm_teos10_error_detail`. Its size is 208 bytes on every supported target:

| Member | C type | Byte offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`code` repeats the return code. The `set` bits say which numeric details are
valid: `RM_TEOS10_DETAIL_EXPECTED` (1), `RM_TEOS10_DETAIL_FOUND` (2),
`RM_TEOS10_DETAIL_INDEX` (4), `RM_TEOS10_DETAIL_EXPECTED_VALUE` (8), and
`RM_TEOS10_DETAIL_FOUND_VALUE` (16). No present error of this crate sets a bit;
these numeric fields are zero and do not describe a bound or index.

`field` is the core field name, whereas the code identifies the C argument
position. For example, `gibbs` may report field `order` without a position.
`reason` contains the core error text; boundary errors supply boundary text.
`t_from_pt0_ice` reports invalid `pt0` with core field `t`; because that name
is absent from the C argument list, its invalid-input code is 1 without a position.

Both arrays contain NUL-terminated UTF-8, empty when no text applies, truncated
at a character boundary if needed. The whole struct is written once on every
outcome and is all zero on success. Use one struct for each call in progress;
it must not overlap another argument. The library retains no detail pointer.

## Number types

- `rm_teos10_<function>` uses `double` (f64). `rm_teos10_<function>_f32` uses `float` (f32).
- The arguments have the order of the Rust function. For `gibbs` and `gibbs_ice`, the derivative orders come first as `uint32_t`.
- A scalar call then takes `out`, a pointer to one result. A call that can fail takes `detail` last.
- `size_t` is the type of the array length `n` in the profile functions.
- Salinity `sa` and `delta_sa` are in g/kg. Practical Salinity `sp` has no unit. Temperatures are in degrees C (ITS-90). Sea pressure `p` is in dbar. Gravity is in m/s².

## Accuracy

- The C functions give the same bits as the Rust functions.
- The Rust functions were compared with high-precision values of the TEOS-10 Gibbs function and with the `gsw` Python package.
- The [validation report](https://github.com/ricemath/ricemath-teos10/blob/main/docs/validation-report.json) lists 37 functions. It gives the largest error of each one in units of `eps × scale`. `eps` is the smallest relative step of the number type. `scale` is the size of the reference value.
- The largest error in the report is 2.553 for `f64` (function `internal_energy_t`) and 1.98 for `f32` (function `rho`).

## Prebuilt archives

Prebuilt archives are on the [releases page](https://github.com/ricemath/ricemath-teos10/releases).
Each archive has every public header, the shared library, the static library and the licence files. The headers are `ricemath_teos10.h`, `ricemath_teos10_uncertain.h`, `ricemath_teos10_bulk.h`, `ricemath_teos10_measured.h` and `ricemath_teos10_propagate.h`; they are the files of `capi/include/`.

The archive name is `ricemath-teos10-capi-<version>-<target>.tar.gz`. On Windows it is `ricemath-teos10-capi-<version>-<target>.zip`.
The archives for a fixed processor level add the level: `ricemath-teos10-capi-<version>-<target>-<level>`.

| Archive | Target | Processor | Use |
| --- | --- | --- | --- |
| `ricemath-teos10-capi-<version>-<target>` (normal, recommended) | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-apple-darwin`, `aarch64-apple-darwin`, `x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc` | baseline of the target | Use this archive unless you have a reason to use another. |
| `ricemath-teos10-capi-<version>-<target>-x86-64-v3` | `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc` | x86-64-v3 (avx2, bmi2, f16c, fma, lzcnt, movbe) | Optional build for a fixed processor level. |
| `ricemath-teos10-capi-<version>-<target>-x86-64-v4` | `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc` | x86-64-v4 (also avx512f, avx512bw, avx512cd, avx512dq, avx512vl) | Optional build for a fixed processor level. |

The level archives are built with `-C target-feature=-fma`, so no fused multiply-add changes a result bit. Each archive is replayed against the baseline results before it is packed. A level that the build machine cannot run is built and not run; the release text says so.

To see the level of a processor on Linux, run `/lib64/ld-linux-x86-64.so.2 --help`. The list at the end shows `x86-64-v3 (supported, searched)` or `x86-64-v4 (supported, searched)` for each level the processor has.

A program stops on a processor below the level of its archive. Use the normal archive when you do not know the processor.

Each release also has the file `SHA256SUMS.txt`. Download it with the archives. Then run this command in the same folder:

```sh
sha256sum -c SHA256SUMS.txt
```


## Freezing with dissolved air

### t_freezing_air

Plain call: `rm_teos10_t_freezing_air(sa, p, 1.0, &out, &detail)`.

**In plain words:** Tells you the freezing point of seawater that holds dissolved air. Plain call: `t_freezing_air(sa, p, 1.0)` for fully air-saturated water. With fraction 0 you get `t_freezing`.

`sa` is Absolute Salinity in g/kg and `p` is sea pressure in dbar. Both must be finite and nonnegative. The third input is a finite saturation fraction from 0 to 1. The result is in degrees C.

The air lowering is a linear approximation through 2.4 mK at zero salinity and 1.9 mK at 35.16504 g/kg. It has no pressure term. Fraction 0 preserves the air-free result.

A nonzero status reports invalid input, no value, or failed convergence. The error detail names the rejected input; output is unchanged on error.

Options: pass any fraction from 0 to 1. `t_freezing_air_f32` computes in single precision.

| Function | C export |
|---|---|
| `t_freezing_air` | `rm_teos10_t_freezing_air` |
| `t_freezing_air_f32` | `rm_teos10_t_freezing_air_f32` |

```c
double out;
rm_teos10_error_detail detail;
int32_t code = rm_teos10_t_freezing_air(35.16504, 0.0, 1.0, &out, &detail);
if (code == 0) printf("%.12f\n", out);
```

```text
-1.921014315441
```

### ct_freezing_air

Plain call: `rm_teos10_ct_freezing_air(sa, p, 1.0, &out, &detail)`.

**In plain words:** The same freezing point as a Conservative Temperature. Plain call: `ct_freezing_air(sa, p, 1.0)`.

`sa` is Absolute Salinity in g/kg and `p` is sea pressure in dbar. Both must be finite and nonnegative. The third input is a finite saturation fraction from 0 to 1. The result is in degrees C.

The air lowering is a linear approximation through 2.4 mK at zero salinity and 1.9 mK at 35.16504 g/kg. It has no pressure term. Fraction 0 preserves the air-free result.

A nonzero status reports invalid input, no value, or failed convergence. The error detail names the rejected input; output is unchanged on error.

Options: pass any fraction from 0 to 1. `ct_freezing_air_f32` computes in single precision.

| Function | C export |
|---|---|
| `ct_freezing_air` | `rm_teos10_ct_freezing_air` |
| `ct_freezing_air_f32` | `rm_teos10_ct_freezing_air_f32` |

```c
double out;
rm_teos10_error_detail detail;
int32_t code = rm_teos10_ct_freezing_air(35.16504, 0.0, 1.0, &out, &detail);
if (code == 0) printf("%.12f\n", out);
```

```text
-1.918431173806
```

## Bulk calls

`rm_teos10_bulk_call` runs one function of the bulk table for all rows of a column in one call, with a status code for each
row (a bad row has NaN and a status that is not 0; each row has the bits of the plain call). Find the id with
`rm_teos10_bulk_function_id`. See the [bulk guide](https://github.com/ricemath/ricemath-teos10/blob/main/docs/guide/bulk-data.md)
(`docs/guide/bulk-data.md`) and the [speed measurements](https://github.com/ricemath/ricemath-teos10/blob/main/docs/benchmarks.md).

`rm_teos10_bulk_call_stats` is a second bulk function that also fills a statistics structure
(`rm_teos10_bulk_stats`, in `ricemath_teos10_bulk.h`). Its first field is its own size: set it to
`rm_teos10_bulk_stats_size()`. NULL means no statistics, and then the result bits are those of
`rm_teos10_bulk_call`. The structure has a summary (count, failed rows, mean, smallest and largest
value with their row), counts below and above limits, a histogram and a summary for each group;
`first_row` keeps the row numbers over chunks. `outputs` and `status` can be NULL when only
statistics are wanted. `rm_teos10_bulk_stats_merge` joins two structures (error 10 for a size that
is too small or unknown, 11 when the parts differ). The statistics describe the results of the
formula, not the uncertainty of the inputs; a failed row is counted and left out; a percentile from
a histogram is a range between two bin edges. Sources: see the Rust rustdoc `# References` part of
`call_batch_stats`.

## Release notes

The C library has no release of its own. The newest entries are first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-teos10/blob/main/CHANGELOG.md).

- **Unreleased:** No change after the last release.
- **Rust crate 0.1.1 (2026-12-08):** The 38 functions are the same as in 0.1.0.
- **Rust crate 0.1.0 (2026-12-08):** The library has 38 seawater functions for `f32` and `f64`. It allocates no memory.
- **Repository:** The C library is a static library and a shared library with a header file. It has all 38 functions for `f32` and `f64`. You build it from a checkout.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-teos10/issues).

Not in this language: gibbs_u, gibbs_propagate, gibbs_ice_u, gibbs_ice_propagate.

## Propagation calls with correlation and gradients

Each plain function that has a core `_propagate` form has `rm_teos10_<name>_propagate` and
`_propagate_f32` (header `ricemath_teos10_propagate.h`, included by `ricemath_teos10_uncertain.h`).
Arguments: the integer orders of the plain call (if any), `value` and `std_dev` (the plain inputs in
plain order), `corr` (NULL, or row-major n by n), `out_value`, `out_std_dev` and `out_note` (one entry
for each output), `out_grad` (NULL, or output-major: outputs by inputs) and `detail` (may be NULL).
Required pointers are `value`, `std_dev`, `out_value`, `out_std_dev` and `out_note`; a null one gives
`RM_TEOS10_NULL_POINTER`. Outputs are written only when the status is 0. A negative, infinite or NaN
`std_dev` gives `RM_TEOS10_INVALID_STD_DEV` with the field `std_dev`. A near-limit or corner note
comes with status 0; an output with no deviation has note kind 2 and NaN value and `std_dev`; when
every output is lost the call returns `RM_TEOS10_STD_DEV_UNAVAILABLE` and writes nothing.

## Numbers with an uncertainty

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-teos10/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side.

The plain calls above stay as they are. When an input is a measurement with a standard deviation, use
the optional header `ricemath_teos10_uncertain.h`. For each plain function in scope it adds
`rm_teos10_<name>_u` (double) and `rm_teos10_<name>_f32_u` (float). The arguments are the plain
arguments in plain order, but each real input is an `rm_measured` (`value`, `std_dev`) and the result
is an `rm_measured_out` (`value`, `std_dev`, `note`), one for each output. Then comes `detail`.
The value is the same number as the plain call gives. A call with `std_dev` 0 gives deviation 0.

The program below makes the plain call and the uncertain call side by side. It checks `note` and
prints its text when it is not zero.

```c
#include "ricemath_teos10_uncertain.h"
#include <stdio.h>

int main(void)
{
    double rho = 0;
    rm_measured_out out = {0, 0, 0};
    rm_measured sa = {35.16504, 0.01};
    rm_measured t = {10, 0.01};
    rm_measured p = {1000, 1};
    if (rm_teos10_rho_t(sa.value, t.value, p.value, &rho, NULL) != 0) {
        return 1;
    }
    if (rm_teos10_rho_t_u(sa, t, p, &out, NULL) != 0) {
        return 1;
    }
    printf("plain rho = %.12g\n", rho);
    printf("uncertain rho = %.12g +/- %.3g\n", out.value, out.std_dev);
    if (out.note != RM_TEOS10_NOTE_NONE) {
        printf("note: %s\n", rm_teos10_note_text(out.note));
    }
    return 0;
}
```

```text
plain rho = 1031.43276277
uncertain rho = 1031.43276277 +/- 0.00909
```

### Notes

A note is 0 (nothing to report) or `kind + 256 * (input position + 1)`. Kind 1 (`near_limit`) means
an input or corner is within 2 standard deviations of a limit. Kind 2 (`unavailable`) means the
output has no deviation: its value and `std_dev` are NaN, while other outputs of the same call stay
valid. A call with a note returns status 0. `rm_teos10_note_text` gives static text for a note.
A negative, infinite or NaN `std_dev` gives `RM_TEOS10_INVALID_STD_DEV` with the field `std_dev`;
a NULL `out` gives `RM_TEOS10_NULL_POINTER`. Outputs are written only when the status is 0.

### The lower-level form: propagation

For arrays, correlations between inputs and the full gradient, use the `_propagate` calls of the
section "Propagation calls with correlation and gradients" above. A `_u` call is a `_propagate`
call with independent inputs and no gradient.

## Technical notes

- `capi/` is a thin layer over the Rust crate. It has no formulas of its own. Each f64 or f32 result has the bits of the corresponding Rust result.
- The header is generated. Run `python3 -I tools/gen_capi.py` to write it. The gate checks it with `--check`, builds the libraries, and compiles and runs the examples.
- The page examples are checked by `capi/tests/c_page_examples.rs`. It compiles each C block of this page, runs it and compares the printed text with the text block after it.
- For a microcontroller with the Rust target installed, build without `std`:

```sh
cargo rustc --release -p ricemath-teos10-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The archive is under `target/thumbv7em-none-eabihf/release/`. It includes a panic handler. Firmware must link only one Rust static library. The firmware supplies its own entry point and target linker configuration.

With `std`,the boundary catches unwinding Rust panics and returns kind 5;
a build configured to abort cannot recover a panic. Without `std`, the embedded
panic handler loops. Core functions normally return errors. Calls hold no
shared mutable state and may run concurrently on any thread with independent
outputs and detail structs. The C boundary uses `unsafe` for pointer access;
the core Rust crate forbids unsafe code.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
