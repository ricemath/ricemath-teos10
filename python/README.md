# pyrmathteos10

**Languages:** [Rust](https://github.com/ricemath/ricemath-teos10/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-teos10/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-teos10/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-teos10/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-teos10/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-teos10/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-teos10/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-teos10/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#vb)

ricemath-teos10 is a library for people who work with seawater. It turns a few measurements into useful numbers. You give it the salt content, the temperature and the depth of the water. It tells you, for example, how heavy the water is, how fast sound travels in it and at what temperature it freezes. Ocean scientists, ship designers and sonar engineers need these numbers. The numbers follow TEOS-10, the international standard for seawater. Example: you measure water at a depth of 1000 m with a salinity of 35 g/kg and a temperature of 10 degrees C. The library tells you that one cubic metre of it weighs about 1031 kg.

pyrmathteos10 is the Python package of this library. It is for people who write Python and do not know Rust. It calculates the properties of seawater and ice with the TEOS-10 standard. The package uses the Gibbs-function method of TEOS-10. It does not include the 75-term specific-volume approximation.

## Install

```sh
pip install pyrmathteos10
```

The package supports CPython 3.11 and later (one abi3 wheel for all these versions).
Wheels are built for these platforms:

- Linux x86_64 and Linux aarch64 (manylinux)
- macOS x86_64 and macOS arm64 (macOS 11 and later)
- Windows amd64

A wheel has no runtime dependency. The import line is:

```python
import pyrmathteos10 as rm
```

`rm.__version__` gives the version of the library.
Read the [install guide](https://github.com/ricemath/ricemath-teos10/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-teos10/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-teos10/blob/main/docs/python-notes.md) for more.

## Quick start

This program calculates the density of seawater at SP = 35, 10 °C and 1000 dbar.

```python
import pyrmathteos10 as rm

sa = rm.sa_from_sp(35.0, 0.0)
ct = rm.ct_from_t(sa, 10.0, 1000.0)
print(f"sa: {sa:.15g}")
print(f"ct: {ct:.15g}")
print(f"rho: {rm.rho(sa, ct, 1000.0):.15g}")
```

```text
sa: 35.16504
ct: 9.86901688173201
rho: 1031.43276276798
```

This program shows an error. The salinity is below 0, so the function raises an exception.

```python
import pyrmathteos10 as rm

try:
    rm.rho_t(-1.0, 10.0, 1000.0)
except rm.InvalidInputError as error:
    print(f"error: field={error.field} code={error.code}")
```

```text
error: field=sa code=257
```

## Functions

Each function has an f64 form and an `_f32` form. Units: `sa` in g/kg, `sp` has no unit, `t`, `ct` and `pt` in °C (ITS-90), `p` in dbar (sea pressure). Click a name to read its section.

- **Gibbs function:** [`gibbs`](#gibbs)
- **Temperature:** [`pt_from_t`](#pt_from_t), [`pt0_from_t`](#pt0_from_t), [`pot_enthalpy_from_pt`](#pot_enthalpy_from_pt), [`ct_from_pt`](#ct_from_pt), [`pt_from_ct`](#pt_from_ct), [`ct_from_t`](#ct_from_t), [`t_from_ct`](#t_from_ct)
- **Density, sound and compressibility:** [`rho_t`](#rho_t), [`specvol_t`](#specvol_t), [`alpha_wrt_t`](#alpha_wrt_t), [`beta_const_t`](#beta_const_t), [`kappa_t`](#kappa_t), [`kappa_const_t`](#kappa_const_t), [`sound_speed_t`](#sound_speed_t)
- **Heat and energy:** [`entropy_t`](#entropy_t), [`enthalpy_t`](#enthalpy_t), [`internal_energy_t`](#internal_energy_t), [`cp_t`](#cp_t)
- **Properties from Conservative Temperature:** [`rho`](#rho), [`specvol`](#specvol), [`alpha`](#alpha), [`beta`](#beta), [`sound_speed`](#sound_speed), [`sigma0`](#sigma0)
- **Salinity:** [`sr_from_sp`](#sr_from_sp), [`sp_from_sr`](#sp_from_sr), [`sa_from_sp`](#sa_from_sp), [`sp_from_sa`](#sp_from_sa)
- **Chemical potential:** [`chem_potential_water_t`](#chem_potential_water_t), [`chem_potential_relative_t`](#chem_potential_relative_t), [`dilution_coefficient_t`](#dilution_coefficient_t)
- **Ice and freezing:** [`gibbs_ice`](#gibbs_ice), [`rho_ice`](#rho_ice), [`t_freezing`](#t_freezing), [`ct_freezing`](#ct_freezing)
- **Stability:** [`n_squared`](#n_squared), [`n_squared_profile`](#n_squared_profile)

### `gibbs`

- **In plain words:** Gives the Gibbs energy of seawater, or one of its rates of change. You need it when you want a property that has no function of its own.
- **Call:** `gibbs(ns: int, nt: int, np: int, sa: float, t: float, p: float) -> float`; the `gibbs_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ns` | `int` | count | how many times to take the rate of change with respect to salinity, temperature and pressure. Whole numbers; | `ns + nt + np` is at most 2. |
| `nt` | `int` | count | how many times to take the rate of change with respect to salinity, temperature and pressure. Whole numbers; | `ns + nt + np` is at most 2. |
| `np` | `int` | count | how many times to take the rate of change with respect to salinity, temperature and pressure. Whole numbers; | `ns + nt + np` is at most 2. |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `float` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. The Gibbs energy in J/kg, or the chosen rate of change.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `ns + nt + np` is more than 2; an input is not a finite number; `sa` or `p` is below 0; `sa` is 0 and `ns` is 1 or more. Correct the input that `error.field` names.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.gibbs(0, 1, 0, 35.0, 10.0, 0.0):.15g}")
```

```text
-143.466207246708
```

- **Method:** It sums the terms of the TEOS-10 Gibbs polynomial and takes the requested derivative.

### `pt_from_t`

- **In plain words:** Tells you what temperature a water parcel would have if you moved it, without heat exchange, to another pressure. You need it to compare water from different depths.
- **Call:** `pt_from_t(sa: float, t: float, p: float, p_ref: float) -> float`; the `pt_from_t_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `float` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |
| `p_ref` | `float` | dbar | reference sea pressure in dbar. | Any finite number, 0 or more. |

- **Result:** `float`. Potential temperature in degrees C.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa` is below 0; `p` is below 0; `p_ref` is below 0. Correct the input that `error.field` names.
- `NoConvergenceError` (also an `ArithmeticError`): the internal search for a temperature does not settle. Check that the inputs are in a normal range.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.pt_from_t(35.16504, 10.0, 1000.0, 0.0):.15g}")
```

```text
9.87914928453021
```

- **Method:** It keeps entropy constant and finds the temperature with a Newton search.

### `pt0_from_t`

- **In plain words:** Tells you what temperature a water parcel would have at the sea surface. You need it to compare water from different depths.
- **Call:** `pt0_from_t(sa: float, t: float, p: float) -> float`; the `pt0_from_t_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `float` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. Potential temperature at sea pressure 0, in degrees C.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa` is below 0; `p` is below 0. Correct the input that `error.field` names.
- `NoConvergenceError` (also an `ArithmeticError`): the internal search for a temperature does not settle. Check that the inputs are in a normal range.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.pt0_from_t(35.16504, 10.0, 1000.0):.15g}")
```

```text
9.87914928453021
```

- **Method:** It calls `pt_from_t` with a reference pressure of 0.

### `pot_enthalpy_from_pt`

- **In plain words:** Tells you the heat content of water at the sea surface, from its potential temperature. You need it as a step towards Conservative Temperature.
- **Call:** `pot_enthalpy_from_pt(sa: float, pt: float) -> float`; the `pot_enthalpy_from_pt_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `pt` | `float` | °C | potential temperature in degrees C. | Any finite number. |

- **Result:** `float`. Potential enthalpy in J/kg.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa` is below 0. Correct the input that `error.field` names.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.pot_enthalpy_from_pt(35.16504, 10.0):.15g}")
```

```text
39878.009331377
```

- **Method:** It evaluates the Gibbs function and its temperature derivative at pressure 0.

### `ct_from_pt`

- **In plain words:** Changes potential temperature into Conservative Temperature. Use Conservative Temperature when you track heat in the ocean.
- **Call:** `ct_from_pt(sa: float, pt: float) -> float`; the `ct_from_pt_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `pt` | `float` | °C | potential temperature in degrees C. | Any finite number. |

- **Result:** `float`. Conservative Temperature in degrees C.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa` is below 0. Correct the input that `error.field` names.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.ct_from_pt(35.16504, 10.0):.15g}")
```

```text
9.98981172717731
```

- **Method:** It divides the potential enthalpy by a fixed heat capacity.

### `pt_from_ct`

- **In plain words:** Changes Conservative Temperature into potential temperature.
- **Call:** `pt_from_ct(sa: float, ct: float) -> float`; the `pt_from_ct_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | `float` | °C | Conservative Temperature in degrees C. | Any finite number. |

- **Result:** `float`. Potential temperature in degrees C.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa` is below 0. Correct the input that `error.field` names.
- `NoConvergenceError` (also an `ArithmeticError`): the internal search for a temperature does not settle. Check that the inputs are in a normal range.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.pt_from_ct(35.16504, 10.0):.15g}")
```

```text
10.0101928895231
```

- **Method:** It solves the `ct_from_pt` relation for the potential temperature with a Newton search.

### `ct_from_t`

- **In plain words:** Changes the temperature that you measure into Conservative Temperature.
- **Call:** `ct_from_t(sa: float, t: float, p: float) -> float`; the `ct_from_t_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `float` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. Conservative Temperature in degrees C.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa` is below 0; `p` is below 0. Correct the input that `error.field` names.
- `NoConvergenceError` (also an `ArithmeticError`): the internal search for a temperature does not settle. Check that the inputs are in a normal range.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.ct_from_t(35.16504, 10.0, 1000.0):.15g}")
```

```text
9.86901688173201
```

- **Method:** It finds the potential temperature first, then converts it.

### `t_from_ct`

- **In plain words:** Changes Conservative Temperature back into the temperature that a thermometer reads at a given depth.
- **Call:** `t_from_ct(sa: float, ct: float, p: float) -> float`; the `t_from_ct_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | `float` | °C | Conservative Temperature in degrees C. | Any finite number. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. In-situ temperature in degrees C.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa` is below 0; `p` is below 0. Correct the input that `error.field` names.
- `NoConvergenceError` (also an `ArithmeticError`): the internal search for a temperature does not settle. Check that the inputs are in a normal range.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.t_from_ct(35.16504, 10.0, 1000.0):.15g}")
```

```text
10.131971845233
```

- **Method:** It finds the potential temperature first, then moves it to the pressure `p` with a Newton search.

### `rho_t`

- **In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.
- **Call:** `rho_t(sa: float, t: float, p: float) -> float`; the `rho_t_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `float` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. Density in kg/m^3.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa` is below 0; `p` is below 0. Correct the input that `error.field` names.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.rho_t(35.16504, 10.0, 1000.0):.15g}")
```

```text
1031.43276276798
```

- **Method:** It takes 1 divided by the first pressure derivative of the Gibbs function.

### `specvol_t`

- **In plain words:** Tells you how many cubic metres one kilogram of seawater fills. It is the inverse of density.
- **Call:** `specvol_t(sa: float, t: float, p: float) -> float`; the `specvol_t_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `float` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. Specific volume in m^3/kg.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa` is below 0; `p` is below 0. Correct the input that `error.field` names.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.specvol_t(35.16504, 10.0, 1000.0):.15g}")
```

```text
0.000969525146085502
```

- **Method:** It takes the first pressure derivative of the Gibbs function.

### `alpha_wrt_t`

- **In plain words:** Tells you how much the water expands when it gets warmer.
- **Call:** `alpha_wrt_t(sa: float, t: float, p: float) -> float`; the `alpha_wrt_t_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `float` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. Thermal expansion coefficient in 1/K.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa` is below 0; `p` is below 0. Correct the input that `error.field` names.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.alpha_wrt_t(35.16504, 10.0, 1000.0):.15g}")
```

```text
0.000184079796190368
```

- **Method:** It divides a mixed temperature and pressure derivative of the Gibbs function by the specific volume.

### `beta_const_t`

- **In plain words:** Tells you how much the water shrinks when you add salt.
- **Call:** `beta_const_t(sa: float, t: float, p: float) -> float`; the `beta_const_t_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `float` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. Haline contraction coefficient in kg/g.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa` is below 0; `p` is below 0. Correct the input that `error.field` names.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.beta_const_t(35.16504, 10.0, 1000.0):.15g}")
```

```text
0.000746910186523466
```

- **Method:** It divides a mixed salinity and pressure derivative of the Gibbs function by the specific volume, with a minus sign.

### `kappa_t`

- **In plain words:** Tells you how much the water shrinks when you squeeze it at a constant temperature.
- **Call:** `kappa_t(sa: float, t: float, p: float) -> float`; the `kappa_t_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `float` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. Isothermal compressibility in 1/Pa.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa` is below 0; `p` is below 0. Correct the input that `error.field` names.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.kappa_t(35.16504, 10.0, 1000.0):.15g}")
```

```text
4.27396196459297e-10
```

- **Method:** It divides the second pressure derivative of the Gibbs function by the specific volume, with a minus sign.

### `kappa_const_t`

- **In plain words:** Tells you how much the water shrinks when you squeeze it fast, so that no heat flows in or out.
- **Call:** `kappa_const_t(sa: float, t: float, p: float) -> float`; the `kappa_const_t_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `float` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. Isentropic compressibility in 1/Pa.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa` is below 0; `p` is below 0. Correct the input that `error.field` names.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.kappa_const_t(35.16504, 10.0, 1000.0):.15g}")
```

```text
4.2974311993515e-10
```

- **Method:** It combines three second derivatives of the Gibbs function.

### `sound_speed_t`

- **In plain words:** Tells you how fast sound travels in the water. You need it for sonar and for acoustic work.
- **Call:** `sound_speed_t(sa: float, t: float, p: float) -> float`; the `sound_speed_t_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `float` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. Sound speed in m/s.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa` is below 0; `p` is below 0. Correct the input that `error.field` names.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.sound_speed_t(35.16504, 10.0, 1000.0):.15g}")
```

```text
1506.13608015083
```

- **Method:** It combines the specific volume with three second derivatives of the Gibbs function.

### `entropy_t`

- **In plain words:** Tells you the entropy of the water. Entropy is a measure of the heat that the water cannot turn into work.
- **Call:** `entropy_t(sa: float, t: float, p: float) -> float`; the `entropy_t_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `float` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. Specific entropy in J/(kg K).
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa` is below 0; `p` is below 0. Correct the input that `error.field` names.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.entropy_t(35.16504, 10.0, 1000.0):.15g}")
```

```text
141.680425662928
```

- **Method:** It takes the negative temperature derivative of the Gibbs function.

### `enthalpy_t`

- **In plain words:** Tells you the heat content of the water at its pressure.
- **Call:** `enthalpy_t(sa: float, t: float, p: float) -> float`; the `enthalpy_t_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `float` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. Specific enthalpy in J/kg.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa` is below 0; `p` is below 0. Correct the input that `error.field` names.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.enthalpy_t(35.16504, 10.0, 1000.0):.15g}")
```

```text
49111.9981799355
```

- **Method:** It subtracts the absolute temperature times the temperature derivative from the Gibbs function.

### `internal_energy_t`

- **In plain words:** Tells you the energy that is stored inside the water, without the work of the pressure.
- **Call:** `internal_energy_t(sa: float, t: float, p: float) -> float`; the `internal_energy_t_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `float` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. Specific internal energy in J/kg.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa` is below 0; `p` is below 0. Correct the input that `error.field` names.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.internal_energy_t(35.16504, 10.0, 1000.0):.15g}")
```

```text
39318.5095836534
```

- **Method:** It subtracts the pressure term from the specific enthalpy.

### `cp_t`

- **In plain words:** Tells you how much heat 1 kg of water takes in to warm up by 1 degree at a constant pressure.
- **Call:** `cp_t(sa: float, t: float, p: float) -> float`; the `cp_t_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `float` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. Isobaric heat capacity in J/(kg K).
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa` is below 0; `p` is below 0. Correct the input that `error.field` names.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.cp_t(35.16504, 10.0, 1000.0):.15g}")
```

```text
3963.59219081567
```

- **Method:** It multiplies the second temperature derivative of the Gibbs function by the absolute temperature, with a minus sign.

### `rho`

- **In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.
- **Call:** `rho(sa: float, ct: float, p: float) -> float`; the `rho_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | `float` | °C | Conservative Temperature in degrees C. | Any finite number. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. Density in kg/m^3.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa` is below 0; `p` is below 0. Correct the input that `error.field` names.
- `NoConvergenceError` (also an `ArithmeticError`): the internal search for a temperature does not settle. Check that the inputs are in a normal range.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.rho(35.16504, 10.0, 1000.0):.15g}")
```

```text
1031.4076236406
```

- **Method:** It converts to in-situ temperature, then takes 1 divided by the first pressure derivative of the Gibbs function.

### `specvol`

- **In plain words:** Tells you how many cubic metres one kilogram of seawater fills.
- **Call:** `specvol(sa: float, ct: float, p: float) -> float`; the `specvol_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | `float` | °C | Conservative Temperature in degrees C. | Any finite number. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. Specific volume in m^3/kg.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa` is below 0; `p` is below 0. Correct the input that `error.field` names.
- `NoConvergenceError` (also an `ArithmeticError`): the internal search for a temperature does not settle. Check that the inputs are in a normal range.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.specvol(35.16504, 10.0, 1000.0):.15g}")
```

```text
0.000969548776913495
```

- **Method:** It converts to in-situ temperature, then takes the first pressure derivative of the Gibbs function.

### `alpha`

- **In plain words:** Tells you how much the water expands when its Conservative Temperature rises.
- **Call:** `alpha(sa: float, ct: float, p: float) -> float`; the `alpha_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | `float` | °C | Conservative Temperature in degrees C. | Any finite number. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. Thermal expansion coefficient in 1/K.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa` is below 0; `p` is below 0. Correct the input that `error.field` names.
- `NoConvergenceError` (also an `ArithmeticError`): the internal search for a temperature does not settle. Check that the inputs are in a normal range.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.alpha(35.16504, 10.0, 1000.0):.15g}")
```

```text
0.000186686894132371
```

- **Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### `beta`

- **In plain words:** Tells you how much the water shrinks when you add salt and keep Conservative Temperature constant.
- **Call:** `beta(sa: float, ct: float, p: float) -> float`; the `beta_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, more than 0. |
| `ct` | `float` | °C | Conservative Temperature in degrees C. | Any finite number. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. Haline contraction coefficient in kg/g.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa` is 0 or below; `p` is below 0. Correct the input that `error.field` names.
- `NoConvergenceError` (also an `ArithmeticError`): the internal search for a temperature does not settle. Check that the inputs are in a normal range.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.beta(35.16504, 10.0, 1000.0):.15g}")
```

```text
0.000742959279046906
```

- **Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### `sound_speed`

- **In plain words:** Tells you how fast sound travels in the water.
- **Call:** `sound_speed(sa: float, ct: float, p: float) -> float`; the `sound_speed_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | `float` | °C | Conservative Temperature in degrees C. | Any finite number. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. Sound speed in m/s.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa` is below 0; `p` is below 0. Correct the input that `error.field` names.
- `NoConvergenceError` (also an `ArithmeticError`): the internal search for a temperature does not settle. Check that the inputs are in a normal range.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.sound_speed(35.16504, 10.0, 1000.0):.15g}")
```

```text
1506.61116443893
```

- **Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### `sigma0`

- **In plain words:** Tells you the density that the water would have at the surface, minus 1000 kg/m^3. Oceanographers use it to see which water floats on which.
- **Call:** `sigma0(sa: float, ct: float) -> float`; the `sigma0_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | `float` | °C | Conservative Temperature in degrees C. | Any finite number. |

- **Result:** `float`. Potential density anomaly in kg/m^3.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number; `sa` is below 0. Correct the input that `error.field` names.
- `NoConvergenceError` (also an `ArithmeticError`): the internal search for a temperature does not settle. Check that the inputs are in a normal range.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.sigma0(35.16504, 10.0):.15g}")
```

```text
26.9523658470464
```

- **Method:** It calls `rho` at pressure 0 and subtracts 1000.

### `sr_from_sp`

- **In plain words:** Changes the salinity that an instrument reports into Reference Salinity, a value in g/kg.
- **Call:** `sr_from_sp(sp: float) -> float`; the `sr_from_sp_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sp` | `float` | none | Practical Salinity. It has no unit. | Any finite number, 0 or more. |

- **Result:** `float`. Reference Salinity in g/kg.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `sp` is not a finite number or is below 0. Correct the input that `error.field` names.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.sr_from_sp(35.0):.15g}")
```

```text
35.16504
```

- **Method:** It multiplies Practical Salinity by a fixed factor.

### `sp_from_sr`

- **In plain words:** Changes Reference Salinity back into the salinity that an instrument reports.
- **Call:** `sp_from_sr(sr: float) -> float`; the `sp_from_sr_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sr` | `float` | g/kg | Reference Salinity in g/kg. | Any finite number, 0 or more. |

- **Result:** `float`. Practical Salinity, with no unit.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `sr` is not a finite number or is below 0. Correct the input that `error.field` names.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.sp_from_sr(35.16504):.15g}")
```

```text
35
```

- **Method:** It divides Reference Salinity by a fixed factor.

### `sa_from_sp`

- **In plain words:** Changes the salinity that an instrument reports into Absolute Salinity, when you know the local anomaly. Most other functions of this library need Absolute Salinity.
- **Call:** `sa_from_sp(sp: float, delta_sa: float) -> float`; the `sa_from_sp_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sp` | `float` | none | Practical Salinity. It has no unit. | Any finite number, 0 or more. |
| `delta_sa` | `float` | g/kg | the Absolute Salinity Anomaly in g/kg. You supply it. | Any finite number. |

- **Result:** `float`. Absolute Salinity in g/kg.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `sp` is not a finite number or is below 0; `delta_sa` is not a finite number; the result is below 0. Correct the input that `error.field` names.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.sa_from_sp(35.0, 0.0):.15g}")
```

```text
35.16504
```

- **Method:** It multiplies Practical Salinity by a fixed factor and adds the anomaly.

### `sp_from_sa`

- **In plain words:** Changes Absolute Salinity into the salinity that an instrument reports, when you know the local anomaly.
- **Call:** `sp_from_sa(sa: float, delta_sa: float) -> float`; the `sp_from_sa_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `delta_sa` | `float` | g/kg | the Absolute Salinity Anomaly in g/kg. You supply it. | Any finite number. |

- **Result:** `float`. Practical Salinity, with no unit.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `sa` is not a finite number or is below 0; `delta_sa` is not a finite number; `sa - delta_sa` is below 0. Correct the input that `error.field` names.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.sp_from_sa(35.16504, 0.0):.15g}")
```

```text
35
```

- **Method:** It subtracts the anomaly and divides by a fixed factor.

### `chem_potential_water_t`

- **In plain words:** Tells you the chemical potential of the water itself in seawater.
- **Call:** `chem_potential_water_t(sa: float, t: float, p: float) -> float`; the `chem_potential_water_t_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | `float` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. Chemical potential in J/g.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa` is below 0; `p` is below 0. Correct the input that `error.field` names.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.chem_potential_water_t(35.16504, 10.0, 1000.0):.15g}")
```

```text
6.8603006104319
```

- **Method:** It combines the Gibbs function with its salinity derivative.

### `chem_potential_relative_t`

- **In plain words:** Tells you the chemical potential of the salt relative to the water.
- **Call:** `chem_potential_relative_t(sa: float, t: float, p: float) -> float`; the `chem_potential_relative_t_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, more than 0. |
| `t` | `float` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. Relative chemical potential in J/g.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa` is 0 or below; `p` is below 0. Correct the input that `error.field` names.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.chem_potential_relative_t(35.16504, 10.0, 1000.0):.15g}")
```

```text
60.7104397732996
```

- **Method:** It takes the salinity derivative of the Gibbs function.

### `dilution_coefficient_t`

- **In plain words:** Tells you how the chemical potential of the water changes when you add salt.
- **Call:** `dilution_coefficient_t(sa: float, t: float, p: float) -> float`; the `dilution_coefficient_t_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, more than 0. |
| `t` | `float` | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. Dilution coefficient in J/g.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa` is 0 or below; `p` is below 0. Correct the input that `error.field` names.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.dilution_coefficient_t(35.16504, 10.0, 1000.0):.15g}")
```

```text
73.7659311686612
```

- **Method:** It combines the second salinity derivative of the Gibbs function with the salinity.

### `gibbs_ice`

- **In plain words:** Gives the Gibbs energy of ice, or one of its rates of change. You need it for a property of ice that has no function of its own.
- **Call:** `gibbs_ice(nt: int, np: int, t: float, p: float) -> float`; the `gibbs_ice_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `nt` | `int` | count | how many times to take the rate of change with respect to temperature and pressure. Whole numbers; | `nt + np` is at most 2. |
| `np` | `int` | count | how many times to take the rate of change with respect to temperature and pressure. Whole numbers; | `nt + np` is at most 2. |
| `t` | `float` | °C | ice temperature in degrees C (ITS-90). | Any finite number. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. The Gibbs energy of ice in J/kg, or the chosen rate of change.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `nt + np` is more than 2; `t` is not a finite number; `p` is not finite or is below 0. Correct the input that `error.field` names.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.gibbs_ice(0, 0, -10.0, 100.0):.15g}")
```

```text
-11404.5453212018
```

- **Method:** It evaluates the IAPWS-06 Gibbs polynomial of ice Ih and its derivatives.

### `rho_ice`

- **In plain words:** Tells you the density of ice. You need it to know how much ice floats above the water.
- **Call:** `rho_ice(t: float, p: float) -> float`; the `rho_ice_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `t` | `float` | °C | ice temperature in degrees C (ITS-90). | Any finite number. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. Density in kg/m^3.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `t` is not a finite number; `p` is not finite or is below 0. Correct the input that `error.field` names.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.rho_ice(-10.0, 100.0):.15g}")
```

```text
918.272269213546
```

- **Method:** It takes 1 divided by the first pressure derivative of the Gibbs function of ice.

### `t_freezing`

- **In plain words:** Tells you the temperature at which seawater starts to freeze. You need it to know if sea water is near ice.
- **Call:** `t_freezing(sa: float, p: float) -> float`; the `t_freezing_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. Freezing temperature in degrees C.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `sa` or `p` is not a finite number or is below 0. Correct the input that `error.field` names.
- `NoConvergenceError` (also an `ArithmeticError`): the internal search for a temperature does not settle. Check that the inputs are in a normal range.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.t_freezing(35.16504, 100.0):.15g}")
```

```text
-1.99410014812952
```

- **Method:** It finds the temperature at which the water and the ice have the same chemical potential, with a Newton search.

### `ct_freezing`

- **In plain words:** Tells you the freezing point of seawater as a Conservative Temperature.
- **Call:** `ct_freezing(sa: float, p: float) -> float`; the `ct_freezing_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `p` | `float` | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `float`. Freezing Conservative Temperature in degrees C.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): `sa` or `p` is not a finite number or is below 0. Correct the input that `error.field` names.
- `NoConvergenceError` (also an `ArithmeticError`): the internal search for a temperature does not settle. Check that the inputs are in a normal range.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.ct_freezing(35.16504, 100.0):.15g}")
```

```text
-1.99324496541676
```

- **Method:** It finds the freezing temperature, then converts it to Conservative Temperature.

### `n_squared`

- **In plain words:** Tells you how stable the layering of the water is between two measurements. A positive number means stable layers.
- **Call:** `n_squared(sa1: float, ct1: float, p1: float, sa2: float, ct2: float, p2: float, grav: float) -> float`; the `n_squared_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa1` | `float` | g/kg | Absolute Salinity in g/kg at the upper and the lower point. | Finite numbers, more than 0. |
| `sa2` | `float` | g/kg | Absolute Salinity in g/kg at the upper and the lower point. | Finite numbers, more than 0. |
| `ct1` | `float` | °C | Conservative Temperature in degrees C at the two points. | Finite numbers. |
| `ct2` | `float` | °C | Conservative Temperature in degrees C at the two points. | Finite numbers. |
| `p1` | `float` | dbar | sea pressure in dbar at the two points. | `p1` is 0 or more, and `p2` is more than `p1`. |
| `p2` | `float` | dbar | sea pressure in dbar at the two points. | `p1` is 0 or more, and `p2` is more than `p1`. |
| `grav` | `float` | m/s² | gravity in m/s^2. | A finite number, more than 0. |

- **Result:** `float`. The squared buoyancy frequency in 1/s^2.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is not a finite number, `sa1` or `sa2` is 0 or below, `p1` is below 0, `p2` is not more than `p1`; `grav` is 0 or below. Correct the input that `error.field` names.
- `NoConvergenceError` (also an `ArithmeticError`): the internal search for a temperature does not settle. Check that the inputs are in a normal range.
- `NoValueError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

print(f"{rm.n_squared(35.0, 10.0, 100.0, 35.1, 9.0, 200.0, 9.81):.15g}")
```

```text
2.3708043728158e-05
```

- **Method:** It averages `alpha`, `beta` and density at the midpoint and multiplies by the changes of salinity and temperature.

### `coriolis`

- **In plain words:** Gives the Coriolis parameter at a latitude. You need it to turn a pressure difference into a current.
- **Call:** `coriolis(lat: float) -> float`; the `coriolis_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lat` | `float` | degrees | latitude. | From -90 to 90. |

- **Result:** Coriolis parameter in 1/s. Unit: 1/s.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Read `error.position` and correct the input at that place.
- `ValueError`: the lists have different lengths (profile functions only). Give lists of the same length.

- **Example:**

```python
import pyrmathteos10 as rm

result = rm.coriolis(35.0)
```

- **Method:** the same Rust function as the other languages, from the physics of the quantity; no published table is used.

### `geostrophic_velocity`

- **In plain words:** Gives the current speed between two stations from the difference of their streamfunctions.
- **Call:** `geostrophic_velocity(strf_a: float, strf_b: float, distance: float, lat: float) -> float`; the `geostrophic_velocity_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `strf_a` | `float` | m²/s² | streamfunction at the first station. | A finite number. |
| `strf_b` | `float` | m²/s² | streamfunction at the second station. | A finite number. |
| `distance` | `float` | m | distance between the stations. | A finite number, more than 0. |
| `lat` | `float` | degrees | latitude. | From -90 to 90. |

- **Result:** Geostrophic velocity in m/s. Unit: m/s.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Read `error.position` and correct the input at that place.
- `ValueError`: the lists have different lengths (profile functions only). Give lists of the same length.

- **Example:**

```python
import pyrmathteos10 as rm

result = rm.geostrophic_velocity(10.0, 9.0, 50000.0, 35.0)
```

- **Method:** the same Rust function as the other languages, from the physics of the quantity; no published table is used.

### `geo_strf_dyn_height_trapz`

- **In plain words:** Gives the dynamic height anomaly of each level of a profile.
- **Call:** `geo_strf_dyn_height_trapz(sa: Sequence[float], ct: Sequence[float], p: Sequence[float], p_ref: float) -> tuple[float, ...]`; the `geo_strf_dyn_height_trapz_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `Sequence[float]` | g/kg | Absolute Salinity of each level. | Same length for the three lists. |
| `ct` | `Sequence[float]` | °C | Conservative Temperature of each level. | Same length for the three lists. |
| `p` | `Sequence[float]` | dbar | sea pressure of each level. | Same length for the three lists. |
| `p_ref` | `float` | dbar | reference pressure. | A finite number. |

- **Result:** Dynamic height anomaly of each level in m²/s², trapezoidal rule. Unit: m²/s².
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Read `error.position` and correct the input at that place.
- `ValueError`: the lists have different lengths (profile functions only). Give lists of the same length.

- **Example:**

```python
import pyrmathteos10 as rm

result = rm.geo_strf_dyn_height_trapz([35.0, 34.9], [10.0, 6.0], [0.0, 500.0], 1000.0)
```

- **Method:** the same Rust function as the other languages, from the physics of the quantity; no published table is used.

### `geo_strf_montgomery_trapz`

- **In plain words:** Gives the Montgomery streamfunction of each level of a profile.
- **Call:** `geo_strf_montgomery_trapz(sa: Sequence[float], ct: Sequence[float], p: Sequence[float], p_ref: float) -> tuple[float, ...]`; the `geo_strf_montgomery_trapz_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `Sequence[float]` | g/kg | Absolute Salinity of each level. | Same length for the three lists. |
| `ct` | `Sequence[float]` | °C | Conservative Temperature of each level. | Same length for the three lists. |
| `p` | `Sequence[float]` | dbar | sea pressure of each level. | Same length for the three lists. |
| `p_ref` | `float` | dbar | reference pressure. | A finite number. |

- **Result:** Montgomery streamfunction of each level in m²/s², trapezoidal rule. Unit: m²/s².
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Read `error.position` and correct the input at that place.
- `ValueError`: the lists have different lengths (profile functions only). Give lists of the same length.

- **Example:**

```python
import pyrmathteos10 as rm

result = rm.geo_strf_montgomery_trapz([35.0, 34.9], [10.0, 6.0], [0.0, 500.0], 1000.0)
```

- **Method:** the same Rust function as the other languages, from the physics of the quantity; no published table is used.

### `frazil_ratios_adiabatic`

- **In plain words:** Gives how salinity and temperature change when frazil ice forms without heat exchange.
- **Call:** `frazil_ratios_adiabatic(sa: float, p: float, w_ih: float) -> tuple[float, float, float]`; the `frazil_ratios_adiabatic_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `float` | g/kg | Absolute Salinity. | More than 0. |
| `p` | `float` | Pa | pressure. | 0 or more. |
| `w_ih` | `float` | kg/kg | mass fraction of ice. | From 0 up to, not including, 1. |

- **Result:** dSA/dCT, dSA/dP and dCT/dP of adiabatic frazil ice formation. Unit: g/kg per °C, g/kg per Pa and °C per Pa.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Read `error.position` and correct the input at that place.
- `ValueError`: the lists have different lengths (profile functions only). Give lists of the same length.

- **Example:**

```python
import pyrmathteos10 as rm

result = rm.frazil_ratios_adiabatic(35.0, 10.0, 0.01)
```

- **Method:** the same Rust function as the other languages, from the physics of the quantity; no published table is used.

### `frazil_properties`

- **In plain words:** Gives the seawater and ice fraction when frazil ice forms from a bulk enthalpy.
- **Call:** `frazil_properties(sa_bulk: float, h_bulk: float, p: float) -> tuple[float, float, float]`; the `frazil_properties_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa_bulk` | `float` | g/kg | bulk Absolute Salinity. | More than 0. |
| `h_bulk` | `float` | J/kg | bulk enthalpy. | A finite number. |
| `p` | `float` | Pa | pressure. | 0 or more. |

- **Result:** Absolute Salinity, Conservative Temperature and ice mass fraction of frazil in seawater. Unit: g/kg, °C and kg/kg.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Read `error.position` and correct the input at that place.
- `ValueError`: the lists have different lengths (profile functions only). Give lists of the same length.

- **Example:**

```python
import pyrmathteos10 as rm

result = rm.frazil_properties(34.65, -10842.58911218056, 10.0)
```

- **Method:** the same Rust function as the other languages, from the physics of the quantity; no published table is used.

### `frazil_properties_potential`

- **In plain words:** Gives the seawater and ice fraction when frazil ice forms from a bulk potential enthalpy.
- **Call:** `frazil_properties_potential(sa_bulk: float, h_pot_bulk: float, p: float) -> tuple[float, float, float]`; the `frazil_properties_potential_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa_bulk` | `float` | g/kg | bulk Absolute Salinity. | More than 0. |
| `h_pot_bulk` | `float` | J/kg | bulk potential enthalpy. | A finite number. |
| `p` | `float` | Pa | pressure. | 0 or more. |

- **Result:** Absolute Salinity, Conservative Temperature and ice mass fraction of frazil from potential enthalpy. Unit: g/kg, °C and kg/kg.
- **Errors:**

- `InvalidInputError` (also a `ValueError`): an input is outside its limits. Read `error.position` and correct the input at that place.
- `ValueError`: the lists have different lengths (profile functions only). Give lists of the same length.

- **Example:**

```python
import pyrmathteos10 as rm

result = rm.frazil_properties_potential(34.65, -10939.975897121746, 10.0)
```

- **Method:** the same Rust function as the other languages, from the physics of the quantity; no published table is used.

### `n_squared_profile`

- **In plain words:** Gives the stability for a whole column of measurements in one call. You need it for a full profile from a ship or a float.
- **Call:** `n_squared_profile(sa: Sequence[float], ct: Sequence[float], p: Sequence[float], grav: float) -> Profile`; the `n_squared_profile_f32` form has the same arguments and calculates in f32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sa` | `Sequence[float]` | g/kg | lists with the same length, at least 2, in the units of `n_squared`. | none stated |
| `ct` | `Sequence[float]` | °C | lists with the same length, at least 2, in the units of `n_squared`. | none stated |
| `p` | `Sequence[float]` | dbar | lists with the same length, at least 2, in the units of `n_squared`. | none stated |
| `grav` | `float` | m/s² | gravity in m/s^2. | A finite number, more than 0. |

- **Result:** a `Profile` object. It is a frozen dataclass with two fields. `n2` is a tuple of floats: the squared buoyancy frequency of each pair of neighbours, in 1/s². `p_mid` is a tuple of floats: the middle pressure of each pair, in dbar. Each tuple has one value less than the inputs.
- **Errors:**

- `ValueError`: `sa`, `ct` and `p` have different lengths, or fewer than 2 values. Give three sequences of the same length, at least 2.
- `InvalidInputError` (also a `ValueError`): one pair fails like `n_squared`. Read `error.position` and correct the input at that place.
- `NoValueError` (also an `ArithmeticError`): a result is too large for the number type. Use inputs nearer to normal seawater.

- **Example:**

```python
import pyrmathteos10 as rm

result = rm.n_squared_profile([35.0, 35.1, 35.2], [10.0, 9.0, 8.0], [100.0, 200.0, 300.0], 9.81)
print(" ".join(f"{v:.15g}" for v in result.n2))
print(" ".join(f"{v:.15g}" for v in result.p_mid))
```

```text
2.3708043728158e-05 2.29742850476023e-05
150 250
```

- **Method:** It calls `n_squared` for each pair of neighbouring points.

## Errors

An error raises an exception. The package does not return a status code.

- `Teos10Error`: the base class of the calculation errors.
- `InvalidInputError`: an input is out of its domain. It is also a `ValueError`.
- `NoValueError`: the function has no value at the input. It is also an `ArithmeticError`.
- `NoConvergenceError`: an iteration did not converge. It is also an `ArithmeticError`.
- `LibraryNotFoundError`: an `OSError`. The package raises it when its compiled library is missing.

Each `Teos10Error` has these attributes:

- `code`: the error code, a whole number.
- `kind`: the kind of error, a whole number (1, 2 or 3).
- `kind_name`: the kind of error, as text.
- `position`: the index of the bad argument, counted from 0, or `None` when no argument is the cause.
- `field`: the name of the bad input, as text.
- `reason`: the cause, as text.

`n_squared_profile` raises `ValueError` when its input sequences have different lengths.

```python
import pyrmathteos10 as rm

try:
    rm.rho_t(35.0, 10.0, -5.0)
except rm.Teos10Error as error:
    print("class:", type(error).__name__)
    print("code:", error.code)
    print("kind:", error.kind, error.kind_name)
    print("position:", error.position)
    print("field:", error.field)
    print("reason:", error.reason)
```

```text
class: InvalidInputError
code: 769
kind: 1 invalid_input
position: 2
field: p
reason: must be finite and at least 0
```

## Number types

The functions accept Python numbers and return Python floats.
An unsuffixed function calculates in f64.
An `_f32` twin rounds its floating inputs to f32 and calculates in f32.
Python promotes its f32 result exactly to a float.
`ns`, `nt` and `np` are whole numbers (`int`).


## Accuracy

The functions give the same bits as the Rust crate.
Tests replay 4134 data rows for each float type through the Python package.
The Rust crate was compared with high-precision calculations of the Gibbs function and with the `gsw` Python package.
The [validation report](https://github.com/ricemath/ricemath-teos10/blob/main/docs/validation-report.json) covers 37 functions and gives the largest error of each function.
The largest error is 2.553 for f64 and 1.98 for f32. The unit is the machine epsilon of the number type times the size of the value.
The [Python document](https://github.com/ricemath/ricemath-teos10/blob/main/docs/python.md) gives more data and the technical details of the package.

## Release notes

Newest first. The [full list of changes](https://github.com/ricemath/ricemath-teos10/blob/main/CHANGELOG.md) is in CHANGELOG.md.

- Unreleased: no change after the last release.
- Python package 0.1.1 (2026-12-11): first release of `pyrmathteos10` on PyPI. It gives you the 38 functions of the library in Python.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-teos10/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
