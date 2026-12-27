# Math::RiceMath::Teos10, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-teos10/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-teos10/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-teos10/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-teos10/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-teos10/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-teos10/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-teos10/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-teos10/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-teos10/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-teos10/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-teos10/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-teos10/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-teos10/blob/main/cobol/README.md)

Math::RiceMath::Teos10 is the Perl module of the library `ricemath-teos10`.

ricemath-teos10 is a library for people who work with seawater. It turns a few measurements into useful numbers. You give it the salt content, the temperature and the depth of the water. It tells you, for example, how heavy the water is, how fast sound travels in it and at what temperature it freezes. Ocean scientists, ship designers and sonar engineers need these numbers. The numbers follow TEOS-10, the international standard for seawater. Example: you measure water at a depth of 1000 m with a salinity of 35 g/kg and a temperature of 10 degrees C. The library tells you that one cubic metre of it weighs about 1031 kg.

## Install

Install the C library from a prebuilt release archive or from a system package.
Download a prebuilt archive from <https://github.com/ricemath/ricemath-teos10/releases>.
Set `RICEMATH_TEOS10_LIB` to the shared library file, or install the library for your system.
Install the Perl module from CPAN with this command:

```sh
cpanm Math::RiceMath::Teos10
```

See the [CPAN module page](https://metacpan.org/pod/Math::RiceMath::Teos10).
You can also build the module from a repository checkout.

- You need Perl 5.20 or newer.
- You need the module FFI::Platypus 2.x. It is the only runtime dependency that Perl does not include.
- You need Rust and Cargo to build the C library that the module calls.
- The module runs on Linux (`.so`), macOS (`.dylib`) and Windows (a DLL).

From the root of the checkout, build the library and run the example:

```sh
cargo build --release -p ricemath-teos10-capi
perl -Iperl/lib perl/examples/example.pl
```

The module looks for the library in this order: the file that `RICEMATH_TEOS10_LIB` names, then `target/release/libricemath_teos10_capi.so` in the checkout (`.dylib` on macOS). The first function call loads the library. If you install the module, set an absolute path before the first call. On Windows, point the variable at the DLL.

```sh
RICEMATH_TEOS10_LIB=/absolute/path/to/libricemath_teos10_capi.so perl -Iperl/lib perl/examples/example.pl
```

To install the Perl files, run `perl Makefile.PL`, `make`, `make test` and `make install` in `perl/`.

Import line: `use Math::RiceMath::Teos10 qw(rho_t);`. The module exports nothing by default. You can also call a function by its full name, for example `Math::RiceMath::Teos10::rho_t(...)`.

## Quick start

The first program gets five results and then catches one error. It is the file [`perl/examples/example.pl`](https://github.com/ricemath/ricemath-teos10/blob/main/perl/examples/example.pl). The printed digits show the results; they are not a limit of accuracy.

```perl
package main;

use 5.020;
use strict;
use warnings;
use Carp                   qw(croak);
use Math::RiceMath::Teos10 qw(sa_from_sp rho_t ct_from_t t_freezing rho_ice);

my $sa = sa_from_sp( 35, 0 );
printf "Absolute Salinity: %.5f g/kg\n",     $sa;
printf "Density: %.6f kg/m^3\n",             rho_t( $sa, 10, 1000 );
printf "Conservative Temperature: %.6f C\n", ct_from_t( $sa, 10, 1000 );
printf "Freezing temperature: %.6f C\n",     t_freezing( $sa, 1000 );
printf "Ice density: %.6f kg/m^3\n",         rho_ice( -10, 0 );

my $ok = eval { rho_t( -1, 10, 1000 ); 1; };
if ( !$ok ) {
    my $error = $@;
    croak $error if !ref $error || !$error->isa("Math::RiceMath::Teos10::Error::InvalidInput");
    printf "Caught %s: field=%s, position=%d\n", $error->kind_name, $error->field, $error->position;
}

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
Absolute Salinity: 35.16504 g/kg
Density: 1031.432763 kg/m^3
Conservative Temperature: 9.869017 C
Freezing temperature: -2.683306 C
Ice density: 918.165770 kg/m^3
Caught invalid_input: field=sa, position=0
```

The second program shows an error. A profile call with one point gives an `InvalidInput` object. The program prints its fields.

```perl
use strict;
use warnings;
use Math::RiceMath::Teos10 qw(n_squared_profile);

my @n2;
my @p_mid;
my $ok = eval { n_squared_profile( [35], [10], [100], 9.8, \@n2, \@p_mid ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "%s: field=%s, position=%d, status=%d\n",
        $error->kind_name, $error->field, $error->position, $error->status;
    print $error->reason, "\n";
}
```

```text
invalid_input: field=sa, position=0, status=257
must contain at least two bottles
```

## Functions

Nothing is exported by default. Import selected functions with
`use Math::RiceMath::Teos10 qw(rho_t);`, or call their fully qualified names.
Unsuffixed names compute in f64; `_f32` twins round floating inputs to f32 and
compute in f32. Both return Perl numbers. Gibbs orders are unsigned integers.

Arguments in the table are positional. `sa`, `sr`, `delta_sa` and `sa_f` use
g/kg; `sp` is dimensionless Practical Salinity. `rho` uses kg/m³. `t`, `ct`,
`pt`, `pt0` and `t_ih` use degrees C (ITS-90); `ct` is Conservative Temperature,
`pt` and `pt0` refer to zero sea pressure, and `t_ih` is the ice temperature.
`p`, `p_ref`, and profile midpoint pressures use sea pressure in dbar (absolute
pressure minus 10.1325 dbar). Pressure derivatives are per Pa. `entropy` uses
J/(kg K), `h` uses J/kg, `w_ih` is an ice mass fraction, `lat` is latitude in
degrees, and `z` is height in metres (negative below sea level). `grav` uses m/s².
Salinity anomaly and profile gravity come from the caller; there is no anomaly
atlas. Freezing functions describe air-free seawater. Gibbs total order is at
most two. Accepted input ranges follow the Rust functions, not every physically
possible state. Scalar results are numbers; array results are array references.

Each function in the table below is called with positional arguments. A name in the first column that links to a section has its own section after the table. The other functions follow the same rules: read the table row for their arguments and units.

| Function | f32 twin | Arguments | Result (units) |
|---|---|---|---|
| [`rho`](#rho) | `rho_f32` | `sa, ct, p` | kg/m³ |
| [`specvol`](#specvol) | `specvol_f32` | `sa, ct, p` | m³/kg |
| [`alpha`](#alpha) | `alpha_f32` | `sa, ct, p` | 1/K (with respect to CT) |
| [`beta`](#beta) | `beta_f32` | `sa, ct, p` | kg/g (at fixed CT) |
| [`sound_speed`](#sound_speed) | `sound_speed_f32` | `sa, ct, p` | m/s |
| `enthalpy` | `enthalpy_f32` | `sa, ct, p` | J/kg |
| `internal_energy` | `internal_energy_f32` | `sa, ct, p` | J/kg |
| `kappa` | `kappa_f32` | `sa, ct, p` | 1/Pa (isentropic) |
| `alpha_on_beta` | `alpha_on_beta_f32` | `sa, ct, p` | (g/kg)/K |
| `specvol_anom_standard` | `specvol_anom_standard_f32` | `sa, ct, p` | m³/kg |
| `dynamic_enthalpy` | `dynamic_enthalpy_f32` | `sa, ct, p` | J/kg |
| [`sigma0`](#sigma0) | `sigma0_f32` | `sa, ct` | kg/m³ (density at 0 dbar minus 1000) |
| `sigma1` | `sigma1_f32` | `sa, ct` | Potential density anomaly at 1000 dbar, kg/m³ |
| `sigma2` | `sigma2_f32` | `sa, ct` | Potential density anomaly at 2000 dbar, kg/m³ |
| `sigma3` | `sigma3_f32` | `sa, ct` | Potential density anomaly at 3000 dbar, kg/m³ |
| `sigma4` | `sigma4_f32` | `sa, ct` | Potential density anomaly at 4000 dbar, kg/m³ |
| `pressure_freezing_ct` | `pressure_freezing_ct_f32` | `sa, ct` | dbar |
| `sa_from_rho` | `sa_from_rho_f32` | `rho, ct, p` | g/kg |
| `ct_maxdensity` | `ct_maxdensity_f32` | `sa, p` | °C |
| [`t_freezing`](#t_freezing) | `t_freezing_f32` | `sa, p` | °C (air-free) |
| [`ct_freezing`](#ct_freezing) | `ct_freezing_f32` | `sa, p` | °C (air-free CT) |
| `t_freezing_dsa` | `t_freezing_dsa_f32` | `sa, p` | K/(g/kg) |
| `t_freezing_dp` | `t_freezing_dp_f32` | `sa, p` | K/Pa |
| `latentheat_melting` | `latentheat_melting_f32` | `sa, p` | J/kg |
| `melting_ice_equilibrium_sa_ct_ratio` | `melting_ice_equilibrium_sa_ct_ratio_f32` | `sa, p` | (g/kg)/K |
| `ct_freezing_first_derivatives` | `ct_freezing_first_derivatives_f32` | `sa, p` | Array reference `[CT_SA, CT_p]`, K/(g/kg) and K/Pa |
| `pot_enthalpy_ice_freezing` | `pot_enthalpy_ice_freezing_f32` | `sa, p` | J/kg |
| `coriolis` | `coriolis_f32` | `lat` | 1/s |
| `geostrophic_velocity` | `geostrophic_velocity_f32` | `strf_a, strf_b, distance, lat` | m/s |
| `geo_strf_dyn_height_trapz` | `geo_strf_dyn_height_trapz_f32` | `sa, ct, p, p_ref` | Array reference, one value for each level, m^2/s^2 |
| `geo_strf_montgomery_trapz` | `geo_strf_montgomery_trapz_f32` | `sa, ct, p, p_ref` | Array reference, one value for each level, m^2/s^2 |
| `sa_freezing_from_t` | `sa_freezing_from_t_f32` | `t, p` | g/kg |
| `melting_ice_sa_ct_ratio` | `melting_ice_sa_ct_ratio_f32` | `sa, ct, p, t_ih` | (g/kg)/K |
| `melting_ice_into_seawater` | `melting_ice_into_seawater_f32` | `sa, ct, p, w_ih, t_ih` | Array reference `[sa_f, ct_f]`, g/kg and °C |
| `sa_freezing_from_ct` | `sa_freezing_from_ct_f32` | `ct, p` | g/kg |
| [`n_squared`](#n_squared) | `n_squared_f32` | `sa1, ct1, p1, sa2, ct2, p2, grav` | 1/s² |
| [`n_squared_profile`](#n_squared_profile) | `n_squared_profile_f32` | `sa, ct, p, grav, n2, p_mid` | Writes `n2` (1/s²), `p_mid` (dbar); returns undef |
| `turner_angle` | `turner_angle_f32` | `sa1, ct1, p1, sa2, ct2, p2` | degrees |
| `stability_ratio` | `stability_ratio_f32` | `sa1, ct1, p1, sa2, ct2, p2` | dimensionless |
| `turner_profile` | `turner_profile_f32` | `sa, ct, p, tu, rsubrho, p_mid` | Writes `tu` (degrees), `rsubrho` (dimensionless), `p_mid` (dbar); returns undef |
| `grav` | `grav_f32` | `lat, z` | m/s² |
| [`pt_from_t`](#pt_from_t) | `pt_from_t_f32` | `sa, t, p, p_ref` | °C at `p_ref` |
| [`pt0_from_t`](#pt0_from_t) | `pt0_from_t_f32` | `sa, t, p` | °C at 0 dbar |
| [`sr_from_sp`](#sr_from_sp) | `sr_from_sp_f32` | `sp` | g/kg |
| [`sp_from_sr`](#sp_from_sr) | `sp_from_sr_f32` | `sr` | dimensionless |
| [`sa_from_sp`](#sa_from_sp) | `sa_from_sp_f32` | `sp, delta_sa` | g/kg |
| [`sp_from_sa`](#sp_from_sa) | `sp_from_sa_f32` | `sa, delta_sa` | dimensionless |
| `entropy_from_pt` | `entropy_from_pt_f32` | `sa, pt` | J/(kg K) |
| [`pot_enthalpy_from_pt`](#pot_enthalpy_from_pt) | `pot_enthalpy_from_pt_f32` | `sa, pt` | J/kg |
| [`ct_from_pt`](#ct_from_pt) | `ct_from_pt_f32` | `sa, pt` | °C |
| `ct_first_derivatives` | `ct_first_derivatives_f32` | `sa, pt` | Array reference `[CT_SA, CT_pt]`, K/(g/kg) and K/K |
| `entropy_from_ct` | `entropy_from_ct_f32` | `sa, ct` | J/(kg K) |
| [`pt_from_ct`](#pt_from_ct) | `pt_from_ct_f32` | `sa, ct` | °C |
| `pt_first_derivatives` | `pt_first_derivatives_f32` | `sa, ct` | Array reference `[pt_SA, pt_CT]`, K/(g/kg) and K/K |
| `pt_from_entropy` | `pt_from_entropy_f32` | `sa, entropy` | °C |
| `ct_from_entropy` | `ct_from_entropy_f32` | `sa, entropy` | °C |
| [`ct_from_t`](#ct_from_t) | `ct_from_t_f32` | `sa, t, p` | °C |
| [`t_from_ct`](#t_from_ct) | `t_from_ct_f32` | `sa, ct, p` | °C |
| `ct_first_derivatives_wrt_t` | `ct_first_derivatives_wrt_t_f32` | `sa, t, p` | Array reference `[CT_SA, CT_t, CT_p]`, K/(g/kg), K/K and K/Pa |
| `ct_from_enthalpy` | `ct_from_enthalpy_f32` | `sa, h, p` | °C; `h` in J/kg |
| [`gibbs`](#gibbs) | `gibbs_f32` | `ns, nt, np, sa, t, p` | J/kg / ((g/kg)^ns K^nt Pa^np) |
| [`gibbs_ice`](#gibbs_ice) | `gibbs_ice_f32` | `nt, np, t, p` | J/kg / (K^nt Pa^np) |
| `pt_from_t_ice` | `pt_from_t_ice_f32` | `t, p, p_ref` | °C |
| `t_from_pt0_ice` | `t_from_pt0_ice_f32` | `pt0, p` | °C |
| [`chem_potential_water_t`](#chem_potential_water_t) | `chem_potential_water_t_f32` | `sa, t, p` | J/g |
| [`chem_potential_relative_t`](#chem_potential_relative_t) | `chem_potential_relative_t_f32` | `sa, t, p` | J/g |
| [`dilution_coefficient_t`](#dilution_coefficient_t) | `dilution_coefficient_t_f32` | `sa, t, p` | J/g |
| [`rho_t`](#rho_t) | `rho_t_f32` | `sa, t, p` | kg/m³ |
| [`specvol_t`](#specvol_t) | `specvol_t_f32` | `sa, t, p` | m³/kg |
| [`alpha_wrt_t`](#alpha_wrt_t) | `alpha_wrt_t_f32` | `sa, t, p` | 1/K |
| [`beta_const_t`](#beta_const_t) | `beta_const_t_f32` | `sa, t, p` | kg/g |
| [`kappa_t`](#kappa_t) | `kappa_t_f32` | `sa, t, p` | 1/Pa (isentropic) |
| [`kappa_const_t`](#kappa_const_t) | `kappa_const_t_f32` | `sa, t, p` | 1/Pa (isothermal) |
| [`sound_speed_t`](#sound_speed_t) | `sound_speed_t_f32` | `sa, t, p` | m/s |
| [`entropy_t`](#entropy_t) | `entropy_t_f32` | `sa, t, p` | J/(kg K) |
| [`enthalpy_t`](#enthalpy_t) | `enthalpy_t_f32` | `sa, t, p` | J/kg |
| [`internal_energy_t`](#internal_energy_t) | `internal_energy_t_f32` | `sa, t, p` | J/kg |
| [`cp_t`](#cp_t) | `cp_t_f32` | `sa, t, p` | J/(kg K) |
| [`rho_ice`](#rho_ice) | `rho_ice_f32` | `t, p` | kg/m³ |
| `entropy_ice` | `entropy_ice_f32` | `t, p` | J/(kg K) |
| `enthalpy_ice` | `enthalpy_ice_f32` | `t, p` | J/kg |
| `internal_energy_ice` | `internal_energy_ice_f32` | `t, p` | J/kg |
| `cp_ice` | `cp_ice_f32` | `t, p` | J/(kg K) |
| `specvol_ice` | `specvol_ice_f32` | `t, p` | m³/kg |
| `alpha_wrt_t_ice` | `alpha_wrt_t_ice_f32` | `t, p` | 1/K |
| `kappa_t_ice` | `kappa_t_ice_f32` | `t, p` | 1/Pa (isothermal) |
| `pt0_from_t_ice` | `pt0_from_t_ice_f32` | `t, p` | °C |
| `kappa_ice` | `kappa_ice_f32` | `t, p` | 1/Pa (isentropic) |
| `sound_speed_ice` | `sound_speed_ice_f32` | `t, p` | m/s |
| `adiabatic_lapse_rate_ice` | `adiabatic_lapse_rate_ice_f32` | `t, p` | K/Pa |
| `pressure_coefficient_ice` | `pressure_coefficient_ice_f32` | `t, p` | Pa/K |
| `helmholtz_energy_ice` | `helmholtz_energy_ice_f32` | `t, p` | J/kg |
| `chem_potential_water_ice` | `chem_potential_water_ice_f32` | `t, p` | J/kg |

Profile calls take three input array references with equal length of at least
two. Preallocate each output array with one fewer element. The input arrays are
preserved, including in f32 calls; outputs are filled in place and the function
returns undef. Pressures must increase. If a later pair fails, earlier outputs
remain written. `n_squared_profile` takes caller-supplied gravity;
`turner_profile` writes Turner angles, stability ratios and midpoint pressures.

### `gibbs`

- **In plain words:** Gives the Gibbs energy of seawater, or one of its rates of change. You need it when you want a property that has no function of its own.

- **Call:** `Math::RiceMath::Teos10::gibbs( ns, nt, np, sa, t, p )`, or `gibbs( ns, nt, np, sa, t, p )` after you import it. Single precision: `gibbs_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ns` | unsigned integer | count | how many times to take the rate of change with respect to salinity, temperature and pressure. | Whole numbers; `ns + nt + np` is at most 2. |
| `nt` | unsigned integer | count | how many times to take the rate of change with respect to salinity, temperature and pressure. | Whole numbers; `ns + nt + np` is at most 2. |
| `np` | unsigned integer | count | how many times to take the rate of change with respect to salinity, temperature and pressure. | Whole numbers; `ns + nt + np` is at most 2. |
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | number | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: J/kg / ((g/kg)^ns K^nt Pa^np). The Gibbs energy in J/kg, or the chosen rate of change.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: `ns + nt + np` is more than 2; an input is not a finite number; `sa` or `p` is below 0; `sa` is 0 and `ns` is 1 or more; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(gibbs);
printf "%.6e\n", gibbs( 0, 0, 1, 35.16504, 10, 1000 );
```

```text
9.695251e-04
```

- **Method:** It sums the terms of the TEOS-10 Gibbs polynomial and takes the requested derivative.

### `pt_from_t`

- **In plain words:** Tells you what temperature a water parcel would have if you moved it, without heat exchange, to another pressure. You need it to compare water from different depths.

- **Call:** `Math::RiceMath::Teos10::pt_from_t( sa, t, p, p_ref )`, or `pt_from_t( sa, t, p, p_ref )` after you import it. Single precision: `pt_from_t_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | number | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |
| `p_ref` | number | dbar | reference sea pressure in dbar. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: °C at `p_ref`. Potential temperature in degrees C.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa` is below 0, or `p` is below 0, or `p_ref` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(pt_from_t);
printf "%.6f\n", pt_from_t( 35.16504, 10, 1000, 0 );
```

```text
9.879149
```

- **Method:** It keeps entropy constant and finds the temperature with a Newton search.

### `pt0_from_t`

- **In plain words:** Tells you what temperature a water parcel would have at the sea surface. You need it to compare water from different depths.

- **Call:** `Math::RiceMath::Teos10::pt0_from_t( sa, t, p )`, or `pt0_from_t( sa, t, p )` after you import it. Single precision: `pt0_from_t_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | number | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: °C at 0 dbar. Potential temperature at sea pressure 0, in degrees C.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(pt0_from_t);
printf "%.6f\n", pt0_from_t( 35.16504, 10, 1000 );
```

```text
9.879149
```

- **Method:** It calls `pt_from_t` with a reference pressure of 0.

### `pot_enthalpy_from_pt`

- **In plain words:** Tells you the heat content of water at the sea surface, from its potential temperature. You need it as a step towards Conservative Temperature.

- **Call:** `Math::RiceMath::Teos10::pot_enthalpy_from_pt( sa, pt )`, or `pot_enthalpy_from_pt( sa, pt )` after you import it. Single precision: `pot_enthalpy_from_pt_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `pt` | number | °C | potential temperature in degrees C. | Any finite number. |

- **Result:** A Perl number. Unit: J/kg. Potential enthalpy in J/kg.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa` is below 0; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(pot_enthalpy_from_pt);
printf "%.6f\n", pot_enthalpy_from_pt( 35.16504, 10 );
```

```text
39878.009331
```

- **Method:** It evaluates the Gibbs function and its temperature derivative at pressure 0.

### `ct_from_pt`

- **In plain words:** Changes potential temperature into Conservative Temperature. Use Conservative Temperature when you track heat in the ocean.

- **Call:** `Math::RiceMath::Teos10::ct_from_pt( sa, pt )`, or `ct_from_pt( sa, pt )` after you import it. Single precision: `ct_from_pt_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `pt` | number | °C | potential temperature in degrees C. | Any finite number. |

- **Result:** A Perl number. Unit: °C. Conservative Temperature in degrees C.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa` is below 0; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(ct_from_pt);
printf "%.6f\n", ct_from_pt( 35.16504, 10 );
```

```text
9.989812
```

- **Method:** It divides the potential enthalpy by a fixed heat capacity.

### `pt_from_ct`

- **In plain words:** Changes Conservative Temperature into potential temperature.

- **Call:** `Math::RiceMath::Teos10::pt_from_ct( sa, ct )`, or `pt_from_ct( sa, ct )` after you import it. Single precision: `pt_from_ct_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | number | °C | Conservative Temperature in degrees C. | Any finite number. |

- **Result:** A Perl number. Unit: °C. Potential temperature in degrees C.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(pt_from_ct);
printf "%.6f\n", pt_from_ct( 35.16504, 10 );
```

```text
10.010193
```

- **Method:** It solves the `ct_from_pt` relation for the potential temperature with a Newton search.

### `ct_from_t`

- **In plain words:** Changes the temperature that you measure into Conservative Temperature.

- **Call:** `Math::RiceMath::Teos10::ct_from_t( sa, t, p )`, or `ct_from_t( sa, t, p )` after you import it. Single precision: `ct_from_t_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | number | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: °C. Conservative Temperature in degrees C.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(ct_from_t);
printf "%.6f\n", ct_from_t( 35.16504, 10, 1000 );
```

```text
9.869017
```

- **Method:** It finds the potential temperature first, then converts it.

### `t_from_ct`

- **In plain words:** Changes Conservative Temperature back into the temperature that a thermometer reads at a given depth.

- **Call:** `Math::RiceMath::Teos10::t_from_ct( sa, ct, p )`, or `t_from_ct( sa, ct, p )` after you import it. Single precision: `t_from_ct_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | number | °C | Conservative Temperature in degrees C. | Any finite number. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: °C. In-situ temperature in degrees C.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(t_from_ct);
printf "%.6f\n", t_from_ct( 35.16504, 10, 1000 );
```

```text
10.131972
```

- **Method:** It finds the potential temperature first, then moves it to the pressure `p` with a Newton search.

### `rho_t`

- **In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

- **Call:** `Math::RiceMath::Teos10::rho_t( sa, t, p )`, or `rho_t( sa, t, p )` after you import it. Single precision: `rho_t_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | number | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: kg/m³. Density in kg/m^3.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(rho_t);
printf "%.6f\n", rho_t( 35.16504, 10, 1000 );
```

```text
1031.432763
```

- **Method:** It takes 1 divided by the first pressure derivative of the Gibbs function.

### `specvol_t`

- **In plain words:** Tells you how many cubic metres one kilogram of seawater fills. It is the inverse of density.

- **Call:** `Math::RiceMath::Teos10::specvol_t( sa, t, p )`, or `specvol_t( sa, t, p )` after you import it. Single precision: `specvol_t_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | number | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: m³/kg. Specific volume in m^3/kg.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(specvol_t);
printf "%.6e\n", specvol_t( 35.16504, 10, 1000 );
```

```text
9.695251e-04
```

- **Method:** It takes the first pressure derivative of the Gibbs function.

### `alpha_wrt_t`

- **In plain words:** Tells you how much the water expands when it gets warmer.

- **Call:** `Math::RiceMath::Teos10::alpha_wrt_t( sa, t, p )`, or `alpha_wrt_t( sa, t, p )` after you import it. Single precision: `alpha_wrt_t_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | number | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: 1/K. Thermal expansion coefficient in 1/K.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(alpha_wrt_t);
printf "%.6e\n", alpha_wrt_t( 35.16504, 10, 1000 );
```

```text
1.840798e-04
```

- **Method:** It divides a mixed temperature and pressure derivative of the Gibbs function by the specific volume.

### `beta_const_t`

- **In plain words:** Tells you how much the water shrinks when you add salt.

- **Call:** `Math::RiceMath::Teos10::beta_const_t( sa, t, p )`, or `beta_const_t( sa, t, p )` after you import it. Single precision: `beta_const_t_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | number | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: kg/g. Haline contraction coefficient in kg/g.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(beta_const_t);
printf "%.6e\n", beta_const_t( 35.16504, 10, 1000 );
```

```text
7.469102e-04
```

- **Method:** It divides a mixed salinity and pressure derivative of the Gibbs function by the specific volume, with a minus sign.

### `kappa_t`

- **In plain words:** Tells you how much the water shrinks when you squeeze it fast, so that no heat flows in or out.

- **Call:** `Math::RiceMath::Teos10::kappa_t( sa, t, p )`, or `kappa_t( sa, t, p )` after you import it. Single precision: `kappa_t_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | number | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: 1/Pa (isentropic). Isentropic compressibility in 1/Pa.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(kappa_t);
printf "%.6e\n", kappa_t( 35.16504, 10, 1000 );
```

```text
4.273962e-10
```

- **Method:** It combines three second derivatives of the Gibbs function.

### `kappa_const_t`

- **In plain words:** Tells you how much the water shrinks when you squeeze it at a constant temperature.

- **Call:** `Math::RiceMath::Teos10::kappa_const_t( sa, t, p )`, or `kappa_const_t( sa, t, p )` after you import it. Single precision: `kappa_const_t_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | number | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: 1/Pa (isothermal). Isothermal compressibility in 1/Pa.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(kappa_const_t);
printf "%.6e\n", kappa_const_t( 35.16504, 10, 1000 );
```

```text
4.297431e-10
```

- **Method:** It divides the second pressure derivative of the Gibbs function by the specific volume, with a minus sign.

### `sound_speed_t`

- **In plain words:** Tells you how fast sound travels in the water. You need it for sonar and for acoustic work.

- **Call:** `Math::RiceMath::Teos10::sound_speed_t( sa, t, p )`, or `sound_speed_t( sa, t, p )` after you import it. Single precision: `sound_speed_t_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | number | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: m/s. Sound speed in m/s.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(sound_speed_t);
printf "%.6f\n", sound_speed_t( 35.16504, 10, 1000 );
```

```text
1506.136080
```

- **Method:** It combines the specific volume with three second derivatives of the Gibbs function.

### `entropy_t`

- **In plain words:** Tells you the entropy of the water. Entropy is a measure of the heat that the water cannot turn into work.

- **Call:** `Math::RiceMath::Teos10::entropy_t( sa, t, p )`, or `entropy_t( sa, t, p )` after you import it. Single precision: `entropy_t_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | number | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: J/(kg K). Specific entropy in J/(kg K).

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(entropy_t);
printf "%.6f\n", entropy_t( 35.16504, 10, 1000 );
```

```text
141.680426
```

- **Method:** It takes the negative temperature derivative of the Gibbs function.

### `enthalpy_t`

- **In plain words:** Tells you the heat content of the water at its pressure.

- **Call:** `Math::RiceMath::Teos10::enthalpy_t( sa, t, p )`, or `enthalpy_t( sa, t, p )` after you import it. Single precision: `enthalpy_t_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | number | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: J/kg. Specific enthalpy in J/kg.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(enthalpy_t);
printf "%.6f\n", enthalpy_t( 35.16504, 10, 1000 );
```

```text
49111.998180
```

- **Method:** It subtracts the absolute temperature times the temperature derivative from the Gibbs function.

### `internal_energy_t`

- **In plain words:** Tells you the energy that is stored inside the water, without the work of the pressure.

- **Call:** `Math::RiceMath::Teos10::internal_energy_t( sa, t, p )`, or `internal_energy_t( sa, t, p )` after you import it. Single precision: `internal_energy_t_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | number | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: J/kg. Specific internal energy in J/kg.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(internal_energy_t);
printf "%.6f\n", internal_energy_t( 35.16504, 10, 1000 );
```

```text
39318.509584
```

- **Method:** It subtracts the pressure term from the specific enthalpy.

### `cp_t`

- **In plain words:** Tells you how much heat 1 kg of water takes in to warm up by 1 degree at a constant pressure.

- **Call:** `Math::RiceMath::Teos10::cp_t( sa, t, p )`, or `cp_t( sa, t, p )` after you import it. Single precision: `cp_t_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | number | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: J/(kg K). Isobaric heat capacity in J/(kg K).

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(cp_t);
printf "%.6f\n", cp_t( 35.16504, 10, 1000 );
```

```text
3963.592191
```

- **Method:** It multiplies the second temperature derivative of the Gibbs function by the absolute temperature, with a minus sign.

### `rho`

- **In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

- **Call:** `Math::RiceMath::Teos10::rho( sa, ct, p )`, or `rho( sa, ct, p )` after you import it. Single precision: `rho_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | number | °C | Conservative Temperature in degrees C. | Any finite number. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: kg/m³. Density in kg/m^3.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(rho);
printf "%.6f\n", rho( 35.16504, 10, 1000 );
```

```text
1031.407624
```

- **Method:** It converts to in-situ temperature, then takes 1 divided by the first pressure derivative of the Gibbs function.

### `specvol`

- **In plain words:** Tells you how many cubic metres one kilogram of seawater fills.

- **Call:** `Math::RiceMath::Teos10::specvol( sa, ct, p )`, or `specvol( sa, ct, p )` after you import it. Single precision: `specvol_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | number | °C | Conservative Temperature in degrees C. | Any finite number. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: m³/kg. Specific volume in m^3/kg.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(specvol);
printf "%.6e\n", specvol( 35.16504, 10, 1000 );
```

```text
9.695488e-04
```

- **Method:** It converts to in-situ temperature, then takes the first pressure derivative of the Gibbs function.

### `alpha`

- **In plain words:** Tells you how much the water expands when its Conservative Temperature rises.

- **Call:** `Math::RiceMath::Teos10::alpha( sa, ct, p )`, or `alpha( sa, ct, p )` after you import it. Single precision: `alpha_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | number | °C | Conservative Temperature in degrees C. | Any finite number. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: 1/K (with respect to CT). Thermal expansion coefficient in 1/K.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(alpha);
printf "%.6e\n", alpha( 35.16504, 10, 1000 );
```

```text
1.866869e-04
```

- **Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### `beta`

- **In plain words:** Tells you how much the water shrinks when you add salt and keep Conservative Temperature constant.

- **Call:** `Math::RiceMath::Teos10::beta( sa, ct, p )`, or `beta( sa, ct, p )` after you import it. Single precision: `beta_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, more than 0. |
| `ct` | number | °C | Conservative Temperature in degrees C. | Any finite number. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: kg/g (at fixed CT). Haline contraction coefficient in kg/g.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa` is 0 or below, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(beta);
printf "%.6e\n", beta( 35.16504, 10, 1000 );
```

```text
7.429593e-04
```

- **Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### `sound_speed`

- **In plain words:** Tells you how fast sound travels in the water.

- **Call:** `Math::RiceMath::Teos10::sound_speed( sa, ct, p )`, or `sound_speed( sa, ct, p )` after you import it. Single precision: `sound_speed_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | number | °C | Conservative Temperature in degrees C. | Any finite number. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: m/s. Sound speed in m/s.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(sound_speed);
printf "%.6f\n", sound_speed( 35.16504, 10, 1000 );
```

```text
1506.611164
```

- **Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### `sigma0`

- **In plain words:** Tells you the density that the water would have at the surface, minus 1000 kg/m^3. Oceanographers use it to see which water floats on which.

- **Call:** `Math::RiceMath::Teos10::sigma0( sa, ct )`, or `sigma0( sa, ct )` after you import it. Single precision: `sigma0_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `ct` | number | °C | Conservative Temperature in degrees C. | Any finite number. |

- **Result:** A Perl number. Unit: kg/m³ (density at 0 dbar minus 1000). Potential density anomaly in kg/m^3.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, or `sa` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(sigma0);
printf "%.6f\n", sigma0( 35.16504, 10 );
```

```text
26.952366
```

- **Method:** It calls `rho` at pressure 0 and subtracts 1000.

### `sr_from_sp`

- **In plain words:** Changes the salinity that an instrument reports into Reference Salinity, a value in g/kg.

- **Call:** `Math::RiceMath::Teos10::sr_from_sp( sp )`, or `sr_from_sp( sp )` after you import it. Single precision: `sr_from_sp_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sp` | number | none | Practical Salinity. It has no unit. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: g/kg. Reference Salinity in g/kg.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: `sp` is not a finite number or is below 0; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(sr_from_sp);
printf "%.6f\n", sr_from_sp( 35 );
```

```text
35.165040
```

- **Method:** It multiplies Practical Salinity by a fixed factor.

### `sp_from_sr`

- **In plain words:** Changes Reference Salinity back into the salinity that an instrument reports.

- **Call:** `Math::RiceMath::Teos10::sp_from_sr( sr )`, or `sp_from_sr( sr )` after you import it. Single precision: `sp_from_sr_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sr` | number | g/kg | Reference Salinity in g/kg. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: dimensionless. Practical Salinity, with no unit.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: `sr` is not a finite number or is below 0; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(sp_from_sr);
printf "%.6f\n", sp_from_sr( 35.16504 );
```

```text
35.000000
```

- **Method:** It divides Reference Salinity by a fixed factor.

### `sa_from_sp`

- **In plain words:** Changes the salinity that an instrument reports into Absolute Salinity, when you know the local anomaly. Most other functions of this library need Absolute Salinity.

- **Call:** `Math::RiceMath::Teos10::sa_from_sp( sp, delta_sa )`, or `sa_from_sp( sp, delta_sa )` after you import it. Single precision: `sa_from_sp_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sp` | number | none | Practical Salinity. It has no unit. | Any finite number, 0 or more. |
| `delta_sa` | number | g/kg | the Absolute Salinity Anomaly in g/kg. You supply it. | Any finite number. |

- **Result:** A Perl number. Unit: g/kg. Absolute Salinity in g/kg.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: `sp` is not a finite number or is below 0; `delta_sa` is not a finite number; the result is below 0; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(sa_from_sp);
printf "%.6f\n", sa_from_sp( 35, 0 );
```

```text
35.165040
```

- **Method:** It multiplies Practical Salinity by a fixed factor and adds the anomaly.

### `sp_from_sa`

- **In plain words:** Changes Absolute Salinity into the salinity that an instrument reports, when you know the local anomaly.

- **Call:** `Math::RiceMath::Teos10::sp_from_sa( sa, delta_sa )`, or `sp_from_sa( sa, delta_sa )` after you import it. Single precision: `sp_from_sa_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `delta_sa` | number | g/kg | the Absolute Salinity Anomaly in g/kg. You supply it. | Any finite number. |

- **Result:** A Perl number. Unit: dimensionless. Practical Salinity, with no unit.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: `sa` is not a finite number or is below 0; `delta_sa` is not a finite number; `sa - delta_sa` is below 0; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(sp_from_sa);
printf "%.6f\n", sp_from_sa( 35.16504, 0 );
```

```text
35.000000
```

- **Method:** It subtracts the anomaly and divides by a fixed factor.

### `chem_potential_water_t`

- **In plain words:** Tells you the chemical potential of the water itself in seawater.

- **Call:** `Math::RiceMath::Teos10::chem_potential_water_t( sa, t, p )`, or `chem_potential_water_t( sa, t, p )` after you import it. Single precision: `chem_potential_water_t_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `t` | number | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: J/g. Chemical potential in J/g.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(chem_potential_water_t);
printf "%.6f\n", chem_potential_water_t( 35.16504, 10, 1000 );
```

```text
6.860301
```

- **Method:** It combines the Gibbs function with its salinity derivative.

### `chem_potential_relative_t`

- **In plain words:** Tells you the chemical potential of the salt relative to the water.

- **Call:** `Math::RiceMath::Teos10::chem_potential_relative_t( sa, t, p )`, or `chem_potential_relative_t( sa, t, p )` after you import it. Single precision: `chem_potential_relative_t_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, more than 0. |
| `t` | number | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: J/g. Relative chemical potential in J/g.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa` is 0 or below, or `p` is below 0; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(chem_potential_relative_t);
printf "%.6f\n", chem_potential_relative_t( 35.16504, 10, 1000 );
```

```text
60.710440
```

- **Method:** It takes the salinity derivative of the Gibbs function.

### `dilution_coefficient_t`

- **In plain words:** Tells you how the chemical potential of the water changes when you add salt.

- **Call:** `Math::RiceMath::Teos10::dilution_coefficient_t( sa, t, p )`, or `dilution_coefficient_t( sa, t, p )` after you import it. Single precision: `dilution_coefficient_t_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, more than 0. |
| `t` | number | °C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: J/g. Dilution coefficient in J/g.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa` is 0 or below, or `p` is below 0; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(dilution_coefficient_t);
printf "%.6f\n", dilution_coefficient_t( 35.16504, 10, 1000 );
```

```text
73.765931
```

- **Method:** It combines the second salinity derivative of the Gibbs function with the salinity.

### `gibbs_ice`

- **In plain words:** Gives the Gibbs energy of ice, or one of its rates of change. You need it for a property of ice that has no function of its own.

- **Call:** `Math::RiceMath::Teos10::gibbs_ice( nt, np, t, p )`, or `gibbs_ice( nt, np, t, p )` after you import it. Single precision: `gibbs_ice_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nt` | unsigned integer | count | how many times to take the rate of change with respect to temperature and pressure. | Whole numbers; `nt + np` is at most 2. |
| `np` | unsigned integer | count | how many times to take the rate of change with respect to temperature and pressure. | Whole numbers; `nt + np` is at most 2. |
| `t` | number | °C | ice temperature in degrees C (ITS-90). | Any finite number. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: J/kg / (K^nt Pa^np). The Gibbs energy of ice in J/kg, or the chosen rate of change.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: `nt + np` is more than 2; `t` is not a finite number; `p` is not finite or is below 0; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(gibbs_ice);
printf "%.6f\n", gibbs_ice( 0, 0, -10, 0 );
```

```text
-12493.610104
```

- **Method:** It evaluates the IAPWS-06 Gibbs polynomial of ice Ih and its derivatives.

### `rho_ice`

- **In plain words:** Tells you the density of ice. You need it to know how much ice floats above the water.

- **Call:** `Math::RiceMath::Teos10::rho_ice( t, p )`, or `rho_ice( t, p )` after you import it. Single precision: `rho_ice_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | number | °C | ice temperature in degrees C (ITS-90). | Any finite number. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: kg/m³. Density in kg/m^3.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: `t` is not a finite number; `p` is not finite or is below 0; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(rho_ice);
printf "%.6f\n", rho_ice( -10, 0 );
```

```text
918.165770
```

- **Method:** It takes 1 divided by the first pressure derivative of the Gibbs function of ice.

### `t_freezing`

- **In plain words:** Tells you the temperature at which seawater starts to freeze. You need it to know if sea water is near ice.

- **Call:** `Math::RiceMath::Teos10::t_freezing( sa, p )`, or `t_freezing( sa, p )` after you import it. Single precision: `t_freezing_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: °C (air-free). Freezing temperature in degrees C.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: `sa` or `p` is not a finite number or is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(t_freezing);
printf "%.6f\n", t_freezing( 35.16504, 1000 );
```

```text
-2.683306
```

- **Method:** It finds the temperature at which the water and the ice have the same chemical potential, with a Newton search.

### `ct_freezing`

- **In plain words:** Tells you the freezing point of seawater as a Conservative Temperature.

- **Call:** `Math::RiceMath::Teos10::ct_freezing( sa, p )`, or `ct_freezing( sa, p )` after you import it. Single precision: `ct_freezing_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | number | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
| `p` | number | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** A Perl number. Unit: °C (air-free CT). Freezing Conservative Temperature in degrees C.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: `sa` or `p` is not a finite number or is below 0; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(ct_freezing);
printf "%.6f\n", ct_freezing( 35.16504, 1000 );
```

```text
-2.700707
```

- **Method:** It finds the freezing temperature, then converts it to Conservative Temperature.

### `n_squared`

- **In plain words:** Tells you how stable the layering of the water is between two measurements. A positive number means stable layers.

- **Call:** `Math::RiceMath::Teos10::n_squared( sa1, ct1, p1, sa2, ct2, p2, grav )`, or `n_squared( sa1, ct1, p1, sa2, ct2, p2, grav )` after you import it. Single precision: `n_squared_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa1` | number | g/kg | Absolute Salinity in g/kg at the upper and the lower point. | Finite numbers, more than 0. |
| `sa2` | number | g/kg | Absolute Salinity in g/kg at the upper and the lower point. | Finite numbers, more than 0. |
| `ct1` | number | °C | Conservative Temperature in degrees C at the two points. | Finite numbers. |
| `ct2` | number | °C | Conservative Temperature in degrees C at the two points. | Finite numbers. |
| `p1` | number | dbar | sea pressure in dbar at the two points. | `p1` is 0 or more, and `p2` is more than `p1`. |
| `p2` | number | dbar | sea pressure in dbar at the two points. | `p1` is 0 or more, and `p2` is more than `p1`. |
| `grav` | number | m/s² | gravity in m/s^2. | A finite number, more than 0. |

- **Result:** A Perl number. Unit: 1/s². The squared buoyancy frequency in 1/s^2.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: an input is not a finite number, `sa1` or `sa2` is 0 or below, `p1` is below 0, `p2` is not more than `p1`, or `grav` is 0 or below; the internal search for a temperature does not settle; or the result is too large for the number type. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(n_squared);
printf "%.6e\n", n_squared( 35.0, 10, 100, 35.1, 9, 200, 9.8 );
```

```text
2.365973e-05
```

- **Method:** It averages `alpha`, `beta` and density at the midpoint and multiplies by the changes of salinity and temperature.

### `n_squared_profile`

- **In plain words:** Gives the stability for a whole column of measurements in one call. You need it for a full profile from a ship or a float.

- **Call:** `Math::RiceMath::Teos10::n_squared_profile( sa, ct, p, grav, n2, p_mid )`, or `n_squared_profile( sa, ct, p, grav, n2, p_mid )` after you import it. Single precision: `n_squared_profile_f32` takes the same arguments, rounds each number to single precision (f32) and computes in f32.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sa` | array reference of numbers | g/kg | list of values | same length, at least 2; pressure increases |
| `ct` | array reference of numbers | °C | list of values | same length, at least 2; pressure increases |
| `p` | array reference of numbers | dbar | list of values | same length, at least 2; pressure increases |
| `grav` | number | m/s² | gravity in m/s^2. | A finite number, more than 0. |
| `n2` | array reference of numbers (output) | 1/s² | filled by the call | one place less than `sa`; fill it with zeros first |
| `p_mid` | array reference of numbers (output) | dbar | filled by the call | one place less than `sa`; fill it with zeros first |

- **Result:** Nothing (`undef`). Nothing. It writes the stability of each pair into `n2` and the middle pressure into `p_mid`. The function writes into the arrays that you pass.

- **Errors:** The call throws an object of the class `Math::RiceMath::Teos10::Error` or one of its subclasses (see [Errors](#errors)) when this is true: a list is too short or the lists have different lengths; or one pair fails like `n_squared`. The pairs before the failure stay written. Correct the input that the cause names. A call with the wrong number of arguments dies with a plain message.

- **Example:**

```perl
use Math::RiceMath::Teos10 qw(n_squared_profile);
my @sa = ( 35.0, 35.1, 35.2 );
my @ct = ( 10, 9, 8 );
my @p = ( 100, 200, 300 );
my @n2 = (0) x 2;
my @p_mid = (0) x 2;
n_squared_profile( \@sa, \@ct, \@p, 9.8, \@n2, \@p_mid );
printf "%.6e %.1f\n", $n2[$_], $p_mid[$_] for 0 .. 1;
```

```text
2.365973e-05 150.0
2.292747e-05 250.0
```

- **Method:** It calls `n_squared` for each pair of neighbouring points.

## Errors

A nonzero C status throws an object derived from
`Math::RiceMath::Teos10::Error`. Subclasses are `InvalidInput`, `NoValue`,
`NoConvergence`, `NullPointer`, `Panic`, and `UnknownError`, under that namespace.
`LibraryNotFound` means neither library path names an existing file. A wrong
argument count dies with a plain message; a missing symbol or a loader failure
can also produce a plain FFI error. Catch with `eval`, save `$@` immediately,
and check `ref` and `->isa` before reading error accessors, as in the example.

Objects stringify to `message`. Accessors `status`, `kind`, `kind_name`, `field`,
`reason`, and `position` retain C detail; `position` is zero-based or -1 if no C
argument is identified. It counts C arguments, including the profile length
argument omitted from the Perl call. The `set` bitmask tells which numeric
accessors are valid: `expected` (1), `found` (2), `index` (4), `expected_value`
(8), and `found_value` (16). Do not infer validity from a zero value.

| Class (under `Math::RiceMath::Teos10::Error`) | Meaning |
|---|---|
| `InvalidInput` | An input is outside its limits, or not a finite number. |
| `NoValue` | The function has no value for these inputs. |
| `NoConvergence` | An internal search did not settle. |
| `NullPointer` | The C library got a null pointer. |
| `Panic` | The C library stopped on an internal fault. |
| `UnknownError` | The C library gave a status that the module does not know. |
| `LibraryNotFound` | Neither library path names an existing file. |

## Number types

- Unsuffixed names (`rho_t`) compute in f64, the 64-bit floating-point number of Perl.
- Names with `_f32` (`rho_t_f32`) round each floating input to f32 and compute in f32. Both kinds give back Perl numbers.
- The orders `ns`, `nt` and `np` of `gibbs` and `gibbs_ice` are unsigned integers.
- A scalar result is a Perl number. A result with more than one value is an array reference.
- A profile call takes array references and fills output arrays in place.

## Accuracy

The Perl module has no formulas. It passes your numbers to the C library, which is the Rust library built for C. The Perl results come from that library.

The tests of the module replay stored test rows through the Perl calls, for f64 and for f32, and compare each result with the stored value. The Rust library is checked against high-precision references and against the `gsw` Python package. The [validation report](https://github.com/ricemath/ricemath-teos10/blob/main/docs/validation-report.json) gives the largest error of each function that it covers.


## Freezing with dissolved air

### t_freezing_air

Plain call: `t_freezing_air(sa, p, 1.0)`.

**In plain words:** Tells you the freezing point of seawater that holds dissolved air. Plain call: `t_freezing_air(sa, p, 1.0)` for fully air-saturated water. With fraction 0 you get `t_freezing`.

`sa` is Absolute Salinity in g/kg and `p` is sea pressure in dbar. Both must be finite and nonnegative. The third input is a finite saturation fraction from 0 to 1. The result is in degrees C.

The air lowering is a linear approximation through 2.4 mK at zero salinity and 1.9 mK at 35.16504 g/kg. It has no pressure term. Fraction 0 preserves the air-free result.

Invalid input throws `InvalidInput`; undefined results throw `NoValue`; failed iteration throws `NoConvergence`.

Options: pass any fraction from 0 to 1. `t_freezing_air_f32` computes in single precision.

| Function | C export |
|---|---|
| `t_freezing_air` | `rm_teos10_t_freezing_air` |
| `t_freezing_air_f32` | `rm_teos10_t_freezing_air_f32` |

```perl
use Math::RiceMath::Teos10 qw(t_freezing_air);
printf "%.12f\n", t_freezing_air(35.16504, 0, 1);
```

```text
-1.921014315441
```

### ct_freezing_air

Plain call: `ct_freezing_air(sa, p, 1.0)`.

**In plain words:** The same freezing point as a Conservative Temperature. Plain call: `ct_freezing_air(sa, p, 1.0)`.

`sa` is Absolute Salinity in g/kg and `p` is sea pressure in dbar. Both must be finite and nonnegative. The third input is a finite saturation fraction from 0 to 1. The result is in degrees C.

The air lowering is a linear approximation through 2.4 mK at zero salinity and 1.9 mK at 35.16504 g/kg. It has no pressure term. Fraction 0 preserves the air-free result.

Invalid input throws `InvalidInput`; undefined results throw `NoValue`; failed iteration throws `NoConvergence`.

Options: pass any fraction from 0 to 1. `ct_freezing_air_f32` computes in single precision.

| Function | C export |
|---|---|
| `ct_freezing_air` | `rm_teos10_ct_freezing_air` |
| `ct_freezing_air_f32` | `rm_teos10_ct_freezing_air_f32` |

```perl
use Math::RiceMath::Teos10 qw(ct_freezing_air);
printf "%.12f\n", ct_freezing_air(35.16504, 0, 1);
```

```text
-1.918431173806
```

### coriolis, geostrophic_velocity and the streamfunctions

Plain calls: `coriolis(lat)`, `geostrophic_velocity(strf_a, strf_b, distance, lat)`, `geo_strf_dyn_height_trapz(sa, ct, p, p_ref)` and `geo_strf_montgomery_trapz(sa, ct, p, p_ref)`. Each has an `_f32` form.

Inputs: `lat` in degrees, from -90 to 90. `strf_a` and `strf_b` in m^2/s^2. `distance` in m, more than 0. `sa` in g/kg, `ct` in degrees C and `p` in dbar are array references of equal length. `p_ref` is in dbar.

Results: `coriolis` gives 1/s. `geostrophic_velocity` gives m/s. The two streamfunctions give an array reference with one value in m^2/s^2 for each level.

Errors: an input that is not finite or is out of range throws `InvalidInput` and names its field. Arrays of unequal length throw `InvalidInput`.

```perl
use Math::RiceMath::Teos10 qw(coriolis geostrophic_velocity geo_strf_dyn_height_trapz);
printf "%.12e\n", coriolis(30);
printf "%.12e\n", geostrophic_velocity(1, 2, 1000, 30);
printf "%.12e %.12e %.12e\n", @{ geo_strf_dyn_height_trapz([35, 35, 35], [10, 8, 6], [0, 500, 1000], 1000) };
```

```text
7.292115000000e-05
1.371344253348e+01
1.004951076761e+01 4.497757337085e+00 0.000000000000e+00
```

Montgomery streamfunction of the same profile: 1.004951076761e+01, 9.526806933628e+00, 7.932930155254e+00.

### frazil_ratios_adiabatic

Plain call: `frazil_ratios_adiabatic(sa, p, w_ih)`.

**In plain words:** Tells you how salinity and temperature change when frazil ice forms in rising seawater.

`sa` is Absolute Salinity in g/kg and must be greater than zero. `p` is sea pressure in dbar. `w_ih` is the ice mass fraction. All inputs must be finite. The result is an array reference: `[dSA/dCT, dSA/dP, dCT/dP]`.

Invalid input throws `InvalidInput`; undefined results throw `NoValue`; failed iteration throws `NoConvergence`.

Options: `frazil_ratios_adiabatic_f32` computes in single precision.

| Function | C export |
|---|---|
| `frazil_ratios_adiabatic` | `rm_teos10_frazil_ratios_adiabatic` |
| `frazil_ratios_adiabatic_f32` | `rm_teos10_frazil_ratios_adiabatic_f32` |

```perl
use Math::RiceMath::Teos10 qw(frazil_ratios_adiabatic);
printf "%.12e %.12e %.12e\n", @{ frazil_ratios_adiabatic(35, 10, 0.01) };
```

```text
4.265989432196e-01 -3.186324657671e-08 -7.469133968366e-08
```

### frazil_properties

Plain call: `frazil_properties(sa_bulk, h_bulk, p)`.

**In plain words:** Finds the salinity, temperature and ice fraction of frazil from the bulk salinity and bulk enthalpy.

`sa_bulk` is bulk Absolute Salinity in g/kg and must be greater than zero. `h_bulk` is bulk enthalpy in J/kg. `p` is sea pressure in dbar. All inputs must be finite. The result is an array reference: `[SA, CT, w_ih]`, in g/kg, degrees C and mass fraction.

Invalid input throws `InvalidInput`; undefined results throw `NoValue`; failed iteration throws `NoConvergence`.

Options: `frazil_properties_f32` computes in single precision.

| Function | C export |
|---|---|
| `frazil_properties` | `rm_teos10_frazil_properties` |
| `frazil_properties_f32` | `rm_teos10_frazil_properties_f32` |

```perl
use Math::RiceMath::Teos10 qw(frazil_properties);
printf "%.12f %.12f %.12f\n", @{ frazil_properties(34.65, -10842.58911218056, 10) };
```

```text
35.000000000000 -1.914565265269 0.010000000000
```

### frazil_properties_potential

Plain call: `frazil_properties_potential(sa_bulk, h_pot_bulk, p)`.

**In plain words:** The same as `frazil_properties`, but the input is the bulk potential enthalpy.

`sa_bulk` is bulk Absolute Salinity in g/kg and must be greater than zero. `h_pot_bulk` is bulk potential enthalpy in J/kg. `p` is sea pressure in dbar. All inputs must be finite. The result is an array reference: `[SA, CT, w_ih]`.

Invalid input throws `InvalidInput`; undefined results throw `NoValue`; failed iteration throws `NoConvergence`.

Options: `frazil_properties_potential_f32` computes in single precision.

| Function | C export |
|---|---|
| `frazil_properties_potential` | `rm_teos10_frazil_properties_potential` |
| `frazil_properties_potential_f32` | `rm_teos10_frazil_properties_potential_f32` |

```perl
use Math::RiceMath::Teos10 qw(frazil_properties_potential);
printf "%.12f %.12f %.12f\n", @{ frazil_properties_potential(34.65, -10939.975897121746, 10) };
```

```text
35.000000000000 -1.914565265269 0.010000000000
```

## Uncertainty

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-teos10/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side.

Plain calls do not change. A call with plain numbers gives the same number as before. This section is for people who measured their inputs and want to know how much the result can vary.

To add uncertainty, replace a number with a hash reference `{ value => ..., std_dev => ... }`: the measured value and its standard deviation, in the unit of the value. A temperature has a standard deviation in kelvin, as a difference. Plain numbers and records can be mixed in one call, and a `std_dev` of 0 is an exact input. The plain call and the uncertain call side by side:

```perl
use strict;
use warnings;
use Math::RiceMath::Teos10 qw(rho_t);

# Plain call: a number.
printf "%.6f\n", rho_t( 35, 10, 1000 );    # prints: 1031.305621

# Uncertain call: the same function, with a record for each measured input.
my $r = rho_t( { value => 35, std_dev => 0.01 }, { value => 10, std_dev => 0.02 }, 1000 );
printf "%.6f %.4g\n", $r->{value}, $r->{std_dev};    # prints: 1031.305621 0.008586
print join( q{ }, map { sprintf '%.4g', $_ } @{ $r->{gradient} } ), "\n";    # prints: 0.7703 -0.1895 0.004434
```

The inputs count as independent. If two inputs are not independent, use the gradient `g` (the partial derivatives of the result, one for each input in the order of the plain function) and the correlation `r` of the two inputs: the variance of the result is the sum over i and j of `g[i] * g[j] * u[i] * u[j] * r[i][j]`, with `u` the standard deviations. For two inputs with a correlation of 0.5:

```perl
my $g        = $r->{gradient};
my $variance = ( $g->[0] * 0.01 )**2 + ( $g->[1] * 0.02 )**2 + 2 * 0.5 * $g->[0] * 0.01 * $g->[1] * 0.02;
printf "%.4g\n", sqrt $variance;    # prints: 0.006672
```

The result is a hash reference with these keys:

- `value`: the same number, with the same bits, as the plain call.
- `std_dev`: the standard deviation of the result.
- `gradient`: the partial derivatives of the result.
- `warnings`: a list. The text `near_limit: sa` means that the value plus or minus 2 standard deviations of the input `sa` leaves its range. The result is complete and the module also calls `carp`. A value outside the range throws an error, as in the plain call.
- `unavailable`: maps an output name to the reason when that output has no standard deviation. That output is `undef` and the other outputs are normal. If no output is left, the call throws `Math::RiceMath::Teos10::Error::StdDevUnavailable`.

A function with several results (for example `ct_first_derivatives`) gives array references in `value`, `std_dev` and `gradient`, one entry for each result; `unavailable` then uses the index (0, 1, ...) as the output name. A `std_dev` that is negative, infinite or NaN throws `Math::RiceMath::Teos10::Error::InvalidStdDev` with the field `std_dev`. An `Uncertain` object of another library throws an error, because its correlations would be lost: pass records.

## Release notes

The Perl module is on CPAN as version 0.1.2. Install it with `cpanm Math::RiceMath::Teos10`, or build it from a checkout of the repository. The notes below are for the library that it calls. The newest entry is first.

- Unreleased: no change that a Perl user can see.
- Rust crate 0.1.1 (2026-12-08): the 38 functions are the same as in 0.1.0.
- Rust crate 0.1.0 (2026-12-08): the first release. It has 38 seawater functions for f32 and f64. The C library has all of them.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-teos10/blob/main/CHANGELOG.md).

## Help

If you find a fault or have a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-teos10/issues).

## Technical notes

These notes are for the people who maintain the module.

### Status

`Math::RiceMath::Teos10` is a Perl distribution in `perl/`. Version 0.1.2 is on
CPAN. It provides the functions below in f64 and f32.

### Why this route

FFI::Platypus 2.x calls the shared RiceMath C library. The Perl binding contains
no thermodynamic formulas and needs no Perl extension compiler. Building the
C library requires Rust and Cargo; calling a built library requires Perl 5.20
or newer and FFI::Platypus (the only non-core runtime dependency).
See [the C API](c-api.md) for the ABI and [Python binding](python.md) for another route.

### Lint and tests

Run `nice -n 10 tools/gate.sh` from the checkout. Its Perl steps run `perl -c`
and POD checks, perlcritic severity 3 with `perl/.perlcriticrc`, and perltidy
with `perl/.perltidyrc` (formatted output must equal each source file).
Lint tools are checked when installed. A lint exception names its exact policy
and reason: `## no critic (Policy::Name) -- reason`.

With FFI::Platypus and Test2::V0 installed, the gate builds the C library,
generates native fixture results, and runs `prove -I perl/lib -r perl/t`.
The replay uses generated fixtures without editing them. `20-docs.t` compares
the output of the first example, the exact Perl source block, every exported name and the output of each
Perl example block of this page.
`21-dist.t` copies `perl/` to a temporary directory outside the checkout and
runs `perl Makefile.PL`, `make distcheck` and `make dist`. It checks MANIFEST
completeness and tarball contents, then cleans its temporary copy. It skips
with a reason if `make` is missing. These checks do not publish the package.

For the focused documentation and distribution checks after building the C library:

```sh
prove -I perl/lib perl/t/20-docs.t perl/t/21-dist.t
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

Not in this language: gibbs_u, gibbs_propagate, gibbs_ice_u, gibbs_ice_propagate, call_batch_stats, rm_teos10_bulk_call_stats, rm_teos10_bulk_stats_merge, rm_teos10_bulk_summary_merge (the statistics of the bulk call).
