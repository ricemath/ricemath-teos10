# Python binding

## Install

Install the platform wheel from PyPI:

```sh
pip install pyrmathteos10
```

The wheel supports CPython 3.11 and later (abi3). `.github/workflows/wheels.yml`
builds wheels for Linux x86_64 and aarch64 (manylinux), macOS x86_64 and arm64
(macOS 11 and later), and Windows amd64. A wheel has no runtime dependency. It
holds the compiled module `pyrmathteos10._native_pyo3` and the Python files of
the ctypes layer. Then import the package:

```python
import pyrmathteos10 as rm
```

To build the wheel from source, you need Rust, Cargo and maturin. Run this
command from the `python/` folder of the repository:

```sh
maturin build --release --locked --out ../target/wheels
```

## First call

A plain call takes numbers and gives a number. This program calculates the in-situ density of seawater at SA = 35 g/kg, 10 °C and 1000 dbar.

```python
import pyrmathteos10 as rm

print(f"rho_t: {rm.rho_t(35.0, 10.0, 1000.0):.6f}")
```

```text
rho_t: 1031.305621
```

## Status

Python binding parts 1 to 4 are complete: loading and errors, all functions,
fixture replay, and threads with this checked example. The import package is
`pyrmathteos10`. The wheel uses the compiled pyo3 module `pyrmathteos10._native_pyo3`
(abi3, CPython 3.11 and later), built by maturin.

## pyo3 module and ctypes layer

`import pyrmathteos10` imports `pyrmathteos10._native_pyo3` when it is present (the
installed wheel holds it) and takes every public function, the error classes,
`Profile` and `__version__` from it. When the compiled module cannot be imported
(for example a source checkout on `PYTHONPATH`), the package uses the ctypes
layer over the C library instead. Both give the same public names, signatures,
error classes and result bits; the fixture replay runs through each of them.

## ctypes vs pyo3 call overhead

A ctypes call converts each argument and the error-detail struct through
`ctypes` and then checks the status in Python; a pyo3 call converts the floats
in compiled code and calls the Rust crate directly. For one scalar call such as
`rho(35.0, 10.0, 1000.0)` the pyo3 module was about 25 % faster on one Linux x86_64 box (16.2 µs vs
21.1 µs per call with timeit); the
per-call Python overhead is a large part of the time. To
measure it on a machine:

```sh
python3 -m timeit -s "import pyrmathteos10 as rm" "rm.rho(35.0, 10.0, 1000.0)"
```

Run it once with the installed wheel (pyo3) and once with `PYTHONPATH=python`
and `RICEMATH_TEOS10_LIB` set (ctypes).

## Why ctypes

`python/pyrmathteos10` is pure Python over the C library, with no formulas
of its own. It uses only the Python standard library at runtime. Users need
no compiler to call an already-built shared library; building that library
from this checkout requires Rust and Cargo. There is no Python extension to
compile. Tests use pytest, and lint checks use ruff.

## Setup

From the repository root, build the shared C library:

```sh
cargo build --release -p ricemath-teos10-capi
```

Expose the package on the Python import path:

```sh
export PYTHONPATH=python
python3 python/examples/example.py
```

The ctypes loader tries `RICEMATH_TEOS10_LIB`, then `_lib/` next to `_native.py`,
then `target/release` relative to this checkout. It selects
`libricemath_teos10_capi.so` on Linux, `libricemath_teos10_capi.dylib` on macOS,
and `ricemath_teos10_capi.dll` on Windows. To select another library, set its
path before importing, while keeping `python/` on the import path:

```sh
RICEMATH_TEOS10_LIB=/absolute/path/to/libricemath_teos10_capi.so PYTHONPATH=python python3 python/examples/example.py
```

`RICEMATH_TEOS10_LIB` selects the library; `PYTHONPATH` locates the Python
package. An explicit missing library raises `LibraryNotFoundError` rather
than falling back to another library.

## API

| Function | Inputs |
|---|---|
| `t_freezing_air` | `sa`, `p`, `saturation_fraction` |
| `t_freezing_air_f32` | `sa`, `p`, `saturation_fraction` |
| `ct_freezing_air` | `sa`, `p`, `saturation_fraction` |
| `ct_freezing_air_f32` | `sa`, `p`, `saturation_fraction` |


Import with `import pyrmathteos10 as rm`. Unsuffixed functions compute
in f64. Their `_f32` twins round floating inputs to f32 and compute in f32;
both return Python floats (an f32 result is promoted exactly). Integer Gibbs
derivative orders come first, then floating inputs in C order. Scalar calls
return a float; errors raise exceptions instead of returning a status code.

`sa`, `sr` and `delta_sa` use g/kg; `sp` is dimensionless Practical Salinity.
`t`, `ct` and surface `pt` use degrees C (ITS-90); `ct` is Conservative
Temperature. Sea pressures `p` and `p_ref` use dbar (absolute pressure minus
10.1325 dbar); Gibbs pressure derivatives are per Pa. `grav` uses m/s² and
is supplied by the caller. Salinity anomalies are caller-supplied; no atlas
is included. Freezing is for air-free seawater. Gibbs total order is at most
two. The C API describes input domains and validation order.

The C column gives the f64 function; the f32 C twin appends `_f32`.
Python arguments follow the [C API table](c-api.md#names-arguments-and-units),
with output and detail pointers omitted. The profile additionally omits `n`.

| Python function | C function | Result unit | Python f32 twin |
|---|---|---|---|
| `sr_from_sp` | `rm_teos10_sr_from_sp` | g/kg | `sr_from_sp_f32` |
| `sp_from_sr` | `rm_teos10_sp_from_sr` | dimensionless | `sp_from_sr_f32` |
| `sa_from_sp` | `rm_teos10_sa_from_sp` | g/kg | `sa_from_sp_f32` |
| `sp_from_sa` | `rm_teos10_sp_from_sa` | dimensionless | `sp_from_sa_f32` |
| `pt_from_t` | `rm_teos10_pt_from_t` | °C at `p_ref` | `pt_from_t_f32` |
| `pt0_from_t` | `rm_teos10_pt0_from_t` | °C at 0 dbar | `pt0_from_t_f32` |
| `rho_t` | `rm_teos10_rho_t` | kg/m³ | `rho_t_f32` |
| `specvol_t` | `rm_teos10_specvol_t` | m³/kg | `specvol_t_f32` |
| `alpha_wrt_t` | `rm_teos10_alpha_wrt_t` | 1/K | `alpha_wrt_t_f32` |
| `beta_const_t` | `rm_teos10_beta_const_t` | g/kg per K | `beta_const_t_f32` |
| `kappa_t` | `rm_teos10_kappa_t` | 1/Pa (isentropic) | `kappa_t_f32` |
| `kappa_const_t` | `rm_teos10_kappa_const_t` | 1/Pa (isothermal) | `kappa_const_t_f32` |
| `sound_speed_t` | `rm_teos10_sound_speed_t` | m/s | `sound_speed_t_f32` |
| `gibbs` | `rm_teos10_gibbs` | J/kg / ((g/kg)^ns K^nt Pa^np) | `gibbs_f32` |
| `pot_enthalpy_from_pt` | `rm_teos10_pot_enthalpy_from_pt` | J/kg | `pot_enthalpy_from_pt_f32` |
| `ct_from_pt` | `rm_teos10_ct_from_pt` | °C | `ct_from_pt_f32` |
| `pt_from_ct` | `rm_teos10_pt_from_ct` | °C | `pt_from_ct_f32` |
| `ct_from_t` | `rm_teos10_ct_from_t` | °C | `ct_from_t_f32` |
| `t_from_ct` | `rm_teos10_t_from_ct` | °C | `t_from_ct_f32` |
| `rho` | `rm_teos10_rho` | kg/m³ | `rho_f32` |
| `specvol` | `rm_teos10_specvol` | m³/kg | `specvol_f32` |
| `alpha` | `rm_teos10_alpha` | 1/K (with respect to CT) | `alpha_f32` |
| `beta` | `rm_teos10_beta` | kg/g (at fixed CT) | `beta_f32` |
| `sound_speed` | `rm_teos10_sound_speed` | m/s | `sound_speed_f32` |
| `sigma0` | `rm_teos10_sigma0` | kg/m³ (density at 0 dbar minus 1000) | `sigma0_f32` |
| `entropy_t` | `rm_teos10_entropy_t` | J/(kg K) | `entropy_t_f32` |
| `enthalpy_t` | `rm_teos10_enthalpy_t` | J/kg | `enthalpy_t_f32` |
| `internal_energy_t` | `rm_teos10_internal_energy_t` | J/kg | `internal_energy_t_f32` |
| `cp_t` | `rm_teos10_cp_t` | J/(kg K) | `cp_t_f32` |
| `chem_potential_water_t` | `rm_teos10_chem_potential_water_t` | J/g | `chem_potential_water_t_f32` |
| `chem_potential_relative_t` | `rm_teos10_chem_potential_relative_t` | J/g | `chem_potential_relative_t_f32` |
| `dilution_coefficient_t` | `rm_teos10_dilution_coefficient_t` | J/g | `dilution_coefficient_t_f32` |
| `t_freezing` | `rm_teos10_t_freezing` | °C (air-free) | `t_freezing_f32` |
| `ct_freezing` | `rm_teos10_ct_freezing` | °C (air-free CT) | `ct_freezing_f32` |
| `rho_ice` | `rm_teos10_rho_ice` | kg/m³ | `rho_ice_f32` |
| `gibbs_ice` | `rm_teos10_gibbs_ice` | J/kg / (K^nt Pa^np) | `gibbs_ice_f32` |
| `n_squared` | `rm_teos10_n_squared` | 1/s² | `n_squared_f32` |
| `n_squared_profile` | `rm_teos10_n_squared_profile` | `n2`: 1/s²; `p_mid`: dbar | `n_squared_profile_f32` |
| `coriolis` | `rm_teos10_coriolis` | 1/s | `coriolis_f32` |
| `geostrophic_velocity` | `rm_teos10_geostrophic_velocity` | m/s | `geostrophic_velocity_f32` |
| `geo_strf_dyn_height_trapz` | `rm_teos10_geo_strf_dyn_height_trapz` | m²/s² | `geo_strf_dyn_height_trapz_f32` |
| `geo_strf_montgomery_trapz` | `rm_teos10_geo_strf_montgomery_trapz` | m²/s² | `geo_strf_montgomery_trapz_f32` |
| `frazil_ratios_adiabatic` | `rm_teos10_frazil_ratios_adiabatic` | g/kg per °C, g/kg per Pa and °C per Pa | `frazil_ratios_adiabatic_f32` |
| `frazil_properties` | `rm_teos10_frazil_properties` | g/kg, °C and kg/kg | `frazil_properties_f32` |
| `frazil_properties_potential` | `rm_teos10_frazil_properties_potential` | g/kg, °C and kg/kg | `frazil_properties_potential_f32` |

| Other public name | Meaning |
|---|---|
| `Profile` | Frozen result with `n2` and `p_mid` tuples. |
| `Teos10Error` | Base exception for C status errors. |
| `InvalidInputError` | Kind 1; also a `ValueError`. |
| `NoValueError` | Kind 2; also an `ArithmeticError`. |
| `NoConvergenceError` | Kind 3; also an `ArithmeticError`. |
| `NearLimitWarning` | A `UserWarning` for an uncertain input near its limit or a corner. |
| `UncertainResult` | A result with more than one uncertain field; `unavailable` maps a field to its reason. |
| `LibraryNotFoundError` | An `OSError` when the shared library is missing. |
| `__version__` | Version string returned by the C library. |

More functions, with the same argument rules as the table above:

| Python function | C function | Result unit | Python f32 twin |
|---|---|---|---|
| `alpha_on_beta` | `rm_teos10_alpha_on_beta` | g/kg per K | `alpha_on_beta_f32` |
| `specvol_anom_standard` | `rm_teos10_specvol_anom_standard` | m³/kg | `specvol_anom_standard_f32` |
| `dynamic_enthalpy` | `rm_teos10_dynamic_enthalpy` | J/kg | `dynamic_enthalpy_f32` |
| `sa_from_rho` | `rm_teos10_sa_from_rho` | g/kg | `sa_from_rho_f32` |
| `ct_maxdensity` | `rm_teos10_ct_maxdensity` | °C | `ct_maxdensity_f32` |
| `t_freezing_dsa` | `rm_teos10_t_freezing_dsa` | K kg/g | `t_freezing_dsa_f32` |
| `t_freezing_dp` | `rm_teos10_t_freezing_dp` | K/Pa | `t_freezing_dp_f32` |
| `latentheat_melting` | `rm_teos10_latentheat_melting` | J/kg | `latentheat_melting_f32` |
| `pot_enthalpy_ice_freezing` | `rm_teos10_pot_enthalpy_ice_freezing` | J/kg | `pot_enthalpy_ice_freezing_f32` |
| `ct_freezing_first_derivatives` | `rm_teos10_ct_freezing_first_derivatives` | °C per g/kg and °C per dbar | `ct_freezing_first_derivatives_f32` |
| `melting_ice_sa_ct_ratio` | `rm_teos10_melting_ice_sa_ct_ratio` | g/kg per °C | `melting_ice_sa_ct_ratio_f32` |
| `melting_ice_equilibrium_sa_ct_ratio` | `rm_teos10_melting_ice_equilibrium_sa_ct_ratio` | g/kg per °C | `melting_ice_equilibrium_sa_ct_ratio_f32` |
| `melting_ice_into_seawater` | `rm_teos10_melting_ice_into_seawater` | g/kg and °C | `melting_ice_into_seawater_f32` |
| `turner_angle` | `rm_teos10_turner_angle` | ° | `turner_angle_f32` |
| `stability_ratio` | `rm_teos10_stability_ratio` | dimensionless | `stability_ratio_f32` |
| `enthalpy_ice` | `rm_teos10_enthalpy_ice` | J/kg | `enthalpy_ice_f32` |
| `entropy_ice` | `rm_teos10_entropy_ice` | J/(kg K) | `entropy_ice_f32` |
| `internal_energy_ice` | `rm_teos10_internal_energy_ice` | J/kg | `internal_energy_ice_f32` |
| `cp_ice` | `rm_teos10_cp_ice` | J/(kg K) | `cp_ice_f32` |
| `specvol_ice` | `rm_teos10_specvol_ice` | m^3/kg | `specvol_ice_f32` |
| `alpha_wrt_t_ice` | `rm_teos10_alpha_wrt_t_ice` | 1/K | `alpha_wrt_t_ice_f32` |
| `kappa_t_ice` | `rm_teos10_kappa_t_ice` | 1/Pa | `kappa_t_ice_f32` |
| `kappa_ice` | `rm_teos10_kappa_ice` | 1/Pa | `kappa_ice_f32` |
| `pt0_from_t_ice` | `rm_teos10_pt0_from_t_ice` | degrees C | `pt0_from_t_ice_f32` |
| `sound_speed_ice` | `rm_teos10_sound_speed_ice` | m/s | `sound_speed_ice_f32` |
| `adiabatic_lapse_rate_ice` | `rm_teos10_adiabatic_lapse_rate_ice` | K/Pa | `adiabatic_lapse_rate_ice_f32` |
| `pressure_coefficient_ice` | `rm_teos10_pressure_coefficient_ice` | Pa/K | `pressure_coefficient_ice_f32` |
| `helmholtz_energy_ice` | `rm_teos10_helmholtz_energy_ice` | J/kg | `helmholtz_energy_ice_f32` |
| `chem_potential_water_ice` | `rm_teos10_chem_potential_water_ice` | J/kg | `chem_potential_water_ice_f32` |
| `pt_from_t_ice` | `rm_teos10_pt_from_t_ice` | degrees C | `pt_from_t_ice_f32` |
| `t_from_pt0_ice` | `rm_teos10_t_from_pt0_ice` | degrees C | `t_from_pt0_ice_f32` |
| `sigma1` | `rm_teos10_sigma1` | kg/m^3 | `sigma1_f32` |
| `sigma2` | `rm_teos10_sigma2` | kg/m^3 | `sigma2_f32` |
| `sigma3` | `rm_teos10_sigma3` | kg/m^3 | `sigma3_f32` |
| `sigma4` | `rm_teos10_sigma4` | kg/m^3 | `sigma4_f32` |
| `entropy_from_pt` | `rm_teos10_entropy_from_pt` | J/(kg K) | `entropy_from_pt_f32` |
| `entropy_from_ct` | `rm_teos10_entropy_from_ct` | J/(kg K) | `entropy_from_ct_f32` |
| `pt_from_entropy` | `rm_teos10_pt_from_entropy` | degrees C | `pt_from_entropy_f32` |
| `ct_from_entropy` | `rm_teos10_ct_from_entropy` | degrees C | `ct_from_entropy_f32` |
| `ct_from_enthalpy` | `rm_teos10_ct_from_enthalpy` | degrees C | `ct_from_enthalpy_f32` |
| `ct_first_derivatives` | `rm_teos10_ct_first_derivatives` | K per (g/kg) and K per K | `ct_first_derivatives_f32` |
| `pt_first_derivatives` | `rm_teos10_pt_first_derivatives` | K per (g/kg) and K per K | `pt_first_derivatives_f32` |
| `ct_first_derivatives_wrt_t` | `rm_teos10_ct_first_derivatives_wrt_t` | K per (g/kg), K per K and K per Pa | `ct_first_derivatives_wrt_t_f32` |

`n_squared_profile(sa, ct, p, grav)` and its f32 twin accept sequences of
salinity, CT and pressure. Input sequences must have equal lengths and at
least two bottles with increasing pressures. They return `Profile(n2, p_mid)`:
`n2` contains adjacent-bottle N² in 1/s², and `p_mid` contains arithmetic
midpoint pressures in dbar. Both tuples have one fewer value than the inputs.
The wrapper allocates and owns its C buffers. Unequal input lengths raise
Python `ValueError`; C validation failures raise `Teos10Error` subclasses.
No partial profile is returned on failure.

Each `Teos10Error` has `code`, `kind`, `kind_name`, `position`, `field`, and
`reason`. `code` is the C status; `kind` is its low byte and `kind_name` its
name. A known zero-based C argument position is encoded as
`code = kind + 256 * (position + 1)`. Otherwise `position` is `None`.
`field` is the core field name and `reason` is the error text, copied from
that call. Negative `sa` in `rho_t` gives code 257, kind 1, position 0 and
field `sa`; invalid Gibbs orders give code 1, field `order` and no position.
Other C status kinds use the base `Teos10Error`.

## Uncertain numbers

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-teos10/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side.

Plain calls do not change. This section is for a reader who has a measured number with a standard deviation (std_dev) and wants the std_dev of the result.

A function takes a number that has the attributes `nominal` and `std_dev` in the place of a plain number. The call has the same name. The result is an object of the same type. Its `nominal` is the plain result and its `std_dev` is the std_dev that follows from the std_dev of the input. This program shows the plain call and the uncertain call side by side. The class `Measured` is a small class for this page; use the class of your own package of uncertain numbers instead. The library imports no such package.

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

Read the result with these rules:

- The std_dev of the result has the unit of the result (here kg/m^3). The std_dev of an input has the unit of that input. For a temperature it is a difference: 0.1 here means 0.1 °C, a difference of temperature, not a temperature.
- Near a limit of an input or a corner of the valid range the function still gives the result, and it warns with `NearLimitWarning`, the near_limit warning. A std_dev near such a point can be too small or too large.
- A function with more than one output returns an `UncertainResult`. When the std_dev of one field is not available at the point, that field is `None` and the field `unavailable` maps its name to the reason.
- A function that takes an array (a batch function such as `n_squared_profile`) does not take an uncertain number. It raises `TypeError`, the type error for batch arrays. Pass plain numbers.
- A std_dev of 0 is an exact input. A negative, infinite or NaN std_dev raises `Teos10Error` with the field `std_dev`.
- When two inputs come from one measured number, the correlation is kept if the class has a `covariance(other)` method.

### How it works

Each scalar function also takes objects with the number attributes `nominal` and `std_dev`, mixed
with plain numbers, under the same name. The package does not import any package of uncertain
numbers. The plain call is tried first; only an argument that is not a number is then checked for
the two attributes. The C `_propagate` function gives the value, the gradient and the notes; the
result is value + sum of g[i] * (x[i] - x[i].nominal), made with the operators of the caller's
objects, so shared inputs keep their correlation. Two inputs whose type has a
`covariance(other)` method are passed with their correlation matrix. A std_dev of 0 is an exact
input; a negative, infinite or NaN std_dev raises `Teos10Error` that names `std_dev`. Near a limit
or a corner the function warns with `NearLimitWarning` and returns the full result. A function with
several outputs returns an `UncertainResult`; an unavailable field is `None` and its reason is in
`unavailable`. An uncertain number in an array input raises `TypeError`.

## Threads

The C library holds no shared mutable state; see
[Caller-owned error details](c-api.md#caller-owned-error-details). Each call
has its own output buffers and detail struct. The library retains no detail
pointer and stores no error data between calls. Python copies error fields
into the exception for that call. ctypes releases the Python lock during
calls through `CDLL`, so C calls can run concurrently on different threads.

`python/tests/test_threads.py` runs all scalar fixture calls in f64 and f32
four times with eight workers and compares exact bits and error class, code
and field with serial calls. It also checks both profile twins and repeatedly
interleaves negative-salinity and invalid-order errors on separate workers.
The fixture thread test must finish in under 20 seconds.

## Equal bits

`python/tests/test_replay.py` replays 4134 rows for each precision, covering
all 37 scalar functions, through the public Python API. It decodes the native
Rust results named by `RICEMATH_TEOS10_RESULTS`, compares successful f64 bits
(including exactly promoted f32 results), and checks error codes and fields.
It rejects missing rows, missing functions and changed outcomes. These are
the same fixture inputs used to validate the Rust core; this proves wrapper
agreement, not an additional accuracy bound. The profile has no fixture rows;
separate tests compare it with adjacent two-bottle calls. No decimal tolerance
replaces the bit comparisons.

## Example

[`python/examples/example.py`](../python/examples/example.py) uses SP = 35,
`delta_sa = 0`, in-situ temperature 10 °C and sea pressure 1000 dbar, then
shows a negative-salinity error. Run it with the setup above. It formats f64
with 15 significant digits and f32 with seven, matching the C example.
`python/tests/test_example.py`, run by the gate, checks the script output
against this captured output and against the C document:

<!-- expected output of python/examples/example.py -->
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

## Freezing with dissolved air

### t_freezing_air

Plain call: `rm.t_freezing_air(sa, p, 1.0)`.

**In plain words:** Tells you the freezing point of seawater that holds dissolved air. Plain call: `t_freezing_air(sa, p, 1.0)` for fully air-saturated water. With fraction 0 you get `t_freezing`.

`sa` is Absolute Salinity in g/kg and `p` is sea pressure in dbar. Both must be finite and nonnegative. The third input is a finite saturation fraction from 0 to 1. The result is in degrees C.

The air lowering is a linear approximation through 2.4 mK at zero salinity and 1.9 mK at 35.16504 g/kg. It has no pressure term. Fraction 0 preserves the air-free result.

Invalid input raises `InvalidInputError`; undefined results raise `NoValueError`; failed iteration raises `NoConvergenceError`.

Options: pass any fraction from 0 to 1. `t_freezing_air_f32` computes in single precision.

```python
import pyrmathteos10 as rm
print(f"{rm.t_freezing_air(35.16504, 0.0, 1.0):.12f}")
```

```text
-1.921014315441
```

### ct_freezing_air

Plain call: `rm.ct_freezing_air(sa, p, 1.0)`.

**In plain words:** The same freezing point as a Conservative Temperature. Plain call: `ct_freezing_air(sa, p, 1.0)`.

`sa` is Absolute Salinity in g/kg and `p` is sea pressure in dbar. Both must be finite and nonnegative. The third input is a finite saturation fraction from 0 to 1. The result is in degrees C.

The air lowering is a linear approximation through 2.4 mK at zero salinity and 1.9 mK at 35.16504 g/kg. It has no pressure term. Fraction 0 preserves the air-free result.

Invalid input raises `InvalidInputError`; undefined results raise `NoValueError`; failed iteration raises `NoConvergenceError`.

Options: pass any fraction from 0 to 1. `ct_freezing_air_f32` computes in single precision.

```python
import pyrmathteos10 as rm
print(f"{rm.ct_freezing_air(35.16504, 0.0, 1.0):.12f}")
```

```text
-1.918431173806
```

