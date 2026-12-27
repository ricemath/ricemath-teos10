# Fortran module

**Languages:** [Rust](https://github.com/ricemath/ricemath-teos10/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-teos10/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-teos10/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-teos10/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-teos10/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-teos10/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-teos10/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-teos10/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-teos10/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-teos10/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-teos10/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-teos10/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-teos10/blob/main/cobol/README.md)

`ricemath_teos10` is a Fortran 2018 module. It gives you the TEOS-10 functions for seawater: density, sound speed, freezing point, heat content, stability and more. You give it salt content, temperature and pressure. It gives you the result, or an error code that says what was wrong with your input. The module calls the C library of ricemath-teos10, so the numbers are the same as in every other language of the library. The home page is https://ricemath.com/teos10.

## Install

You need a Fortran compiler (gfortran 11 or later), [fpm](https://fpm.fortran-lang.org) and the C library `libricemath_teos10_capi`. Build the C library from a clone of the repository:

```sh
cargo build --release -p ricemath-teos10-capi
```

Then build and run the checked example with fpm. Tell the linker where the C library is:

```sh
cd fortran
lib=$PWD/../target/release
fpm run --example demo --flag "-std=f2018 -Wall" --link-flag "-L$lib -Wl,-rpath,$lib"
```

To use the module in your own fpm project, add the `fortran` folder as a path dependency and link with `ricemath_teos10_capi`.

## One complete example

```fortran
program demo
  use, intrinsic :: iso_c_binding
  use ricemath_teos10
  implicit none
  real(c_double) :: density
  integer :: status
  status = teos10_rho(35.0_c_double, 10.0_c_double, 100.0_c_double, density)
  if (status /= TEOS10_OK) then
    print '(2a)', 'error: ', teos10_error_kind_name(status)
    stop 1
  end if
  print '(a,f10.4)', 'rho = ', density
end program demo
```

It prints:

```text
rho = 1027.2748
```

The three inputs are Absolute Salinity 35 g/kg, Conservative Temperature 10 degrees C and sea pressure 100 dbar. The result is the density in kg/m3.

## How to use it

Each function is `teos10_<name>`. It is a function that returns an integer `status`. The result comes back in the last argument, which has `intent(out)`. For a function with many results (a profile), you give one array for each result.

- Use `real(c_double)` for double precision. Each function also has a single precision form with the ending `_f32` and `real(c_float)`.
- A function over a profile takes arrays `sa`, `ct` and `p` of the same size. The result arrays have one value less than the profile, because they hold one value for each pair of neighbour points. `p_mid` gives the pressure in the middle of each pair.
- The functions of the "rho" family also take a `measured` value (value, standard deviation, note) under the same name. You get a `measured` value back. Use `teos10_note_text` to read the note.

Units: Absolute Salinity `sa` and Reference Salinity `sr` are in g/kg. Practical Salinity `sp` has no unit. Temperatures `t`, `ct` and `pt` are in degrees C (ITS-90). Pressure `p` is sea pressure in dbar (absolute pressure minus 10.1325 dbar). Latitude is in degrees. Density is in kg/m3. Sound speed is in m/s. The stability `n2` is in 1/s2. Dynamic height is in m2/s2.

## Errors

Each function checks its inputs first. It returns `TEOS10_OK` (0) when it has a result. The other codes are:

| Code | Name | Meaning |
|---|---|---|
| 1 | `TEOS10_INVALID_INPUT` | An input is not valid: not a number, out of range, or an array of the wrong size. |
| 2 | `TEOS10_NO_VALUE` | The result is not finite or has no value. |
| 3 | `TEOS10_NO_CONVERGENCE` | A root search did not finish. |
| 4 | `TEOS10_NULL_POINTER` | An argument was missing. |
| 5 | `TEOS10_PANIC` | An internal fault was caught. It did not cross the call. |
| 6 | `TEOS10_UNKNOWN_ERROR` | An error that has no name. |
| 7 | `TEOS10_INVALID_STD_DEV` | A standard deviation is not valid. |
| 8 | `TEOS10_STD_DEV_UNAVAILABLE` | The function cannot give a standard deviation. |

`teos10_error_kind_name(status)` gives the name as text, for example `invalid_input`. When a call fails, the result arguments keep the value that you gave them. The program goes on: nothing stops it.

## Functions

All functions are in the module `ricemath_teos10`. Each has the form `status = teos10_<name>(inputs, result)`. The full description of each function, with its inputs and its units, is in [functions.md](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/functions.md).

| Group | Functions | Inputs | Result |
|---|---|---|---|
| Salinity | `sr_from_sp`, `sp_from_sr`, `sa_from_sp`, `sp_from_sa` | salinity (and `p`, longitude, latitude for `sa_from_sp`, `sp_from_sa`) | salinity in g/kg or unitless |
| Temperature | `pt_from_t`, `pt0_from_t`, `ct_from_t`, `t_from_ct`, `ct_from_pt`, `pt_from_ct`, `pot_enthalpy_from_pt` | `sa`, temperature, `p` | temperature in degrees C, or enthalpy in J/kg |
| Density of in-situ temperature | `rho_t`, `specvol_t`, `alpha_wrt_t`, `beta_const_t`, `kappa_t`, `kappa_const_t`, `sound_speed_t` | `sa`, `t`, `p` | kg/m3, m3/kg, 1/K, kg/g, 1/dbar, m/s |
| Density of Conservative Temperature | `rho`, `specvol`, `alpha`, `beta`, `sound_speed`, `sigma0` to `sigma4`, `enthalpy`, `internal_energy`, `kappa`, `alpha_on_beta`, `specvol_anom_standard`, `sa_from_rho`, `ct_maxdensity` | `sa`, `ct`, `p` | as above |
| Energy | `gibbs`, `entropy_t`, `enthalpy_t`, `internal_energy_t`, `cp_t`, `chem_potential_water_t`, `chem_potential_relative_t`, `dilution_coefficient_t`, `entropy_from_pt`, `pt_from_entropy`, `entropy_from_ct`, `ct_from_entropy`, `ct_first_derivatives`, `pt_first_derivatives` | `sa`, temperature, `p` | J/kg, J/(kg K) |
| Freezing | `t_freezing`, `ct_freezing`, `t_freezing_air`, `ct_freezing_air`, `t_freezing_dsa`, `t_freezing_dp`, `sa_freezing_from_t`, `sa_freezing_from_ct`, `pressure_freezing_ct`, `latentheat_melting`, `melting_ice_into_seawater`, `frazil_properties` | `sa`, `p`, saturation fraction for the `_air` forms | degrees C, g/kg, dbar, J/kg |
| Ice | `rho_ice`, `gibbs_ice`, `entropy_ice`, `enthalpy_ice`, `internal_energy_ice`, `cp_ice`, `specvol_ice`, `alpha_wrt_t_ice`, `kappa_t_ice`, `kappa_ice`, `sound_speed_ice`, `adiabatic_lapse_rate_ice`, `helmholtz_energy_ice`, `pt0_from_t_ice`, `pt_from_t_ice`, `t_from_pt0_ice` | `t`, `p` | kg/m3, J/kg, m/s and others |
| Stability | `n_squared`, `n_squared_profile`, `turner_angle`, `stability_ratio`, `turner_profile`, `grav` | two points, or arrays `sa`, `ct`, `p` | 1/s2, degrees, no unit |
| Geostrophy | `coriolis`, `geo_strf_dyn_height_trapz`, `geo_strf_montgomery_trapz`, `geostrophic_velocity` | latitude, or arrays `sa`, `ct`, `p` and `p_ref` | 1/s, m2/s2, m/s |

### Profile functions

`n_squared_profile`, `turner_profile`, `geo_strf_dyn_height_trapz` and `geo_strf_montgomery_trapz` take a whole cast. Give at least two points. `p` must rise from point to point. For the two geostrophy functions, `p_ref` is the reference pressure in dbar and it must lie inside the profile. A function of the profile returns `TEOS10_INVALID_INPUT` when an array is too short, when the arrays differ in size, or when `p_ref` is outside the profile.

```fortran
real(c_double) :: sa(3), ct(3), p(3), n2(2), pm(2)
sa = [34.0_c_double, 35.0_c_double, 35.5_c_double]
ct = [20.0_c_double, 10.0_c_double, 5.0_c_double]
p  = [0.0_c_double, 100.0_c_double, 200.0_c_double]
status = teos10_n_squared_profile(sa, ct, p, 9.81_c_double, n2, pm)
```

With `print '(i0,2es14.6,2f8.1)', status, n2, pm` the output is:

```text
0  2.839426E-04  1.089795E-04    50.0   150.0
```

The status is 0. `n2` holds the stability of each pair in 1/s2, and `pm` holds the middle pressure of each pair in dbar.

### Numbers with an uncertainty

A `measured` value holds a `value` and a `std_dev`. Call the same function name with `measured` arguments, and you get a `measured` result. When a result is close to the limit of the model, `note` is `TEOS10_NOTE_NEAR_LIMIT`. When the library cannot give a standard deviation, it returns `TEOS10_STD_DEV_UNAVAILABLE`.

## Function reference

Each section below gives the plain words of the function and its Fortran call. The inputs come first and the results last. Units are in the list above. The text for each function is the same as on the [functions page](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/functions.md).

### chem_potential_relative_t

**In plain words:** Tells you the chemical potential of the salt relative to the water.

Fortran: `status = teos10_chem_potential_relative_t(sa, t, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### chem_potential_water_t

**In plain words:** Tells you the chemical potential of the water itself in seawater.

Fortran: `status = teos10_chem_potential_water_t(sa, t, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### dilution_coefficient_t

**In plain words:** Tells you how the chemical potential of the water changes when you add salt.

Fortran: `status = teos10_dilution_coefficient_t(sa, t, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### ct_from_pt

**In plain words:** Changes potential temperature into Conservative Temperature. Use Conservative Temperature when you track heat in the ocean.

Fortran: `status = teos10_ct_from_pt(sa, pt, out)`. The last argument is the result (the last arguments, for a function with several results).

### ct_from_t

**In plain words:** Changes the temperature that you measure into Conservative Temperature.

Fortran: `status = teos10_ct_from_t(sa, t, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### pot_enthalpy_from_pt

**In plain words:** Tells you the heat content of water at the sea surface, from its potential temperature. You need it as a step towards Conservative Temperature.

Fortran: `status = teos10_pot_enthalpy_from_pt(sa, pt, out)`. The last argument is the result (the last arguments, for a function with several results).

### pt_from_ct

**In plain words:** Changes Conservative Temperature into potential temperature.

Fortran: `status = teos10_pt_from_ct(sa, ct, out)`. The last argument is the result (the last arguments, for a function with several results).

### t_from_ct

**In plain words:** Changes Conservative Temperature back into the temperature that a thermometer reads at a given depth.

Fortran: `status = teos10_t_from_ct(sa, ct, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### alpha

**In plain words:** Tells you how much the water expands when its Conservative Temperature rises.

Fortran: `status = teos10_alpha(sa, ct, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### beta

**In plain words:** Tells you how much the water shrinks when you add salt and keep Conservative Temperature constant.

Fortran: `status = teos10_beta(sa, ct, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### rho

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

Fortran: `status = teos10_rho(sa, ct, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### sigma0

**In plain words:** Tells you the density that the water would have at the surface, minus 1000 kg/m^3. Oceanographers use it to see which water floats on which.

Fortran: `status = teos10_sigma0(sa, ct, out)`. The last argument is the result (the last arguments, for a function with several results).

### sound_speed

**In plain words:** Tells you how fast sound travels in the water.

Fortran: `status = teos10_sound_speed(sa, ct, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### specvol

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills.

Fortran: `status = teos10_specvol(sa, ct, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### alpha_wrt_t

**In plain words:** Tells you how much the water expands when it gets warmer.

Fortran: `status = teos10_alpha_wrt_t(sa, t, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### beta_const_t

**In plain words:** Tells you how much the water shrinks when you add salt.

Fortran: `status = teos10_beta_const_t(sa, t, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### kappa_const_t

**In plain words:** Tells you how much the water shrinks when you squeeze it at a constant temperature.

Fortran: `status = teos10_kappa_const_t(sa, t, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### kappa_t

**In plain words:** Tells you how much the water shrinks when you squeeze it fast, so that no heat flows in or out.

Fortran: `status = teos10_kappa_t(sa, t, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### rho_t

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

Fortran: `status = teos10_rho_t(sa, t, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### sound_speed_t

**In plain words:** Tells you how fast sound travels in the water. You need it for sonar and for acoustic work.

Fortran: `status = teos10_sound_speed_t(sa, t, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### specvol_t

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills. It is the inverse of density.

Fortran: `status = teos10_specvol_t(sa, t, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### cp_t

**In plain words:** Tells you how much heat 1 kg of water takes in to warm up by 1 degree at a constant pressure.

Fortran: `status = teos10_cp_t(sa, t, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### enthalpy_t

**In plain words:** Tells you the heat content of the water at its pressure.

Fortran: `status = teos10_enthalpy_t(sa, t, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### entropy_t

**In plain words:** Tells you the entropy of the water. Entropy is a measure of the heat that the water cannot turn into work.

Fortran: `status = teos10_entropy_t(sa, t, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### internal_energy_t

**In plain words:** Tells you the energy that is stored inside the water, without the work of the pressure.

Fortran: `status = teos10_internal_energy_t(sa, t, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### ct_freezing

**In plain words:** Tells you the freezing point of seawater as a Conservative Temperature.

Fortran: `status = teos10_ct_freezing(sa, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### t_freezing

**In plain words:** Tells you the temperature at which seawater starts to freeze. You need it to know if sea water is near ice.

Fortran: `status = teos10_t_freezing(sa, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### gibbs

**In plain words:** Gives the Gibbs energy of seawater, or one of its rates of change. You need it when you want a property that has no function of its own.

Fortran: `status = teos10_gibbs(ns, nt, np, sa, t, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### gibbs_ice

**In plain words:** Gives the Gibbs energy of ice, or one of its rates of change. You need it for a property of ice that has no function of its own.

Fortran: `status = teos10_gibbs_ice(nt, np, t, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### rho_ice

**In plain words:** Tells you the density of ice. You need it to know how much ice floats above the water.

Fortran: `status = teos10_rho_ice(t, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### pt_from_t

**In plain words:** Tells you what temperature a water parcel would have if you moved it, without heat exchange, to another pressure. You need it to compare water from different depths.

Fortran: `status = teos10_pt_from_t(sa, t, p, p_ref, out)`. The last argument is the result (the last arguments, for a function with several results).

### pt0_from_t

**In plain words:** Tells you what temperature a water parcel would have at the sea surface. You need it to compare water from different depths.

Fortran: `status = teos10_pt0_from_t(sa, t, p, out)`. The last argument is the result (the last arguments, for a function with several results).

### sa_from_sp

**In plain words:** Changes the salinity that an instrument reports into Absolute Salinity, when you know the local anomaly. Most other functions of this library need Absolute Salinity.

Fortran: `status = teos10_sa_from_sp(sp, delta_sa, out)`. The last argument is the result (the last arguments, for a function with several results).

### sp_from_sa

**In plain words:** Changes Absolute Salinity into the salinity that an instrument reports, when you know the local anomaly.

Fortran: `status = teos10_sp_from_sa(sa, delta_sa, out)`. The last argument is the result (the last arguments, for a function with several results).

### sp_from_sr

**In plain words:** Changes Reference Salinity back into the salinity that an instrument reports.

Fortran: `status = teos10_sp_from_sr(sr, out)`. The last argument is the result (the last arguments, for a function with several results).

### sr_from_sp

**In plain words:** Changes the salinity that an instrument reports into Reference Salinity, a value in g/kg.

Fortran: `status = teos10_sr_from_sp(sp, out)`. The last argument is the result (the last arguments, for a function with several results).

### n_squared

**In plain words:** Tells you how stable the layering of the water is between two measurements. A positive number means stable layers.

Fortran: `status = teos10_n_squared(sa1, ct1, p1, sa2, ct2, p2, grav, out)`. The last argument is the result (the last arguments, for a function with several results).

### n_squared_profile

**In plain words:** Gives the stability for a whole column of measurements in one call. You need it for a full profile from a ship or a float.

Fortran: `status = teos10_n_squared_profile(sa, ct, p, grav, n2, p_mid)`. The last argument is the result (the last arguments, for a function with several results).

### Functions that Fortran cannot offer

Not in this language: gibbs_u, gibbs_propagate. You get the same result under the name `teos10_gibbs` with `measured` arguments (the function `teos10_gibbs_m`): it gives the value, the standard deviation, the correlations and the gradient.

## Release notes

- 0.1.2: the Fortran module has every function of the C library, with replay checks against the Rust results, error tests and tests of numbers with an uncertainty. This page is new.

## Bulk call: one call for a whole column

`use ricemath_teos10_bulk`, then `code = teos10_bulk('rho', inputs, out, status)`. `inputs(row,
column)` has one column for each input of the function, `out` and `status` have one value for
each row. The module makes one C call for all rows. A bad row has NaN in `out` and its code in
`status`; a good row has status 0 and the bits of the plain function. Pass `constant` (a logical
array, one flag for each column) to use only the first value of a column for every row.

### Statistics in the bulk call

`teos10_bulk` has one more optional argument, `stats` (a `teos10_bulk_stats`), and then the C
library also calculates the statistics of the results in the same pass; Fortran calculates none.
A call with no `stats` works as before. Make the statistics with
`call teos10_bulk_stats_init(stats, limits=[...], hist_low=, hist_high=, bins=, group_ids=, n_groups=)`
(every argument is optional). The fields are `summary` (`count`, `failed`, `mean`, `m2`,
`min_row`, `min_value`, `max_row`, `max_value`), `below` and `at_or_above` (one for each limit),
`hist_counts`, `hist_below`, `hist_above`, `groups` (one summary for each group) and `first_row`.
A failed row is counted in `failed` and left out of the other statistics. `first_row` is the row
number of the next call, so a file in chunks keeps its row numbers over the chunks.
`code = teos10_bulk_stats_merge(a, b)` adds `b` to `a` (for the parts of a split run); the code
is `TEOS10_BULK_STATS_MISMATCH` (11) for other limits, edges or groups and `TEOS10_BULK_STATS_BAD`
(12) for a bad histogram or group number. `teos10_summary_merge` joins two summaries.

```fortran
call teos10_bulk_stats_init(stats, limits=[1027.0_c_double])
code = teos10_bulk('rho', inputs, out, status, stats=stats)
print *, stats%summary%count, stats%summary%failed, stats%below(1)
```

## Technical notes

The Fortran checks cover replay against the Rust results, errors and numbers with an uncertainty. The tools/gate.sh script builds and runs them.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
