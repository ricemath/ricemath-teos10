# pyrmathteos10

pyrmathteos10 calculates the properties of seawater and ice with the TEOS-10 standard.
It is for oceanographers, climate scientists and engineers who use Python.
The package uses the Gibbs-function method of TEOS-10.
It does not include the 75-term specific-volume approximation.
Each function has an f64 form and an `_f32` twin.

## Install

```sh
pip install pyrmathteos10
```

The package supports CPython 3.11 and later (one abi3 wheel for all these versions).
Wheels are built for these platforms:

- Linux x86_64 and Linux aarch64 (manylinux)
- macOS x86_64 and macOS arm64 (macOS 11 and later)
- Windows amd64

A wheel has no runtime dependency.
It holds the compiled module `pyrmathteos10._native_pyo3`.
It also holds a ctypes layer that uses only the Python standard library.

Read the [install guide](https://github.com/ricemath/ricemath-teos10/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-teos10/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-teos10/blob/main/docs/python-notes.md).

## Example

This example calculates the density of seawater at SP = 35, 10 °C and 1000 dbar.

```python
import pyrmathteos10 as rm

sa = rm.sa_from_sp(35.0, 0.0)
ct = rm.ct_from_t(sa, 10.0, 1000.0)
print(f"sa: {sa:.15g}")
print(f"ct: {ct:.15g}")
print(f"rho: {rm.rho(sa, ct, 1000.0):.15g}")
try:
    rm.rho_t(-1.0, 10.0, 1000.0)
except rm.InvalidInputError as error:
    print(f"error: field={error.field} code={error.code}")
```

The example prints:

```text
sa: 35.16504
ct: 9.86901688173201
rho: 1031.43276276798
error: field=sa code=257
```

## What you can calculate

Units: `sa` in g/kg, `sp` dimensionless, `t`, `ct` and `pt` in °C (ITS-90), `p` in dbar (sea pressure).

- Salinity: `sr_from_sp`, `sp_from_sr`, `sa_from_sp`, `sp_from_sa` (Practical, Reference and Absolute Salinity).
- Temperature: `pt_from_t`, `pt0_from_t`, `ct_from_pt`, `pt_from_ct`, `ct_from_t`, `t_from_ct`, `pot_enthalpy_from_pt`.
- Properties from in-situ temperature: `rho_t`, `specvol_t`, `alpha_wrt_t`, `beta_const_t`, `kappa_t`,
  `kappa_const_t`, `sound_speed_t`.
- Properties from Conservative Temperature: `rho`, `specvol`, `alpha`, `beta`, `sound_speed`, `sigma0`.
- Thermodynamic properties: `entropy_t`, `enthalpy_t`, `internal_energy_t`, `cp_t`,
  `chem_potential_water_t`, `chem_potential_relative_t`, `dilution_coefficient_t`.
- Gibbs functions: `gibbs` (seawater) and `gibbs_ice` (ice), total derivative order at most two.
- Freezing (air-free seawater): `t_freezing`, `ct_freezing`.
- Ice: `rho_ice`.
- Stability: `n_squared` (one pair of bottles) and `n_squared_profile` (a profile, result `Profile(n2, p_mid)`).

`__version__` gives the version of the library.

## Errors and number types

An error raises an exception. The package does not return a status code.

- `Teos10Error`: the base class of the calculation errors.
- `InvalidInputError`: an input is out of its domain. It is also a `ValueError`.
- `NoValueError`: the function has no value at the input. It is also an `ArithmeticError`.
- `NoConvergenceError`: an iteration did not converge. It is also an `ArithmeticError`.
- `LibraryNotFoundError`: an `OSError`. The ctypes layer raises it when the shared library is missing.

Each `Teos10Error` has the attributes `code`, `kind`, `kind_name`, `position`, `field` and `reason`.
`n_squared_profile` raises `ValueError` when its input sequences have different lengths.

The functions accept Python numbers and return Python floats.
An unsuffixed function calculates in f64.
An `_f32` twin rounds its floating inputs to f32 and calculates in f32.
Python promotes its f32 result exactly to a float.

## Accuracy

The functions give the same bits as the Rust crate.
Tests replay 4134 fixture rows for each float type through the Python package.
The Rust crate is validated against high-precision Gibbs-function references and the `gsw` Python package.
The [validation report](https://github.com/ricemath/ricemath-teos10/blob/main/docs/validation-report.json)
covers 37 functions and gives the maximum error of each function.
The [Python document](https://github.com/ricemath/ricemath-teos10/blob/main/docs/python.md) gives more data.

## Rust core

The package calls the Rust crate [ricemath-teos10](https://crates.io/crates/ricemath-teos10).
The Python code has no formulas of its own.

## Licence

`MIT OR Apache-2.0`
