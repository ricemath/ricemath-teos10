# ricemath.teos10, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-teos10/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-teos10/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-teos10/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-teos10/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-teos10/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-teos10/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-teos10/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-teos10/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-teos10/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-teos10/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-teos10/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-teos10/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-teos10/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-teos10/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-teos10/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-teos10/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-teos10/blob/main/cobol/README.md)

ricemath-teos10 is a library for people who work with seawater. It turns a few measurements into useful numbers. You give it the salt content, the temperature and the depth of the water. It tells you, for example, how heavy the water is, how fast sound travels in it and at what temperature it freezes. Ocean scientists, ship designers and sonar engineers need these numbers. The numbers follow TEOS-10, the international standard for seawater. Example: you measure water at a depth of 1000 m with a salinity of 35 g/kg and a temperature of 10 degrees C. The library tells you that one cubic metre of it weighs about 1031 kg.

## Install

Install the package from MATLAB File Exchange when the version is available there. If the registry does not have this version, build it from a checkout of the repository. The build makes one MEX file (a compiled file that MATLAB and Octave can call) that calls the C library.

- Octave: version 8 or newer, tested on Linux. Rust, Cargo and `mkoctfile` must be installed.
- MATLAB: the build uses `mex` with the `-R2018a` API and a C compiler on a Unix platform. Use the static library name and the linker options of your platform on other platforms.
- The Octave package contains a prebuilt MEX file for the platform and Octave version that built it. Build it again for another platform or version.
- No MATLAB licence is needed for Octave.
- Python 3 is needed only to build the Octave package archive.


### Build with Octave

From the repository root, with Rust, Cargo, Octave >= 8 and `mkoctfile` installed:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-teos10-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_teos10_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_teos10_mex.mex
```

Then, in Octave, starting in the repository root:

```matlab
root = pwd;
addpath(fullfile(root, 'matlab/src'), fullfile(root, 'matlab/generated'), ...
        fullfile(root, 'target/matlab'), fullfile(root, 'matlab/pkg'));
run(fullfile(root, 'matlab/examples/example.m'));
archive = build_pkg(fullfile(tempdir(), 'ricemath-package'), ...
                    fullfile(root, 'target/matlab/ricemath_teos10_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-teos10');
```

`build_pkg(out_dir, mex_file)` writes only under `out_dir`. It removes its
staging directory and returns `ricemath-teos10-0.1.2.tar.gz`. The archive has
`DESCRIPTION`, an `INDEX` built from `tools/matlab/gen_mex.py --list`, both
licences, the Octave-required `COPYING` (MIT text), and `inst/` with the helper,
generated namespace and MEX file. To use the installed copy, remove the three
checkout binding paths first, then load the package. To remove it later, use
`pkg('uninstall', '-local', 'ricemath-teos10')`.

### Build with MATLAB

Build the C static library as above. On a Unix platform, from the repository
root in MATLAB with a configured C compiler:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_teos10_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_teos10_mex');
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
```

Use the platform's static library name and linker options on other platforms.
Compile MATLAB code and run `checkcode` with your MATLAB installation.
Do these steps by hand on your computer. The Octave `pkg`
commands are for Octave; MATLAB uses the paths directly.

### Import

MATLAB and Octave have no import line. Add the folders to the path (see the builds above). Then call each function with its full name, for example `ricemath.teos10.rho_t(sa, t, p)`. The call `ricemath.teos10.version()` returns the library version as text.

## Quick start

The program below gets five results and then shows one error. The last line of the output shows the error of a negative salinity. The program uses the two-output form, so the call does not throw.


```matlab
% TEOS-10 calls in double precision and the optional error form.
% Copyright (c) 2026 Kevin J. Rice
sa = ricemath.teos10.sa_from_sp(35, 0);
fprintf('sa_from_sp: %.12g\n', sa);
fprintf('rho_t: %.12g\n', ricemath.teos10.rho_t(sa, 10, 1000));
fprintf('ct_from_t: %.12g\n', ricemath.teos10.ct_from_t(sa, 10, 1000));
fprintf('t_freezing: %.12g\n', ricemath.teos10.t_freezing(sa, 1000));
fprintf('rho_ice: %.12g\n', ricemath.teos10.rho_ice(-10, 0));
[result, err] = ricemath.teos10.rho_t(-1, 10, 1000);
fprintf('error: status=%.12g kind=%s field=%s\n', err.status, err.kind_name, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
sa_from_sp: 35.16504
rho_t: 1031.43276277
ct_from_t: 9.86901688173
t_freezing: -2.68330617581
rho_ice: 918.165769549
error: status=257 kind=invalid_input field=sa
```


To catch an error, call the function with one output and use `try` and `catch`. The identifier is in `err.identifier`:

```matlab
try
    ricemath.teos10.rho_t(-1, 10, 1000);
catch err
    disp(err.identifier);
end
```

The identifier is `ricemath:teos10:invalid_input`. The full list is in [Errors](#errors).

## Functions

All names have the prefix `ricemath.teos10.`. A call accepts real, full `double` or `single` arrays. Each name in the index links to its section. The sections cover the 38 functions of the library root. The other bound functions are in the index with their call form. They follow the same rules for inputs, results and errors.


| C export | MATLAB call | Arguments | Result fields |
|---|---|---|---|
| `rm_teos10_adiabatic_lapse_rate_ice` | `ricemath.teos10.adiabatic_lapse_rate_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_alpha` | [`ricemath.teos10.alpha(sa, ct, p)`](#alpha) | `sa, ct, p` | `out` |
| `rm_teos10_alpha_on_beta` | `ricemath.teos10.alpha_on_beta(sa, ct, p)` | `sa, ct, p` | `out` |
| `rm_teos10_alpha_wrt_t` | [`ricemath.teos10.alpha_wrt_t(sa, t, p)`](#alpha_wrt_t) | `sa, t, p` | `out` |
| `rm_teos10_alpha_wrt_t_ice` | `ricemath.teos10.alpha_wrt_t_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_beta` | [`ricemath.teos10.beta(sa, ct, p)`](#beta) | `sa, ct, p` | `out` |
| `rm_teos10_beta_const_t` | [`ricemath.teos10.beta_const_t(sa, t, p)`](#beta_const_t) | `sa, t, p` | `out` |
| `rm_teos10_chem_potential_relative_t` | [`ricemath.teos10.chem_potential_relative_t(sa, t, p)`](#chem_potential_relative_t) | `sa, t, p` | `out` |
| `rm_teos10_chem_potential_water_ice` | `ricemath.teos10.chem_potential_water_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_chem_potential_water_t` | [`ricemath.teos10.chem_potential_water_t(sa, t, p)`](#chem_potential_water_t) | `sa, t, p` | `out` |
| `rm_teos10_cp_ice` | `ricemath.teos10.cp_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_cp_t` | [`ricemath.teos10.cp_t(sa, t, p)`](#cp_t) | `sa, t, p` | `out` |
| `rm_teos10_ct_freezing` | [`ricemath.teos10.ct_freezing(sa, p)`](#ct_freezing) | `sa, p` | `out` |
| `rm_teos10_ct_from_enthalpy` | `ricemath.teos10.ct_from_enthalpy(sa, h, p)` | `sa, h, p` | `out` |
| `rm_teos10_ct_from_entropy` | `ricemath.teos10.ct_from_entropy(sa, entropy)` | `sa, entropy` | `out` |
| `rm_teos10_ct_from_pt` | [`ricemath.teos10.ct_from_pt(sa, pt)`](#ct_from_pt) | `sa, pt` | `out` |
| `rm_teos10_ct_from_t` | [`ricemath.teos10.ct_from_t(sa, t, p)`](#ct_from_t) | `sa, t, p` | `out` |
| `rm_teos10_ct_maxdensity` | `ricemath.teos10.ct_maxdensity(sa, p)` | `sa, p` | `out` |
| `rm_teos10_dilution_coefficient_t` | [`ricemath.teos10.dilution_coefficient_t(sa, t, p)`](#dilution_coefficient_t) | `sa, t, p` | `out` |
| `rm_teos10_dynamic_enthalpy` | `ricemath.teos10.dynamic_enthalpy(sa, ct, p)` | `sa, ct, p` | `out` |
| `rm_teos10_enthalpy` | `ricemath.teos10.enthalpy(sa, ct, p)` | `sa, ct, p` | `out` |
| `rm_teos10_enthalpy_ice` | `ricemath.teos10.enthalpy_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_enthalpy_t` | [`ricemath.teos10.enthalpy_t(sa, t, p)`](#enthalpy_t) | `sa, t, p` | `out` |
| `rm_teos10_entropy_from_ct` | `ricemath.teos10.entropy_from_ct(sa, ct)` | `sa, ct` | `out` |
| `rm_teos10_entropy_from_pt` | `ricemath.teos10.entropy_from_pt(sa, pt)` | `sa, pt` | `out` |
| `rm_teos10_entropy_ice` | `ricemath.teos10.entropy_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_entropy_t` | [`ricemath.teos10.entropy_t(sa, t, p)`](#entropy_t) | `sa, t, p` | `out` |
| `rm_teos10_gibbs` | [`ricemath.teos10.gibbs(ns, nt, np, sa, t, p)`](#gibbs) | `ns, nt, np, sa, t, p` | `out` |
| `rm_teos10_gibbs_ice` | [`ricemath.teos10.gibbs_ice(nt, np, t, p)`](#gibbs_ice) | `nt, np, t, p` | `out` |
| `rm_teos10_coriolis` | `ricemath.teos10.coriolis(lat)` | `lat` | `out` |
| `rm_teos10_geostrophic_velocity` | `ricemath.teos10.geostrophic_velocity(strf_a, strf_b, distance, lat)` | `strf_a, strf_b, distance, lat` | `out` |
| `rm_teos10_frazil_properties` | `ricemath.teos10.frazil_properties(sa_bulk, h_bulk, p)` | `sa_bulk, h_bulk, p` | `sa, ct, w_ih` |
| `rm_teos10_frazil_properties_potential` | `ricemath.teos10.frazil_properties_potential(sa_bulk, h_pot_bulk, p)` | `sa_bulk, h_pot_bulk, p` | `sa, ct, w_ih` |
| `rm_teos10_frazil_ratios_adiabatic` | `ricemath.teos10.frazil_ratios_adiabatic(sa, p, w_ih)` | `sa, p, w_ih` | `dsa_dct, dsa_dp, dct_dp` |
| `rm_teos10_geo_strf_dyn_height_trapz` | `ricemath.teos10.geo_strf_dyn_height_trapz(sa, ct, p, p_ref)` | `sa, ct, p, p_ref` | `dyn_height` |
| `rm_teos10_geo_strf_montgomery_trapz` | `ricemath.teos10.geo_strf_montgomery_trapz(sa, ct, p, p_ref)` | `sa, ct, p, p_ref` | `montgomery` |
| `rm_teos10_grav` | `ricemath.teos10.grav(lat, z)` | `lat, z` | `out` |
| `rm_teos10_helmholtz_energy_ice` | `ricemath.teos10.helmholtz_energy_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_internal_energy` | `ricemath.teos10.internal_energy(sa, ct, p)` | `sa, ct, p` | `out` |
| `rm_teos10_internal_energy_ice` | `ricemath.teos10.internal_energy_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_internal_energy_t` | [`ricemath.teos10.internal_energy_t(sa, t, p)`](#internal_energy_t) | `sa, t, p` | `out` |
| `rm_teos10_kappa` | `ricemath.teos10.kappa(sa, ct, p)` | `sa, ct, p` | `out` |
| `rm_teos10_kappa_const_t` | [`ricemath.teos10.kappa_const_t(sa, t, p)`](#kappa_const_t) | `sa, t, p` | `out` |
| `rm_teos10_kappa_ice` | `ricemath.teos10.kappa_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_kappa_t` | [`ricemath.teos10.kappa_t(sa, t, p)`](#kappa_t) | `sa, t, p` | `out` |
| `rm_teos10_kappa_t_ice` | `ricemath.teos10.kappa_t_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_latentheat_melting` | `ricemath.teos10.latentheat_melting(sa, p)` | `sa, p` | `out` |
| `rm_teos10_melting_ice_equilibrium_sa_ct_ratio` | `ricemath.teos10.melting_ice_equilibrium_sa_ct_ratio(sa, p)` | `sa, p` | `out` |
| `rm_teos10_melting_ice_sa_ct_ratio` | `ricemath.teos10.melting_ice_sa_ct_ratio(sa, ct, p, t_ih)` | `sa, ct, p, t_ih` | `out` |
| `rm_teos10_melting_ice_into_seawater` | `ricemath.teos10.melting_ice_into_seawater(sa, ct, p, w_ih, t_ih)` | `sa, ct, p, w_ih, t_ih` | `sa, ct` |
| `rm_teos10_ct_freezing_first_derivatives` | `ricemath.teos10.ct_freezing_first_derivatives(sa, p)` | `sa, p` | `dct_dsa, dct_dp` |
| `rm_teos10_n_squared` | [`ricemath.teos10.n_squared(sa1, ct1, p1, sa2, ct2, p2, grav)`](#n_squared) | `sa1, ct1, p1, sa2, ct2, p2, grav` | `out` |
| `rm_teos10_n_squared_profile` | [`ricemath.teos10.n_squared_profile(sa, ct, p, grav)`](#n_squared_profile) | `sa, ct, p, grav` | `n2, p_mid` |
| `rm_teos10_pot_enthalpy_from_pt` | [`ricemath.teos10.pot_enthalpy_from_pt(sa, pt)`](#pot_enthalpy_from_pt) | `sa, pt` | `out` |
| `rm_teos10_pot_enthalpy_ice_freezing` | `ricemath.teos10.pot_enthalpy_ice_freezing(sa, p)` | `sa, p` | `out` |
| `rm_teos10_pressure_coefficient_ice` | `ricemath.teos10.pressure_coefficient_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_pressure_freezing_ct` | `ricemath.teos10.pressure_freezing_ct(sa, ct)` | `sa, ct` | `out` |
| `rm_teos10_pt0_from_t` | [`ricemath.teos10.pt0_from_t(sa, t, p)`](#pt0_from_t) | `sa, t, p` | `out` |
| `rm_teos10_pt0_from_t_ice` | `ricemath.teos10.pt0_from_t_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_pt_from_ct` | [`ricemath.teos10.pt_from_ct(sa, ct)`](#pt_from_ct) | `sa, ct` | `out` |
| `rm_teos10_pt_from_entropy` | `ricemath.teos10.pt_from_entropy(sa, entropy)` | `sa, entropy` | `out` |
| `rm_teos10_pt_from_t` | [`ricemath.teos10.pt_from_t(sa, t, p, p_ref)`](#pt_from_t) | `sa, t, p, p_ref` | `out` |
| `rm_teos10_pt_from_t_ice` | `ricemath.teos10.pt_from_t_ice(t, p, p_ref)` | `t, p, p_ref` | `out` |
| `rm_teos10_rho` | [`ricemath.teos10.rho(sa, ct, p)`](#rho) | `sa, ct, p` | `out` |
| `rm_teos10_rho_ice` | [`ricemath.teos10.rho_ice(t, p)`](#rho_ice) | `t, p` | `out` |
| `rm_teos10_rho_t` | [`ricemath.teos10.rho_t(sa, t, p)`](#rho_t) | `sa, t, p` | `out` |
| `rm_teos10_sa_freezing_from_ct` | `ricemath.teos10.sa_freezing_from_ct(ct, p)` | `ct, p` | `out` |
| `rm_teos10_sa_freezing_from_t` | `ricemath.teos10.sa_freezing_from_t(t, p)` | `t, p` | `out` |
| `rm_teos10_sa_from_rho` | `ricemath.teos10.sa_from_rho(rho, ct, p)` | `rho, ct, p` | `out` |
| `rm_teos10_sa_from_sp` | [`ricemath.teos10.sa_from_sp(sp, delta_sa)`](#sa_from_sp) | `sp, delta_sa` | `out` |
| `rm_teos10_sigma0` | [`ricemath.teos10.sigma0(sa, ct)`](#sigma0) | `sa, ct` | `out` |
| `rm_teos10_sigma1` | `ricemath.teos10.sigma1(sa, ct)` | `sa, ct` | `out` |
| `rm_teos10_sigma2` | `ricemath.teos10.sigma2(sa, ct)` | `sa, ct` | `out` |
| `rm_teos10_sigma3` | `ricemath.teos10.sigma3(sa, ct)` | `sa, ct` | `out` |
| `rm_teos10_sigma4` | `ricemath.teos10.sigma4(sa, ct)` | `sa, ct` | `out` |
| `rm_teos10_sound_speed` | [`ricemath.teos10.sound_speed(sa, ct, p)`](#sound_speed) | `sa, ct, p` | `out` |
| `rm_teos10_sound_speed_ice` | `ricemath.teos10.sound_speed_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_sound_speed_t` | [`ricemath.teos10.sound_speed_t(sa, t, p)`](#sound_speed_t) | `sa, t, p` | `out` |
| `rm_teos10_sp_from_sa` | [`ricemath.teos10.sp_from_sa(sa, delta_sa)`](#sp_from_sa) | `sa, delta_sa` | `out` |
| `rm_teos10_sp_from_sr` | [`ricemath.teos10.sp_from_sr(sr)`](#sp_from_sr) | `sr` | `out` |
| `rm_teos10_specvol` | [`ricemath.teos10.specvol(sa, ct, p)`](#specvol) | `sa, ct, p` | `out` |
| `rm_teos10_specvol_anom_standard` | `ricemath.teos10.specvol_anom_standard(sa, ct, p)` | `sa, ct, p` | `out` |
| `rm_teos10_specvol_ice` | `ricemath.teos10.specvol_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_specvol_t` | [`ricemath.teos10.specvol_t(sa, t, p)`](#specvol_t) | `sa, t, p` | `out` |
| `rm_teos10_sr_from_sp` | [`ricemath.teos10.sr_from_sp(sp)`](#sr_from_sp) | `sp` | `out` |
| `rm_teos10_stability_ratio` | `ricemath.teos10.stability_ratio(sa1, ct1, p1, sa2, ct2, p2)` | `sa1, ct1, p1, sa2, ct2, p2` | `out` |
| `rm_teos10_t_freezing` | [`ricemath.teos10.t_freezing(sa, p)`](#t_freezing) | `sa, p` | `out` |
| `rm_teos10_t_freezing_dp` | `ricemath.teos10.t_freezing_dp(sa, p)` | `sa, p` | `out` |
| `rm_teos10_t_freezing_dsa` | `ricemath.teos10.t_freezing_dsa(sa, p)` | `sa, p` | `out` |
| `rm_teos10_t_from_ct` | [`ricemath.teos10.t_from_ct(sa, ct, p)`](#t_from_ct) | `sa, ct, p` | `out` |
| `rm_teos10_t_from_pt0_ice` | `ricemath.teos10.t_from_pt0_ice(pt0, p)` | `pt0, p` | `out` |
| `rm_teos10_turner_angle` | `ricemath.teos10.turner_angle(sa1, ct1, p1, sa2, ct2, p2)` | `sa1, ct1, p1, sa2, ct2, p2` | `out` |
| `rm_teos10_turner_profile` | `ricemath.teos10.turner_profile(sa, ct, p)` | `sa, ct, p` | `tu, rsubrho, p_mid` |


`ricemath.teos10.functions()` lists the bound function names. The five functions `ct_first_derivatives` (`rm_teos10_ct_first_derivatives`), `ct_first_derivatives_wrt_t` (`rm_teos10_ct_first_derivatives_wrt_t`), `pt_first_derivatives` (`rm_teos10_pt_first_derivatives`), `melting_ice_into_seawater` (`rm_teos10_melting_ice_into_seawater`) and `ct_freezing_first_derivatives` (`rm_teos10_ct_freezing_first_derivatives`) are bound too. Call them as `ricemath.teos10.ct_first_derivatives(sa, pt)`, `ricemath.teos10.ct_first_derivatives_wrt_t(sa, t, p)`, `ricemath.teos10.pt_first_derivatives(sa, ct)`, `ricemath.teos10.melting_ice_into_seawater(sa, ct, p, w_ih, t_ih)` and `ricemath.teos10.ct_freezing_first_derivatives(sa, p)`. Each returns the values and derivatives in the order of the C API.

### Units

- `sa`, `sr`, `delta_sa`: g/kg. `sp`: no unit.
- `t`, `pt`, `ct`, `t_ih`: degrees C (ITS-90).
- `p`, `p_ref`: sea pressure in dbar. Pressure derivatives are per Pa.
- `h`: J/kg. `entropy`: J/(kg K). `rho`: kg/m^3. `grav`: m/s^2. `lat`: degrees. `z`: metres. `w_ih`: ice mass fraction.
- Freezing functions use air-free seawater. The caller supplies salinity anomalies and gravity.

### Shapes and precision

- Scalars broadcast over arrays of equal size. Arrays of different non-scalar shapes, sparse, complex and integer arrays are errors.
- If any input is `single`, all floating inputs and all results use single precision. Otherwise the call uses double precision.
- A scalar-result function returns one array named `out`, with the broadcast input shape.
- Profile functions take equal-length row or column vectors with at least 2 points and rising pressure. Gravity is a scalar. The outputs are columns, one element shorter than the inputs. They are separate return values, not struct fields: `n2` (1/s^2), `tu` (degrees), `rsubrho` (no unit), `p_mid` (dbar).


### `chem_potential_relative_t`

**In plain words:** Tells you the chemical potential of the salt relative to the water.

- **Call:** `out = ricemath.teos10.chem_potential_relative_t(sa, t, p)`. For the error form use `[out, err] = ricemath.teos10.chem_potential_relative_t(sa, t, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, more than 0. |
  | `t` | real full double or single array, or scalar | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Relative chemical potential in J/g.

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa` is 0 or below, or `p` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.chem_potential_relative_t(35.16504, 10, 1000));
  ```

  ```text
  60.7104397733
  ```

- **Method:** It takes the salinity derivative of the Gibbs function.

### `chem_potential_water_t`

**In plain words:** Tells you the chemical potential of the water itself in seawater.

- **Call:** `out = ricemath.teos10.chem_potential_water_t(sa, t, p)`. For the error form use `[out, err] = ricemath.teos10.chem_potential_water_t(sa, t, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | real full double or single array, or scalar | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Chemical potential in J/g.

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.chem_potential_water_t(35.16504, 10, 1000));
  ```

  ```text
  6.86030061043
  ```

- **Method:** It combines the Gibbs function with its salinity derivative.

### `dilution_coefficient_t`

**In plain words:** Tells you how the chemical potential of the water changes when you add salt.

- **Call:** `out = ricemath.teos10.dilution_coefficient_t(sa, t, p)`. For the error form use `[out, err] = ricemath.teos10.dilution_coefficient_t(sa, t, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, more than 0. |
  | `t` | real full double or single array, or scalar | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Dilution coefficient in J/g.

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa` is 0 or below, or `p` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.dilution_coefficient_t(35.16504, 10, 1000));
  ```

  ```text
  73.7659311687
  ```

- **Method:** It combines the second salinity derivative of the Gibbs function with the salinity.

### `ct_from_pt`

**In plain words:** Changes potential temperature into Conservative Temperature. Use Conservative Temperature when you track heat in the ocean.

- **Call:** `out = ricemath.teos10.ct_from_pt(sa, pt)`. For the error form use `[out, err] = ricemath.teos10.ct_from_pt(sa, pt)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `pt` | real full double or single array, or scalar | degrees C | potential temperature in degrees C. | Any finite number. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Conservative Temperature in degrees C.

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.ct_from_pt(35.16504, 10));
  ```

  ```text
  9.98981172718
  ```

- **Method:** It divides the potential enthalpy by a fixed heat capacity.

### `ct_from_t`

**In plain words:** Changes the temperature that you measure into Conservative Temperature.

- **Call:** `out = ricemath.teos10.ct_from_t(sa, t, p)`. For the error form use `[out, err] = ricemath.teos10.ct_from_t(sa, t, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | real full double or single array, or scalar | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Conservative Temperature in degrees C.

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_convergence`: the internal search for a temperature does not settle. Use inputs that are nearer to ordinary seawater values.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.ct_from_t(35.16504, 10, 1000));
  ```

  ```text
  9.86901688173
  ```

- **Method:** It finds the potential temperature first, then converts it.

### `pot_enthalpy_from_pt`

**In plain words:** Tells you the heat content of water at the sea surface, from its potential temperature. You need it as a step towards Conservative Temperature.

- **Call:** `out = ricemath.teos10.pot_enthalpy_from_pt(sa, pt)`. For the error form use `[out, err] = ricemath.teos10.pot_enthalpy_from_pt(sa, pt)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `pt` | real full double or single array, or scalar | degrees C | potential temperature in degrees C. | Any finite number. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Potential enthalpy in J/kg.

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.pot_enthalpy_from_pt(35.16504, 10));
  ```

  ```text
  39878.0093314
  ```

- **Method:** It evaluates the Gibbs function and its temperature derivative at pressure 0.

### `pt_from_ct`

**In plain words:** Changes Conservative Temperature into potential temperature.

- **Call:** `out = ricemath.teos10.pt_from_ct(sa, ct)`. For the error form use `[out, err] = ricemath.teos10.pt_from_ct(sa, ct)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `ct` | real full double or single array, or scalar | degrees C | Conservative Temperature in degrees C. | Any finite number. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Potential temperature in degrees C.

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_convergence`: the internal search for a temperature does not settle. Use inputs that are nearer to ordinary seawater values.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.pt_from_ct(35.16504, 10));
  ```

  ```text
  10.0101928895
  ```

- **Method:** It solves the `ct_from_pt` relation for the potential temperature with a Newton search.

### `t_from_ct`

**In plain words:** Changes Conservative Temperature back into the temperature that a thermometer reads at a given depth.

- **Call:** `out = ricemath.teos10.t_from_ct(sa, ct, p)`. For the error form use `[out, err] = ricemath.teos10.t_from_ct(sa, ct, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `ct` | real full double or single array, or scalar | degrees C | Conservative Temperature in degrees C. | Any finite number. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. In-situ temperature in degrees C.

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_convergence`: the internal search for a temperature does not settle. Use inputs that are nearer to ordinary seawater values.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.t_from_ct(35.16504, 10, 1000));
  ```

  ```text
  10.1319718452
  ```

- **Method:** It finds the potential temperature first, then moves it to the pressure `p` with a Newton search.

### `alpha`

**In plain words:** Tells you how much the water expands when its Conservative Temperature rises.

- **Call:** `out = ricemath.teos10.alpha(sa, ct, p)`. For the error form use `[out, err] = ricemath.teos10.alpha(sa, ct, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `ct` | real full double or single array, or scalar | degrees C | Conservative Temperature in degrees C. | Any finite number. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Thermal expansion coefficient in 1/K.

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_convergence`: the internal search for a temperature does not settle. Use inputs that are nearer to ordinary seawater values.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.alpha(35.16504, 10, 1000));
  ```

  ```text
  0.000186686894132
  ```

- **Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### `beta`

**In plain words:** Tells you how much the water shrinks when you add salt and keep Conservative Temperature constant.

- **Call:** `out = ricemath.teos10.beta(sa, ct, p)`. For the error form use `[out, err] = ricemath.teos10.beta(sa, ct, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, more than 0. |
  | `ct` | real full double or single array, or scalar | degrees C | Conservative Temperature in degrees C. | Any finite number. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Haline contraction coefficient in kg/g.

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa` is 0 or below, or `p` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_convergence`: the internal search for a temperature does not settle. Use inputs that are nearer to ordinary seawater values.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.beta(35.16504, 10, 1000));
  ```

  ```text
  0.000742959279047
  ```

- **Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### `rho`

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

- **Call:** `out = ricemath.teos10.rho(sa, ct, p)`. For the error form use `[out, err] = ricemath.teos10.rho(sa, ct, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `ct` | real full double or single array, or scalar | degrees C | Conservative Temperature in degrees C. | Any finite number. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Density in kg/m^3.

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_convergence`: the internal search for a temperature does not settle. Use inputs that are nearer to ordinary seawater values.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.rho(35.16504, 10, 1000));
  ```

  ```text
  1031.40762364
  ```

- **Method:** It converts to in-situ temperature, then takes 1 divided by the first pressure derivative of the Gibbs function.

### `sigma0`

**In plain words:** Tells you the density that the water would have at the surface, minus 1000 kg/m^3. Oceanographers use it to see which water floats on which.

- **Call:** `out = ricemath.teos10.sigma0(sa, ct)`. For the error form use `[out, err] = ricemath.teos10.sigma0(sa, ct)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `ct` | real full double or single array, or scalar | degrees C | Conservative Temperature in degrees C. | Any finite number. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Potential density anomaly in kg/m^3.

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, or `sa` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_convergence`: the internal search for a temperature does not settle. Use inputs that are nearer to ordinary seawater values.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.sigma0(35.16504, 10));
  ```

  ```text
  26.952365847
  ```

- **Method:** It calls `rho` at pressure 0 and subtracts 1000.

### `sound_speed`

**In plain words:** Tells you how fast sound travels in the water.

- **Call:** `out = ricemath.teos10.sound_speed(sa, ct, p)`. For the error form use `[out, err] = ricemath.teos10.sound_speed(sa, ct, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `ct` | real full double or single array, or scalar | degrees C | Conservative Temperature in degrees C. | Any finite number. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Sound speed in m/s.

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_convergence`: the internal search for a temperature does not settle. Use inputs that are nearer to ordinary seawater values.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.sound_speed(35.16504, 10, 1000));
  ```

  ```text
  1506.61116444
  ```

- **Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### `specvol`

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills.

- **Call:** `out = ricemath.teos10.specvol(sa, ct, p)`. For the error form use `[out, err] = ricemath.teos10.specvol(sa, ct, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `ct` | real full double or single array, or scalar | degrees C | Conservative Temperature in degrees C. | Any finite number. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Specific volume in m^3/kg.

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_convergence`: the internal search for a temperature does not settle. Use inputs that are nearer to ordinary seawater values.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.specvol(35.16504, 10, 1000));
  ```

  ```text
  0.000969548776913
  ```

- **Method:** It converts to in-situ temperature, then takes the first pressure derivative of the Gibbs function.

### `alpha_wrt_t`

**In plain words:** Tells you how much the water expands when it gets warmer.

- **Call:** `out = ricemath.teos10.alpha_wrt_t(sa, t, p)`. For the error form use `[out, err] = ricemath.teos10.alpha_wrt_t(sa, t, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | real full double or single array, or scalar | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Thermal expansion coefficient in 1/K.

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.alpha_wrt_t(35.16504, 10, 1000));
  ```

  ```text
  0.00018407979619
  ```

- **Method:** It divides a mixed temperature and pressure derivative of the Gibbs function by the specific volume.

### `beta_const_t`

**In plain words:** Tells you how much the water shrinks when you add salt.

- **Call:** `out = ricemath.teos10.beta_const_t(sa, t, p)`. For the error form use `[out, err] = ricemath.teos10.beta_const_t(sa, t, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | real full double or single array, or scalar | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Haline contraction coefficient in kg/g.

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.beta_const_t(35.16504, 10, 1000));
  ```

  ```text
  0.000746910186523
  ```

- **Method:** It divides a mixed salinity and pressure derivative of the Gibbs function by the specific volume, with a minus sign.

### `kappa_const_t`

**In plain words:** Tells you how much the water shrinks when you squeeze it at a constant temperature.

- **Call:** `out = ricemath.teos10.kappa_const_t(sa, t, p)`. For the error form use `[out, err] = ricemath.teos10.kappa_const_t(sa, t, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | real full double or single array, or scalar | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Isothermal compressibility in 1/Pa.

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.kappa_const_t(35.16504, 10, 1000));
  ```

  ```text
  4.29743119935e-10
  ```

- **Method:** It divides the second pressure derivative of the Gibbs function by the specific volume, with a minus sign.

### `kappa_t`

**In plain words:** Tells you how much the water shrinks when you squeeze it fast, so that no heat flows in or out.

- **Call:** `out = ricemath.teos10.kappa_t(sa, t, p)`. For the error form use `[out, err] = ricemath.teos10.kappa_t(sa, t, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | real full double or single array, or scalar | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Isentropic compressibility in 1/Pa.

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.kappa_t(35.16504, 10, 1000));
  ```

  ```text
  4.27396196459e-10
  ```

- **Method:** It combines three second derivatives of the Gibbs function.

### `rho_t`

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

- **Call:** `out = ricemath.teos10.rho_t(sa, t, p)`. For the error form use `[out, err] = ricemath.teos10.rho_t(sa, t, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | real full double or single array, or scalar | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Density in kg/m^3.

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.rho_t(35.16504, 10, 1000));
  ```

  ```text
  1031.43276277
  ```

- **Method:** It takes 1 divided by the first pressure derivative of the Gibbs function.

### `sound_speed_t`

**In plain words:** Tells you how fast sound travels in the water. You need it for sonar and for acoustic work.

- **Call:** `out = ricemath.teos10.sound_speed_t(sa, t, p)`. For the error form use `[out, err] = ricemath.teos10.sound_speed_t(sa, t, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | real full double or single array, or scalar | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Sound speed in m/s.

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.sound_speed_t(35.16504, 10, 1000));
  ```

  ```text
  1506.13608015
  ```

- **Method:** It combines the specific volume with three second derivatives of the Gibbs function.

### `specvol_t`

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills. It is the inverse of density.

- **Call:** `out = ricemath.teos10.specvol_t(sa, t, p)`. For the error form use `[out, err] = ricemath.teos10.specvol_t(sa, t, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | real full double or single array, or scalar | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Specific volume in m^3/kg.

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.specvol_t(35.16504, 10, 1000));
  ```

  ```text
  0.000969525146086
  ```

- **Method:** It takes the first pressure derivative of the Gibbs function.

### `cp_t`

**In plain words:** Tells you how much heat 1 kg of water takes in to warm up by 1 degree at a constant pressure.

- **Call:** `out = ricemath.teos10.cp_t(sa, t, p)`. For the error form use `[out, err] = ricemath.teos10.cp_t(sa, t, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | real full double or single array, or scalar | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Isobaric heat capacity in J/(kg K).

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.cp_t(35.16504, 10, 1000));
  ```

  ```text
  3963.59219082
  ```

- **Method:** It multiplies the second temperature derivative of the Gibbs function by the absolute temperature, with a minus sign.

### `enthalpy_t`

**In plain words:** Tells you the heat content of the water at its pressure.

- **Call:** `out = ricemath.teos10.enthalpy_t(sa, t, p)`. For the error form use `[out, err] = ricemath.teos10.enthalpy_t(sa, t, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | real full double or single array, or scalar | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Specific enthalpy in J/kg.

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.enthalpy_t(35.16504, 10, 1000));
  ```

  ```text
  49111.9981799
  ```

- **Method:** It subtracts the absolute temperature times the temperature derivative from the Gibbs function.

### `entropy_t`

**In plain words:** Tells you the entropy of the water. Entropy is a measure of the heat that the water cannot turn into work.

- **Call:** `out = ricemath.teos10.entropy_t(sa, t, p)`. For the error form use `[out, err] = ricemath.teos10.entropy_t(sa, t, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | real full double or single array, or scalar | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Specific entropy in J/(kg K).

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.entropy_t(35.16504, 10, 1000));
  ```

  ```text
  141.680425663
  ```

- **Method:** It takes the negative temperature derivative of the Gibbs function.

### `internal_energy_t`

**In plain words:** Tells you the energy that is stored inside the water, without the work of the pressure.

- **Call:** `out = ricemath.teos10.internal_energy_t(sa, t, p)`. For the error form use `[out, err] = ricemath.teos10.internal_energy_t(sa, t, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | real full double or single array, or scalar | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Specific internal energy in J/kg.

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.internal_energy_t(35.16504, 10, 1000));
  ```

  ```text
  39318.5095837
  ```

- **Method:** It subtracts the pressure term from the specific enthalpy.

### `ct_freezing`

**In plain words:** Tells you the freezing point of seawater as a Conservative Temperature.

- **Call:** `out = ricemath.teos10.ct_freezing(sa, p)`. For the error form use `[out, err] = ricemath.teos10.ct_freezing(sa, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Freezing Conservative Temperature in degrees C.

- **Errors:**

  - `ricemath:teos10:invalid_input`: `sa` or `p` is not a finite number or is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_convergence`: the internal search for a temperature does not settle. Use inputs that are nearer to ordinary seawater values.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.ct_freezing(35.16504, 1000));
  ```

  ```text
  -2.70070690398
  ```

- **Method:** It finds the freezing temperature, then converts it to Conservative Temperature.

### `t_freezing`

**In plain words:** Tells you the temperature at which seawater starts to freeze. You need it to know if sea water is near ice.

- **Call:** `out = ricemath.teos10.t_freezing(sa, p)`. For the error form use `[out, err] = ricemath.teos10.t_freezing(sa, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Freezing temperature in degrees C.

- **Errors:**

  - `ricemath:teos10:invalid_input`: `sa` or `p` is not a finite number or is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_convergence`: the internal search for a temperature does not settle. Use inputs that are nearer to ordinary seawater values.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.t_freezing(35.16504, 1000));
  ```

  ```text
  -2.68330617581
  ```

- **Method:** It finds the temperature at which the water and the ice have the same chemical potential, with a Newton search.

### `gibbs`

**In plain words:** Gives the Gibbs energy of seawater, or one of its rates of change. You need it when you want a property that has no function of its own.

- **Call:** `out = ricemath.teos10.gibbs(ns, nt, np, sa, t, p)`. For the error form use `[out, err] = ricemath.teos10.gibbs(ns, nt, np, sa, t, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ns` | real full double or single array holding whole numbers | none | how many times to take the rate of change with respect to salinity, temperature and pressure. | Whole numbers; `ns + nt + np` is at most 2. |
  | `nt` | real full double or single array holding whole numbers | none | how many times to take the rate of change with respect to salinity, temperature and pressure. | Whole numbers; `ns + nt + np` is at most 2. |
  | `np` | real full double or single array holding whole numbers | none | how many times to take the rate of change with respect to salinity, temperature and pressure. | Whole numbers; `ns + nt + np` is at most 2. |
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | real full double or single array, or scalar | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. The Gibbs energy in J/kg, or the chosen rate of change.

- **Errors:**

  - `ricemath:teos10:invalid_input`: `ns + nt + np` is more than 2. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:invalid_input`: an input is not a finite number. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:invalid_input`: `sa` or `p` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:invalid_input`: `sa` is 0 and `ns` is 1 or more. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.gibbs(0, 0, 1, 35.16504, 10, 1000));
  ```

  ```text
  0.000969525146086
  ```

- **Method:** It sums the terms of the TEOS-10 Gibbs polynomial and takes the requested derivative.

### `gibbs_ice`

**In plain words:** Gives the Gibbs energy of ice, or one of its rates of change. You need it for a property of ice that has no function of its own.

- **Call:** `out = ricemath.teos10.gibbs_ice(nt, np, t, p)`. For the error form use `[out, err] = ricemath.teos10.gibbs_ice(nt, np, t, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nt` | real full double or single array holding whole numbers | none | how many times to take the rate of change with respect to temperature and pressure. | Whole numbers; `nt + np` is at most 2. |
  | `np` | real full double or single array holding whole numbers | none | how many times to take the rate of change with respect to temperature and pressure. | Whole numbers; `nt + np` is at most 2. |
  | `t` | real full double or single array, or scalar | degrees C | ice temperature in degrees C (ITS-90). | Any finite number. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. The Gibbs energy of ice in J/kg, or the chosen rate of change.

- **Errors:**

  - `ricemath:teos10:invalid_input`: `nt + np` is more than 2. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:invalid_input`: `t` is not a finite number. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:invalid_input`: `p` is not finite or is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.gibbs_ice(0, 1, -10, 0));
  ```

  ```text
  0.00108912794744
  ```

- **Method:** It evaluates the IAPWS-06 Gibbs polynomial of ice Ih and its derivatives.

### `rho_ice`

**In plain words:** Tells you the density of ice. You need it to know how much ice floats above the water.

- **Call:** `out = ricemath.teos10.rho_ice(t, p)`. For the error form use `[out, err] = ricemath.teos10.rho_ice(t, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | real full double or single array, or scalar | degrees C | ice temperature in degrees C (ITS-90). | Any finite number. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Density in kg/m^3.

- **Errors:**

  - `ricemath:teos10:invalid_input`: `t` is not a finite number. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:invalid_input`: `p` is not finite or is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.rho_ice(-10, 0));
  ```

  ```text
  918.165769549
  ```

- **Method:** It takes 1 divided by the first pressure derivative of the Gibbs function of ice.

### `pt_from_t`

**In plain words:** Tells you what temperature a water parcel would have if you moved it, without heat exchange, to another pressure. You need it to compare water from different depths.

- **Call:** `out = ricemath.teos10.pt_from_t(sa, t, p, p_ref)`. For the error form use `[out, err] = ricemath.teos10.pt_from_t(sa, t, p, p_ref)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | real full double or single array, or scalar | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |
  | `p_ref` | real full double or single array, or scalar | dbar | reference sea pressure in dbar. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Potential temperature in degrees C.

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa` is below 0, or `p` is below 0, or `p_ref` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_convergence`: the internal search for a temperature does not settle. Use inputs that are nearer to ordinary seawater values.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.pt_from_t(35.16504, 10, 1000, 0));
  ```

  ```text
  9.87914928453
  ```

- **Method:** It keeps entropy constant and finds the temperature with a Newton search.

### `pt0_from_t`

**In plain words:** Tells you what temperature a water parcel would have at the sea surface. You need it to compare water from different depths.

- **Call:** `out = ricemath.teos10.pt0_from_t(sa, t, p)`. For the error form use `[out, err] = ricemath.teos10.pt0_from_t(sa, t, p)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `t` | real full double or single array, or scalar | degrees C | in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. | Any finite number. |
  | `p` | real full double or single array, or scalar | dbar | sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Potential temperature at sea pressure 0, in degrees C.

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa` is below 0, or `p` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_convergence`: the internal search for a temperature does not settle. Use inputs that are nearer to ordinary seawater values.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.pt0_from_t(35.16504, 10, 1000));
  ```

  ```text
  9.87914928453
  ```

- **Method:** It calls `pt_from_t` with a reference pressure of 0.

### `sa_from_sp`

**In plain words:** Changes the salinity that an instrument reports into Absolute Salinity, when you know the local anomaly. Most other functions of this library need Absolute Salinity.

- **Call:** `out = ricemath.teos10.sa_from_sp(sp, delta_sa)`. For the error form use `[out, err] = ricemath.teos10.sa_from_sp(sp, delta_sa)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sp` | real full double or single array, or scalar | none | Practical Salinity. It has no unit. | Any finite number, 0 or more. |
  | `delta_sa` | real full double or single array, or scalar | g/kg | the Absolute Salinity Anomaly in g/kg. You supply it. | Any finite number. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Absolute Salinity in g/kg.

- **Errors:**

  - `ricemath:teos10:invalid_input`: `sp` is not a finite number or is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:invalid_input`: `delta_sa` is not a finite number. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:invalid_input`: the result is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.sa_from_sp(35, 0));
  ```

  ```text
  35.16504
  ```

- **Method:** It multiplies Practical Salinity by a fixed factor and adds the anomaly.

### `sp_from_sa`

**In plain words:** Changes Absolute Salinity into the salinity that an instrument reports, when you know the local anomaly.

- **Call:** `out = ricemath.teos10.sp_from_sa(sa, delta_sa)`. For the error form use `[out, err] = ricemath.teos10.sp_from_sa(sa, delta_sa)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg (grams of salt per kilogram of water). | Any finite number, 0 or more. |
  | `delta_sa` | real full double or single array, or scalar | g/kg | the Absolute Salinity Anomaly in g/kg. You supply it. | Any finite number. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Practical Salinity, with no unit.

- **Errors:**

  - `ricemath:teos10:invalid_input`: `sa` is not a finite number or is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:invalid_input`: `delta_sa` is not a finite number. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:invalid_input`: `sa - delta_sa` is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.sp_from_sa(35.16504, 0));
  ```

  ```text
  35
  ```

- **Method:** It subtracts the anomaly and divides by a fixed factor.

### `sp_from_sr`

**In plain words:** Changes Reference Salinity back into the salinity that an instrument reports.

- **Call:** `out = ricemath.teos10.sp_from_sr(sr)`. For the error form use `[out, err] = ricemath.teos10.sp_from_sr(sr)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sr` | real full double or single array, or scalar | g/kg | Reference Salinity in g/kg. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Practical Salinity, with no unit.

- **Errors:**

  - `ricemath:teos10:invalid_input`: `sr` is not a finite number or is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.sp_from_sr(35.16504));
  ```

  ```text
  35
  ```

- **Method:** It divides Reference Salinity by a fixed factor.

### `sr_from_sp`

**In plain words:** Changes the salinity that an instrument reports into Reference Salinity, a value in g/kg.

- **Call:** `out = ricemath.teos10.sr_from_sp(sp)`. For the error form use `[out, err] = ricemath.teos10.sr_from_sp(sp)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sp` | real full double or single array, or scalar | none | Practical Salinity. It has no unit. | Any finite number, 0 or more. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. Reference Salinity in g/kg.

- **Errors:**

  - `ricemath:teos10:invalid_input`: `sp` is not a finite number or is below 0. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.sr_from_sp(35));
  ```

  ```text
  35.16504
  ```

- **Method:** It multiplies Practical Salinity by a fixed factor.

### `n_squared`

**In plain words:** Tells you how stable the layering of the water is between two measurements. A positive number means stable layers.

- **Call:** `out = ricemath.teos10.n_squared(sa1, ct1, p1, sa2, ct2, p2, grav)`. For the error form use `[out, err] = ricemath.teos10.n_squared(sa1, ct1, p1, sa2, ct2, p2, grav)`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa1` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg at the upper and the lower point. | Finite numbers, more than 0. |
  | `sa2` | real full double or single array, or scalar | g/kg | Absolute Salinity in g/kg at the upper and the lower point. | Finite numbers, more than 0. |
  | `ct1` | real full double or single array, or scalar | degrees C | Conservative Temperature in degrees C at the two points. | Finite numbers. |
  | `ct2` | real full double or single array, or scalar | degrees C | Conservative Temperature in degrees C at the two points. | Finite numbers. |
  | `p1` | real full double or single array, or scalar | dbar | sea pressure in dbar at the two points. | `p1` is 0 or more, and `p2` is more than `p1`. |
  | `p2` | real full double or single array, or scalar | dbar | sea pressure in dbar at the two points. | `p1` is 0 or more, and `p2` is more than `p1`. |
  | `grav` | real full double or single array, or scalar | m/s^2 | gravity in m/s^2. | A finite number, more than 0. |

- **Result:** `out`, a `double` array (or `single` if an input is `single`) with the broadcast input shape. The squared buoyancy frequency in 1/s^2.

- **Errors:**

  - `ricemath:teos10:invalid_input`: an input is not a finite number, `sa1` or `sa2` is 0 or below, `p1` is below 0, `p2` is not more than `p1`, or `grav` is 0 or below. Correct the input to be inside the limits in the table.
  - `ricemath:teos10:no_convergence`: the internal search for a temperature does not settle. Use inputs that are nearer to ordinary seawater values.
  - `ricemath:teos10:no_value`: or the result is too large for the number type. Use smaller inputs.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  fprintf('%.12g\n', ricemath.teos10.n_squared(35.1, 10, 100, 35.2, 9.5, 200, 9.81));
  ```

  ```text
  1.57076307477e-05
  ```

- **Method:** It averages `alpha`, `beta` and density at the midpoint and multiplies by the changes of salinity and temperature.

### `n_squared_profile`

**In plain words:** Gives the stability for a whole column of measurements in one call. You need it for a full profile from a ship or a float.

- **Call:** `[n2, p_mid] = ricemath.teos10.n_squared_profile(sa, ct, p, grav)`. For the error form add a third output: `[n2, p_mid, err] = ...`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sa` | real full double or single vector, at least 2 elements, same length | g/kg | lists with the same length, at least 2, in the units of `n_squared`. | see meaning |
  | `ct` | real full double or single vector, at least 2 elements, same length | degrees C | lists with the same length, at least 2, in the units of `n_squared`. | see meaning |
  | `p` | real full double or single vector, at least 2 elements, same length | dbar | lists with the same length, at least 2, in the units of `n_squared`. | see meaning |
  | `grav` | real full double or single array, or scalar | m/s^2 | gravity in m/s^2. | A finite number, more than 0. |

- **Result:** two column vectors, one element shorter than the inputs. `n2` is the squared buoyancy frequency of each pair in 1/s^2. `p_mid` is the middle pressure of each pair in dbar. The type is `double`, or `single` if an input is `single`.

- **Errors:**

  - `ricemath:teos10:invalid_input`: a list is too short or the lists have different lengths. Pass vectors of equal length with at least 2 elements.
  - `ricemath:teos10:invalid_input`: an input has a wrong class or shape, for example an integer or complex array, or arrays of different size. Pass real `double` or `single` arrays of equal size, or scalars.

- **Example:** the code is the first block. Its printed result is the second block.

  ```matlab
  [n2, p_mid] = ricemath.teos10.n_squared_profile([35.1 35.2 35.3], [10 9.5 9], [0 100 200], 9.81);
  fprintf('%.12g\n', n2);
  ```

  ```text
  1.56098023848e-05
  1.54868785138e-05
  ```

- **Method:** It calls `n_squared` for each pair of neighbouring points.

`dyn_height = ricemath.teos10.geo_strf_dyn_height_trapz(sa, ct, p, p_ref)` and `montgomery = ricemath.teos10.geo_strf_montgomery_trapz(sa, ct, p, p_ref)` take one profile: real vectors `sa` (g/kg), `ct` (degrees C) and `p` (dbar) of equal length, at least 2, and a scalar `p_ref` (dbar). Each gives a column with one value for each bottle, in m^2/s^2. They use trapezoidal integration. `[sa, ct, w_ih] = ricemath.teos10.frazil_properties(sa_bulk, h_bulk, p)` and `frazil_properties_potential(sa_bulk, h_pot_bulk, p)` give the state of seawater with frazil ice. The bulk enthalpies are in J/kg. `[dsa_dct, dsa_dp, dct_dp] = ricemath.teos10.frazil_ratios_adiabatic(sa, p, w_ih)` gives the ratios of adiabatic change. `p` is in dbar; the pressure derivatives are per Pa. The frazil functions are for air-free seawater. They take arrays or scalars. A further output `err` gives the error details.

## Errors

A core error comes from the library. A gateway error comes from the MEX file, for example a wrong class.

- Call with one output: the function throws an error. Catch it with `try` and `catch`. Read `err.identifier` and `err.message`.
- Call with the error output (`[out, err] = ...`): a core error does not throw. `out` is empty and `err` holds the details. On success `err` is empty. Profile calls add `err` after their normal outputs: `[n2, p_mid, err]` or `[tu, rsubrho, p_mid, err]`. On failure all numeric outputs are empty.
- Gateway errors always throw, even when you ask for the error output.

The error structure has these fields:

- `status`: the C status code. It encodes the kind and the argument position.
- `kind_name`: the kind as text, for example `invalid_input`.
- `field`: the name of the argument that failed.
- `reason`: the cause, in words.
- `message`: the full text of the Rust error.
- `expected`, `found`, `index` (`uint64`) and `expected_value`, `found_value` (`double`): present only when the C library sets them.

The error identifiers are:

| Identifier | Cause |
|---|---|
| `ricemath:teos10:invalid_input` | An input is not valid, or has a wrong class or shape. |
| `ricemath:teos10:no_value` | The inputs are valid, but the result has no finite value. |
| `ricemath:teos10:no_convergence` | An internal search did not settle. |
| `ricemath:teos10:null_pointer` | A pointer was null in the C library. |
| `ricemath:teos10:panic` | The C library caught a panic. |
| `ricemath:teos10:unknown_error` | The status code is not known. |
| `ricemath:teos10:usage` | The call form is wrong, for example a wrong number of arguments. |
| `ricemath:teos10:unknown_function` | The function name is not bound. |

## Number types

- Inputs: real, full `double` or `single` arrays. Sparse, complex and integer arrays give `ricemath:teos10:invalid_input`.
- One `single` input makes the whole call single precision. The inputs are rounded to single before the core call. The result is `single`.
- Without a `single` input the call uses double precision. The result is `double`.
- Derivative orders (`ns`, `nt`, `np`) are whole numbers in a floating array. Their sum is at most 2.

### Differences between MATLAB and Octave

- Build: MATLAB uses `mex`. Octave uses `mkoctfile --mex`. The two MEX files are not interchangeable.
- Install: Octave can install the built archive with `pkg('install', '-local', archive)` and load it with `pkg('load', 'ricemath-teos10')`. MATLAB uses `addpath`.
- The project tests build and run the Octave version. They do not build the MATLAB version, because that needs a MATLAB installation.

## Accuracy

The MEX file calls the same Rust code as the other languages. It has no formula of its own. Double-precision results have the same bits as the Rust results. Single-precision results have the same bits as the Rust single-precision results.

The tests replayed 8268 recorded test cases (4134 for each precision) through the MEX file. They compared the result bits, the error status and the error fields with the Rust library. The largest difference is 0 bits. These cases cover the recorded states. They do not cover every possible input, or a MATLAB compiler build.

The Rust library was checked against high-precision references and the `gsw` Python package. The [validation report](https://github.com/ricemath/ricemath-teos10/blob/main/docs/validation-report.json) gives the largest error of each function.


## Freezing with dissolved air

### t_freezing_air

Plain call: `ricemath.teos10.t_freezing_air(sa, p, 1.0)`.

**In plain words:** Tells you the freezing point of seawater that holds dissolved air. Plain call: `t_freezing_air(sa, p, 1.0)` for fully air-saturated water. With fraction 0 you get `t_freezing`.

`sa` is Absolute Salinity in g/kg and `p` is sea pressure in dbar. Both must be finite and nonnegative. The third input is a finite saturation fraction from 0 to 1. The result is in degrees C.

The air lowering is a linear approximation through 2.4 mK at zero salinity and 1.9 mK at 35.16504 g/kg. It has no pressure term. Fraction 0 preserves the air-free result.

An invalid input, undefined result or failed iteration raises an error. Request `[value, err]` to receive the error record instead.

Options: pass any fraction from 0 to 1. Pass `single` inputs to `t_freezing_air` for single precision.

| Function | C export |
|---|---|
| `t_freezing_air` | `rm_teos10_t_freezing_air` |
| `t_freezing_air` with `single` inputs | `rm_teos10_t_freezing_air_f32` |

Single precision call: `ricemath.teos10.t_freezing_air(single(sa), single(p), single(saturation_fraction))`.

```matlab
fprintf('%.12f\n', ricemath.teos10.t_freezing_air(35.16504, 0, 1));
```

```text
-1.921014315441
```

### ct_freezing_air

Plain call: `ricemath.teos10.ct_freezing_air(sa, p, 1.0)`.

**In plain words:** The same freezing point as a Conservative Temperature. Plain call: `ct_freezing_air(sa, p, 1.0)`.

`sa` is Absolute Salinity in g/kg and `p` is sea pressure in dbar. Both must be finite and nonnegative. The third input is a finite saturation fraction from 0 to 1. The result is in degrees C.

The air lowering is a linear approximation through 2.4 mK at zero salinity and 1.9 mK at 35.16504 g/kg. It has no pressure term. Fraction 0 preserves the air-free result.

An invalid input, undefined result or failed iteration raises an error. Request `[value, err]` to receive the error record instead.

Options: pass any fraction from 0 to 1. Pass `single` inputs to `ct_freezing_air` for single precision.

| Function | C export |
|---|---|
| `ct_freezing_air` | `rm_teos10_ct_freezing_air` |
| `ct_freezing_air` with `single` inputs | `rm_teos10_ct_freezing_air_f32` |

Single precision call: `ricemath.teos10.ct_freezing_air(single(sa), single(p), single(saturation_fraction))`.

```matlab
fprintf('%.12f\n', ricemath.teos10.ct_freezing_air(35.16504, 0, 1));
```

```text
-1.918431173806
```

## Uncertainty

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-teos10/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side.

Plain calls do not change. A call with plain numbers gives the same number as before, with the same type and the same errors. This section is for people who measured their inputs and want to know how much the result can vary.

To add uncertainty, replace a number with a scalar struct with the fields `value` and `std_dev`: the measured value and its standard deviation, in the unit of the value. A temperature has a standard deviation in kelvin, as a difference. Plain numbers and structs can be mixed in one call, and a `std_dev` of 0 is an exact input. The plain call and the uncertain call side by side:

```matlab
% Plain call: a number.
fprintf('%.6f\n', ricemath.teos10.rho_t(35, 10, 1000));    % prints: 1031.305621

% Uncertain call: the same function, with a struct for each measured input.
r = ricemath.teos10.rho_t(struct('value', 35, 'std_dev', 0.01), ...
                          struct('value', 10, 'std_dev', 0.02), 1000);
fprintf('%.6f %.4g\n', r.value, r.std_dev);    % prints: 1031.305621 0.008586
fprintf('%.4g ', r.gradient); fprintf('\n');    % prints: 0.7703 -0.1895 0.004434
```

The inputs count as independent. If two inputs are not independent, use the gradient `g` (the partial derivatives of the result, one for each input in the order of the plain function) and the correlation `r` of the two inputs: the variance of the result is the sum over i and j of `g(i) * g(j) * u(i) * u(j) * r(i,j)`, with `u` the standard deviations. For two inputs with a correlation of 0.5:

```matlab
g = r.gradient;
variance = (g(1) * 0.01)^2 + (g(2) * 0.02)^2 + 2 * 0.5 * g(1) * 0.01 * g(2) * 0.02;
fprintf('%.4g\n', sqrt(variance));    % prints: 0.006672
```

The result is a scalar struct with these fields:

- `value`: the same number, with the same bits, as the plain call.
- `std_dev`: the standard deviation of the result.
- `gradient`: a row vector of the partial derivatives of the result.
- `unavailable`: a struct that maps an output name to the reason when that output has no standard deviation. That output is `NaN` and the other outputs are normal. If no output is left, the call throws `ricemath:teos10:unavailable`.

When the value plus or minus 2 standard deviations of an input leaves its range, the call returns the full result and calls `warning` with the identifier `ricemath:teos10:near_limit` and a text that names the input. A value outside the range throws an error, as in the plain call. A function with several results (for example `frazil_properties`) gives one struct for each output. A `std_dev` that is negative, infinite or NaN throws an error that names `std_dev`. An array of structs is not supported and throws an error. Only the scalar struct is looked for, and only after the plain path finds an argument that is not a number.

An `Uncertain` value of the RiceMath uncertain library is a handle that MATLAB holds in a plain double, so it cannot be recognized. The library does not try to detect it: pass a struct with `value` and `std_dev`. If you pass the handle in a plain double, the call treats it as a plain number.

## Release notes

Newest first. Install the package from MATLAB File Exchange when this version is available. If the registry does not have this version, build it from a checkout as described above.

- Unreleased: new functions `coriolis` and `geostrophic_velocity`, `geo_strf_dyn_height_trapz`, `geo_strf_montgomery_trapz`, `frazil_ratios_adiabatic`, `frazil_properties` and `frazil_properties_potential`.
- The functions are the same as in the Rust crate 0.1.1 (2026-12-08). That release has the same 38 functions as 0.1.0.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-teos10/blob/main/CHANGELOG.md).

## Help

Open an issue at [the issues page](https://github.com/ricemath/ricemath-teos10/issues).

Not in this language: gibbs_u, gibbs_propagate, gibbs_ice_u, gibbs_ice_propagate.

## Bulk call

`[values, status] = ricemath_teos10_bulk('rho', sa, ct, p)` runs a function for a whole column with one call into the C library. An input with one element is used for every row. A bad row has NaN in `values` and its code in `status`; a good row has status 0 and the same value as the plain function.

### Statistics in the bulk call

`[values, status, stats] = ricemath_teos10_bulk('rho', sa, ct, p, 'Limits', [1020 1026], 'Histogram', [1015 1035 8], 'Groups', ids, 'FirstRow', 0)` gives the statistics of the results as a third output. The named parameters follow the inputs. The C library counts the rows; no MATLAB loop runs. A call with no named parameter and two outputs works as before. A failed row is counted and left out of the other statistics.

The struct `stats` has the fields `first_row`, `summary` (`count`, `failed`, `mean`, `m2`, `variance`, `min_row`, `min_value`, `max_row`, `max_value`), `limits` (`limit`, `below`, `at_or_above`), `histogram` (`low`, `high`, `counts`, `below`, `above`) and `groups` (a struct array of summaries). The mean, the smallest and the largest value are NaN when no row is valid. Give `'Stats', stats` to go on over the next chunk of a file. `ricemath_teos10_bulk_stats(...)` makes empty statistics with the same named parameters. `ricemath_teos10_bulk_merge(a, b)` joins the statistics of two parts of a split run; it is an error when the limits, the histogram or the number of groups differ.

`ricemath_teos10_summary_merge(a, b)` returns the summary of both parts through the C library. The input summaries retain their values.

## Technical notes

These notes are for people who maintain the binding.

### Package archive

`build_pkg(out_dir, mex_file)` writes only under `out_dir`. It removes its staging directory and returns `ricemath-teos10-0.1.2.tar.gz`. The archive has `DESCRIPTION`, an `INDEX` built from `tools/matlab/gen_mex.py --list`, both licences, the `COPYING` file that Octave needs (MIT text), and `inst/` with the helper, the generated namespace and the MEX file. To use the installed copy, remove the three checkout binding paths first, then load the package. To remove it later, use `pkg('uninstall', '-local', 'ricemath-teos10')`.

MATLAB compilation and `checkcode` need the owner's MATLAB installation (D54). The gate does not run them.

### Bits

The gateway calls the Rust C library. Double results keep the Rust `f64` bits. Single inputs are rounded before the core call, and single results keep the Rust `f32` bits. The gate replays all 8268 native fixture rows (4134 per precision) and compares result bits, status and fields. The replay test pins the functions that have no native fixture rows. The profile tests also compare with pair calls.

### Lint and tests

Run `nice -n 10 tools/gate.sh` from the repository root. Its last line must be `GATE GREEN`. The MATLAB steps check the generated files with `python3 -I tools/matlab/gen_mex.py --check`, run miss_hit `mh_style`, `mh_lint` and `mh_metric`, lint the C gateway with GCC (and clang-tidy and cppcheck when present), build with `mkoctfile --mex`, produce the native fixture results, and run every `matlab/tests/test_*.m` through `run_tests`.

For a focused run after the MEX build:

```sh
octave --no-gui --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); assert(test('test_docs')); assert(test('test_pkg'));"
```

`test_docs.m` compares the example script and its output with this page and names the first differing line. It runs every function example of this page and compares its output with the block after it. It checks that the index names every bound function. A mutation test checks the rejection. The Rust test `tests/matlab_page.rs` replays the same function examples through the Rust library, so the Rust gate step checks them without Octave.

`test_pkg.m` builds the package and installs it into a temporary prefix in a child Octave process. It removes the checkout paths, loads the package, calls it in both precisions, uninstalls it and removes the temporary folders. It also checks the archive metadata, the licences, the wrappers and the function index, and that staging is removed. It rejects a missing MEX file before it makes an output folder. All Octave tests finish in under one minute.

Lint exceptions need a reason and the smallest scope. The MATLAB syntax is `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`. The generator checks the generated wrappers and excludes them by a generated miss_hit configuration.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
