# Perl binding

## Status

`Math::RiceMath::Teos10` is a local Perl distribution in `perl/`. It is not on
CPAN and has not been published. It provides the functions below in f64 and f32.

## Why this route

FFI::Platypus 2.x calls the shared RiceMath C library. The Perl binding contains
no thermodynamic formulas and needs no Perl extension compiler. Building the
C library requires Rust and Cargo; calling a built library requires Perl 5.20
or newer and FFI::Platypus (the only non-core runtime dependency).
See [the C API](c-api.md) for the ABI and [Python binding](python.md) for another route.

## Setup

From the repository root, with FFI::Platypus 2.x installed:

```sh
cargo build --release -p ricemath-teos10-capi
perl -Iperl/lib perl/examples/example.pl
```

The loader first tries an existing file named by `RICEMATH_TEOS10_LIB`, then
`target/release/libricemath_teos10_capi.so` relative to the checkout (or `.dylib`
on macOS). An invalid explicit path falls back to that default. Loading is lazy:
the first function call loads the library. For an installed distribution, set
an absolute path before the first call; the default is intended for a checkout.
On Windows, point the variable at the built DLL.

```sh
RICEMATH_TEOS10_LIB=/absolute/path/to/libricemath_teos10_capi.so perl -Iperl/lib perl/examples/example.pl
```

To install the Perl files locally, run `perl Makefile.PL`, `make`, `make test`
and `make install` from `perl/`, with the library path set. Tests use Test2::V0;
the documentation test also needs this repository's `docs/perl.md`, so run tests
from the checkout. The distribution check builds a tarball but never uploads it.

## API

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

| Function | f32 twin | Arguments | Result (units) |
|---|---|---|---|
| `rho` | `rho_f32` | `sa, ct, p` | kg/m³ |
| `specvol` | `specvol_f32` | `sa, ct, p` | m³/kg |
| `alpha` | `alpha_f32` | `sa, ct, p` | 1/K (with respect to CT) |
| `beta` | `beta_f32` | `sa, ct, p` | kg/g (at fixed CT) |
| `sound_speed` | `sound_speed_f32` | `sa, ct, p` | m/s |
| `enthalpy` | `enthalpy_f32` | `sa, ct, p` | J/kg |
| `internal_energy` | `internal_energy_f32` | `sa, ct, p` | J/kg |
| `kappa` | `kappa_f32` | `sa, ct, p` | 1/Pa |
| `alpha_on_beta` | `alpha_on_beta_f32` | `sa, ct, p` | (g/kg)/K |
| `specvol_anom_standard` | `specvol_anom_standard_f32` | `sa, ct, p` | m³/kg |
| `dynamic_enthalpy` | `dynamic_enthalpy_f32` | `sa, ct, p` | J/kg |
| `sigma0` | `sigma0_f32` | `sa, ct` | kg/m³ (density at 0 dbar minus 1000) |
| `sigma1` | `sigma1_f32` | `sa, ct` | Potential density anomaly at 1000, 2000, 3000 or 4000 dbar, kg/m³ |
| `sigma2` | `sigma2_f32` | `sa, ct` | Potential density anomaly at 1000, 2000, 3000 or 4000 dbar, kg/m³ |
| `sigma3` | `sigma3_f32` | `sa, ct` | Potential density anomaly at 1000, 2000, 3000 or 4000 dbar, kg/m³ |
| `sigma4` | `sigma4_f32` | `sa, ct` | Potential density anomaly at 1000, 2000, 3000 or 4000 dbar, kg/m³ |
| `pressure_freezing_ct` | `pressure_freezing_ct_f32` | `sa, ct` | dbar |
| `sa_from_rho` | `sa_from_rho_f32` | `rho, ct, p` | g/kg |
| `ct_maxdensity` | `ct_maxdensity_f32` | `sa, p` | °C |
| `t_freezing` | `t_freezing_f32` | `sa, p` | °C (air-free) |
| `ct_freezing` | `ct_freezing_f32` | `sa, p` | °C (air-free CT) |
| `t_freezing_dsa` | `t_freezing_dsa_f32` | `sa, p` | K/(g/kg) |
| `t_freezing_dp` | `t_freezing_dp_f32` | `sa, p` | K/Pa |
| `latentheat_melting` | `latentheat_melting_f32` | `sa, p` | J/kg |
| `melting_ice_equilibrium_sa_ct_ratio` | `melting_ice_equilibrium_sa_ct_ratio_f32` | `sa, p` | (g/kg)/K |
| `ct_freezing_first_derivatives` | `ct_freezing_first_derivatives_f32` | `sa, p` | Array reference `[CT_SA, CT_p]`, K/(g/kg) and K/Pa |
| `pot_enthalpy_ice_freezing` | `pot_enthalpy_ice_freezing_f32` | `sa, p` | J/kg |
| `sa_freezing_from_t` | `sa_freezing_from_t_f32` | `t, p` | g/kg |
| `melting_ice_sa_ct_ratio` | `melting_ice_sa_ct_ratio_f32` | `sa, ct, p, t_ih` | (g/kg)/K |
| `melting_ice_into_seawater` | `melting_ice_into_seawater_f32` | `sa, ct, p, w_ih, t_ih` | Array reference `[sa_f, ct_f]`, g/kg and °C |
| `sa_freezing_from_ct` | `sa_freezing_from_ct_f32` | `ct, p` | g/kg |
| `n_squared` | `n_squared_f32` | `sa1, ct1, p1, sa2, ct2, p2, grav` | 1/s² |
| `n_squared_profile` | `n_squared_profile_f32` | `sa, ct, p, grav, n2, p_mid` | Writes `n2` (1/s²), `p_mid` (dbar); returns undef |
| `turner_angle` | `turner_angle_f32` | `sa1, ct1, p1, sa2, ct2, p2` | degrees |
| `stability_ratio` | `stability_ratio_f32` | `sa1, ct1, p1, sa2, ct2, p2` | dimensionless |
| `turner_profile` | `turner_profile_f32` | `sa, ct, p, tu, rsubrho, p_mid` | Writes `tu` (degrees), `rsubrho` (dimensionless), `p_mid` (dbar); returns undef |
| `grav` | `grav_f32` | `lat, z` | m/s² |
| `pt_from_t` | `pt_from_t_f32` | `sa, t, p, p_ref` | °C at `p_ref` |
| `pt0_from_t` | `pt0_from_t_f32` | `sa, t, p` | °C at 0 dbar |
| `sr_from_sp` | `sr_from_sp_f32` | `sp` | g/kg |
| `sp_from_sr` | `sp_from_sr_f32` | `sr` | dimensionless |
| `sa_from_sp` | `sa_from_sp_f32` | `sp, delta_sa` | g/kg |
| `sp_from_sa` | `sp_from_sa_f32` | `sa, delta_sa` | dimensionless |
| `entropy_from_pt` | `entropy_from_pt_f32` | `sa, pt` | J/(kg K) |
| `pot_enthalpy_from_pt` | `pot_enthalpy_from_pt_f32` | `sa, pt` | J/kg |
| `ct_from_pt` | `ct_from_pt_f32` | `sa, pt` | °C |
| `ct_first_derivatives` | `ct_first_derivatives_f32` | `sa, pt` | Array reference `[CT_SA, CT_pt]`, K/(g/kg) and K/K |
| `entropy_from_ct` | `entropy_from_ct_f32` | `sa, ct` | J/(kg K) |
| `pt_from_ct` | `pt_from_ct_f32` | `sa, ct` | °C |
| `pt_first_derivatives` | `pt_first_derivatives_f32` | `sa, ct` | Array reference `[pt_SA, pt_CT]`, K/(g/kg) and K/K |
| `pt_from_entropy` | `pt_from_entropy_f32` | `sa, entropy` | °C |
| `ct_from_entropy` | `ct_from_entropy_f32` | `sa, entropy` | °C |
| `ct_from_t` | `ct_from_t_f32` | `sa, t, p` | °C |
| `t_from_ct` | `t_from_ct_f32` | `sa, ct, p` | °C |
| `ct_first_derivatives_wrt_t` | `ct_first_derivatives_wrt_t_f32` | `sa, t, p` | Array reference `[CT_SA, CT_t, CT_p]`, K/(g/kg), K/K and K/Pa |
| `ct_from_enthalpy` | `ct_from_enthalpy_f32` | `sa, h, p` | °C; `h` in J/kg |
| `gibbs` | `gibbs_f32` | `ns, nt, np, sa, t, p` | J/kg / ((g/kg)^ns K^nt Pa^np) |
| `gibbs_ice` | `gibbs_ice_f32` | `nt, np, t, p` | J/kg / (K^nt Pa^np) |
| `pt_from_t_ice` | `pt_from_t_ice_f32` | `t, p, p_ref` | °C |
| `t_from_pt0_ice` | `t_from_pt0_ice_f32` | `pt0, p` | °C |
| `chem_potential_water_t` | `chem_potential_water_t_f32` | `sa, t, p` | J/g |
| `chem_potential_relative_t` | `chem_potential_relative_t_f32` | `sa, t, p` | J/g |
| `dilution_coefficient_t` | `dilution_coefficient_t_f32` | `sa, t, p` | J/g |
| `rho_t` | `rho_t_f32` | `sa, t, p` | kg/m³ |
| `specvol_t` | `specvol_t_f32` | `sa, t, p` | m³/kg |
| `alpha_wrt_t` | `alpha_wrt_t_f32` | `sa, t, p` | 1/K |
| `beta_const_t` | `beta_const_t_f32` | `sa, t, p` | kg/g |
| `kappa_t` | `kappa_t_f32` | `sa, t, p` | 1/Pa (isentropic) |
| `kappa_const_t` | `kappa_const_t_f32` | `sa, t, p` | 1/Pa (isothermal) |
| `sound_speed_t` | `sound_speed_t_f32` | `sa, t, p` | m/s |
| `entropy_t` | `entropy_t_f32` | `sa, t, p` | J/(kg K) |
| `enthalpy_t` | `enthalpy_t_f32` | `sa, t, p` | J/kg |
| `internal_energy_t` | `internal_energy_t_f32` | `sa, t, p` | J/kg |
| `cp_t` | `cp_t_f32` | `sa, t, p` | J/(kg K) |
| `rho_ice` | `rho_ice_f32` | `t, p` | kg/m³ |
| `entropy_ice` | `entropy_ice_f32` | `t, p` | J/(kg K) |
| `enthalpy_ice` | `enthalpy_ice_f32` | `t, p` | J/kg |
| `internal_energy_ice` | `internal_energy_ice_f32` | `t, p` | J/kg |
| `cp_ice` | `cp_ice_f32` | `t, p` | J/(kg K) |
| `specvol_ice` | `specvol_ice_f32` | `t, p` | m³/kg |
| `alpha_wrt_t_ice` | `alpha_wrt_t_ice_f32` | `t, p` | 1/K |
| `kappa_t_ice` | `kappa_t_ice_f32` | `t, p` | 1/Pa |
| `pt0_from_t_ice` | `pt0_from_t_ice_f32` | `t, p` | °C |
| `kappa_ice` | `kappa_ice_f32` | `t, p` | 1/Pa |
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

## Lint and tests

Run `nice -n 10 tools/gate.sh` from the checkout. Its Perl steps run `perl -c`
and POD checks, perlcritic severity 3 with `perl/.perlcriticrc`, and perltidy
with `perl/.perltidyrc` (formatted output must equal each source file).
Lint tools are checked when installed. A lint exception names its exact policy
and reason: `## no critic (Policy::Name) -- reason`.

With FFI::Platypus and Test2::V0 installed, the gate builds the C library,
generates native fixture results, and runs `prove -I perl/lib -r perl/t`.
The replay uses generated fixtures without editing them. `20-docs.t` compares
each example output line, the exact Perl source block and every exported name.
`21-dist.t` copies `perl/` to a temporary directory outside the checkout and
runs `perl Makefile.PL`, `make distcheck` and `make dist`. It checks MANIFEST
completeness and tarball contents, then cleans its temporary copy. It skips
with a reason if `make` is missing. These checks do not publish the package.

For the focused documentation and distribution checks after building the C library:

```sh
prove -I perl/lib perl/t/20-docs.t perl/t/21-dist.t
```

## Example

The following is exactly [`perl/examples/example.pl`](../perl/examples/example.pl).
Its five successful calls cover salinity, density, Conservative Temperature,
freezing and ice. The final call demonstrates a caught invalid-input error.
Output uses fixed decimal places for readable, repeatable comparisons; these
printed digits are not a general accuracy bound.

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
