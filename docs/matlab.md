# MATLAB and Octave binding

## Status

The `ricemath.teos10` functions call the C library through one MEX gateway.
They are not published, including on MATLAB File Exchange. The Octave package
contains a prebuilt MEX file for the platform and Octave ABI used to build it;
rebuild it for another platform or ABI. No MATLAB licence is supplied or needed
for the Octave gate. Python 3 is needed to list functions when building the tarball.

## Build with Octave

From the repository root, with Rust, Cargo, Octave >= 8 and `mkoctfile` installed:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-teos10-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_teos10_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_teos10_mex.mex
```

In Octave, starting in the repository root:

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
staging directory and returns `ricemath-teos10-0.1.1.tar.gz`. The archive has
`DESCRIPTION`, an `INDEX` built from `tools/matlab/gen_mex.py --list`, both
licences, the Octave-required `COPYING` (MIT text), and `inst/` with the helper,
generated namespace and MEX file. To use the installed copy, remove the three
checkout binding paths first, then load the package. To remove it later, use
`pkg('uninstall', '-local', 'ricemath-teos10')`.

## Build with MATLAB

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
MATLAB compilation and `checkcode` require the owner's MATLAB installation;
they are owner steps (D54), and are not run by the gate. The Octave `pkg`
commands are for Octave; MATLAB uses the paths directly.

## API

All names in the table have prefix `ricemath.teos10.`. The C column is the f64
export; append `_f32` for its f32 twin. Calls accept real, full `double` or
`single` arrays. Any `single` input selects f32 for all floating inputs and
results; otherwise the call uses f64. Scalars broadcast over equal-sized
arrays; mismatched nonscalar shapes, sparse, complex and integer arrays are
rejected. Gibbs orders are nonnegative integral values carried in floating
inputs, with total order at most two.

`sa`, `sr`, `delta_sa` use g/kg; `sp` is dimensionless; `t`, `pt`, `ct`, `t_ih`
use degrees C (ITS-90); `p`, `p_ref` use sea pressure in dbar. Pressure
derivatives are per Pa. `h` is J/kg, `entropy` J/(kg K), `rho` kg/m³,
`grav` m/s², `lat` degrees, `z` metres, and `w_ih` an ice mass fraction.
Freezing uses air-free seawater; salinity anomalies and gravity are supplied
by the caller. See [C API](c-api.md) for domains and physical meanings.

Scalar function results are arrays named `out`, with the broadcast input
shape. Profile inputs are equal-length row or column vectors with at least
two bottles, and increasing pressures; gravity is a scalar. Profile outputs
are columns one shorter than the inputs. They are separate return values,
not structure fields: `n2` (1/s²), `tu` (degrees), `rsubrho` (dimensionless),
`p_mid` (dbar).

| C export | MATLAB call | Arguments | Result fields |
|---|---|---|---|
| `rm_teos10_adiabatic_lapse_rate_ice` | `ricemath.teos10.adiabatic_lapse_rate_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_alpha` | `ricemath.teos10.alpha(sa, ct, p)` | `sa, ct, p` | `out` |
| `rm_teos10_alpha_on_beta` | `ricemath.teos10.alpha_on_beta(sa, ct, p)` | `sa, ct, p` | `out` |
| `rm_teos10_alpha_wrt_t` | `ricemath.teos10.alpha_wrt_t(sa, t, p)` | `sa, t, p` | `out` |
| `rm_teos10_alpha_wrt_t_ice` | `ricemath.teos10.alpha_wrt_t_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_beta` | `ricemath.teos10.beta(sa, ct, p)` | `sa, ct, p` | `out` |
| `rm_teos10_beta_const_t` | `ricemath.teos10.beta_const_t(sa, t, p)` | `sa, t, p` | `out` |
| `rm_teos10_chem_potential_relative_t` | `ricemath.teos10.chem_potential_relative_t(sa, t, p)` | `sa, t, p` | `out` |
| `rm_teos10_chem_potential_water_ice` | `ricemath.teos10.chem_potential_water_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_chem_potential_water_t` | `ricemath.teos10.chem_potential_water_t(sa, t, p)` | `sa, t, p` | `out` |
| `rm_teos10_cp_ice` | `ricemath.teos10.cp_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_cp_t` | `ricemath.teos10.cp_t(sa, t, p)` | `sa, t, p` | `out` |
| `rm_teos10_ct_freezing` | `ricemath.teos10.ct_freezing(sa, p)` | `sa, p` | `out` |
| `rm_teos10_ct_from_enthalpy` | `ricemath.teos10.ct_from_enthalpy(sa, h, p)` | `sa, h, p` | `out` |
| `rm_teos10_ct_from_entropy` | `ricemath.teos10.ct_from_entropy(sa, entropy)` | `sa, entropy` | `out` |
| `rm_teos10_ct_from_pt` | `ricemath.teos10.ct_from_pt(sa, pt)` | `sa, pt` | `out` |
| `rm_teos10_ct_from_t` | `ricemath.teos10.ct_from_t(sa, t, p)` | `sa, t, p` | `out` |
| `rm_teos10_ct_maxdensity` | `ricemath.teos10.ct_maxdensity(sa, p)` | `sa, p` | `out` |
| `rm_teos10_dilution_coefficient_t` | `ricemath.teos10.dilution_coefficient_t(sa, t, p)` | `sa, t, p` | `out` |
| `rm_teos10_dynamic_enthalpy` | `ricemath.teos10.dynamic_enthalpy(sa, ct, p)` | `sa, ct, p` | `out` |
| `rm_teos10_enthalpy` | `ricemath.teos10.enthalpy(sa, ct, p)` | `sa, ct, p` | `out` |
| `rm_teos10_enthalpy_ice` | `ricemath.teos10.enthalpy_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_enthalpy_t` | `ricemath.teos10.enthalpy_t(sa, t, p)` | `sa, t, p` | `out` |
| `rm_teos10_entropy_from_ct` | `ricemath.teos10.entropy_from_ct(sa, ct)` | `sa, ct` | `out` |
| `rm_teos10_entropy_from_pt` | `ricemath.teos10.entropy_from_pt(sa, pt)` | `sa, pt` | `out` |
| `rm_teos10_entropy_ice` | `ricemath.teos10.entropy_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_entropy_t` | `ricemath.teos10.entropy_t(sa, t, p)` | `sa, t, p` | `out` |
| `rm_teos10_gibbs` | `ricemath.teos10.gibbs(ns, nt, np, sa, t, p)` | `ns, nt, np, sa, t, p` | `out` |
| `rm_teos10_gibbs_ice` | `ricemath.teos10.gibbs_ice(nt, np, t, p)` | `nt, np, t, p` | `out` |
| `rm_teos10_grav` | `ricemath.teos10.grav(lat, z)` | `lat, z` | `out` |
| `rm_teos10_helmholtz_energy_ice` | `ricemath.teos10.helmholtz_energy_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_internal_energy` | `ricemath.teos10.internal_energy(sa, ct, p)` | `sa, ct, p` | `out` |
| `rm_teos10_internal_energy_ice` | `ricemath.teos10.internal_energy_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_internal_energy_t` | `ricemath.teos10.internal_energy_t(sa, t, p)` | `sa, t, p` | `out` |
| `rm_teos10_kappa` | `ricemath.teos10.kappa(sa, ct, p)` | `sa, ct, p` | `out` |
| `rm_teos10_kappa_const_t` | `ricemath.teos10.kappa_const_t(sa, t, p)` | `sa, t, p` | `out` |
| `rm_teos10_kappa_ice` | `ricemath.teos10.kappa_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_kappa_t` | `ricemath.teos10.kappa_t(sa, t, p)` | `sa, t, p` | `out` |
| `rm_teos10_kappa_t_ice` | `ricemath.teos10.kappa_t_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_latentheat_melting` | `ricemath.teos10.latentheat_melting(sa, p)` | `sa, p` | `out` |
| `rm_teos10_melting_ice_equilibrium_sa_ct_ratio` | `ricemath.teos10.melting_ice_equilibrium_sa_ct_ratio(sa, p)` | `sa, p` | `out` |
| `rm_teos10_melting_ice_sa_ct_ratio` | `ricemath.teos10.melting_ice_sa_ct_ratio(sa, ct, p, t_ih)` | `sa, ct, p, t_ih` | `out` |
| `rm_teos10_n_squared` | `ricemath.teos10.n_squared(sa1, ct1, p1, sa2, ct2, p2, grav)` | `sa1, ct1, p1, sa2, ct2, p2, grav` | `out` |
| `rm_teos10_n_squared_profile` | `ricemath.teos10.n_squared_profile(sa, ct, p, grav)` | `sa, ct, p, grav` | `n2, p_mid` |
| `rm_teos10_pot_enthalpy_from_pt` | `ricemath.teos10.pot_enthalpy_from_pt(sa, pt)` | `sa, pt` | `out` |
| `rm_teos10_pot_enthalpy_ice_freezing` | `ricemath.teos10.pot_enthalpy_ice_freezing(sa, p)` | `sa, p` | `out` |
| `rm_teos10_pressure_coefficient_ice` | `ricemath.teos10.pressure_coefficient_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_pressure_freezing_ct` | `ricemath.teos10.pressure_freezing_ct(sa, ct)` | `sa, ct` | `out` |
| `rm_teos10_pt0_from_t` | `ricemath.teos10.pt0_from_t(sa, t, p)` | `sa, t, p` | `out` |
| `rm_teos10_pt0_from_t_ice` | `ricemath.teos10.pt0_from_t_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_pt_from_ct` | `ricemath.teos10.pt_from_ct(sa, ct)` | `sa, ct` | `out` |
| `rm_teos10_pt_from_entropy` | `ricemath.teos10.pt_from_entropy(sa, entropy)` | `sa, entropy` | `out` |
| `rm_teos10_pt_from_t` | `ricemath.teos10.pt_from_t(sa, t, p, p_ref)` | `sa, t, p, p_ref` | `out` |
| `rm_teos10_pt_from_t_ice` | `ricemath.teos10.pt_from_t_ice(t, p, p_ref)` | `t, p, p_ref` | `out` |
| `rm_teos10_rho` | `ricemath.teos10.rho(sa, ct, p)` | `sa, ct, p` | `out` |
| `rm_teos10_rho_ice` | `ricemath.teos10.rho_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_rho_t` | `ricemath.teos10.rho_t(sa, t, p)` | `sa, t, p` | `out` |
| `rm_teos10_sa_freezing_from_ct` | `ricemath.teos10.sa_freezing_from_ct(ct, p)` | `ct, p` | `out` |
| `rm_teos10_sa_freezing_from_t` | `ricemath.teos10.sa_freezing_from_t(t, p)` | `t, p` | `out` |
| `rm_teos10_sa_from_rho` | `ricemath.teos10.sa_from_rho(rho, ct, p)` | `rho, ct, p` | `out` |
| `rm_teos10_sa_from_sp` | `ricemath.teos10.sa_from_sp(sp, delta_sa)` | `sp, delta_sa` | `out` |
| `rm_teos10_sigma0` | `ricemath.teos10.sigma0(sa, ct)` | `sa, ct` | `out` |
| `rm_teos10_sigma1` | `ricemath.teos10.sigma1(sa, ct)` | `sa, ct` | `out` |
| `rm_teos10_sigma2` | `ricemath.teos10.sigma2(sa, ct)` | `sa, ct` | `out` |
| `rm_teos10_sigma3` | `ricemath.teos10.sigma3(sa, ct)` | `sa, ct` | `out` |
| `rm_teos10_sigma4` | `ricemath.teos10.sigma4(sa, ct)` | `sa, ct` | `out` |
| `rm_teos10_sound_speed` | `ricemath.teos10.sound_speed(sa, ct, p)` | `sa, ct, p` | `out` |
| `rm_teos10_sound_speed_ice` | `ricemath.teos10.sound_speed_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_sound_speed_t` | `ricemath.teos10.sound_speed_t(sa, t, p)` | `sa, t, p` | `out` |
| `rm_teos10_sp_from_sa` | `ricemath.teos10.sp_from_sa(sa, delta_sa)` | `sa, delta_sa` | `out` |
| `rm_teos10_sp_from_sr` | `ricemath.teos10.sp_from_sr(sr)` | `sr` | `out` |
| `rm_teos10_specvol` | `ricemath.teos10.specvol(sa, ct, p)` | `sa, ct, p` | `out` |
| `rm_teos10_specvol_anom_standard` | `ricemath.teos10.specvol_anom_standard(sa, ct, p)` | `sa, ct, p` | `out` |
| `rm_teos10_specvol_ice` | `ricemath.teos10.specvol_ice(t, p)` | `t, p` | `out` |
| `rm_teos10_specvol_t` | `ricemath.teos10.specvol_t(sa, t, p)` | `sa, t, p` | `out` |
| `rm_teos10_sr_from_sp` | `ricemath.teos10.sr_from_sp(sp)` | `sp` | `out` |
| `rm_teos10_stability_ratio` | `ricemath.teos10.stability_ratio(sa1, ct1, p1, sa2, ct2, p2)` | `sa1, ct1, p1, sa2, ct2, p2` | `out` |
| `rm_teos10_t_freezing` | `ricemath.teos10.t_freezing(sa, p)` | `sa, p` | `out` |
| `rm_teos10_t_freezing_dp` | `ricemath.teos10.t_freezing_dp(sa, p)` | `sa, p` | `out` |
| `rm_teos10_t_freezing_dsa` | `ricemath.teos10.t_freezing_dsa(sa, p)` | `sa, p` | `out` |
| `rm_teos10_t_from_ct` | `ricemath.teos10.t_from_ct(sa, ct, p)` | `sa, ct, p` | `out` |
| `rm_teos10_t_from_pt0_ice` | `ricemath.teos10.t_from_pt0_ice(pt0, p)` | `pt0, p` | `out` |
| `rm_teos10_turner_angle` | `ricemath.teos10.turner_angle(sa1, ct1, p1, sa2, ct2, p2)` | `sa1, ct1, p1, sa2, ct2, p2` | `out` |
| `rm_teos10_turner_profile` | `ricemath.teos10.turner_profile(sa, ct, p)` | `sa, ct, p` | `tu, rsubrho, p_mid` |

`ricemath.teos10.functions()` lists bound function names (the generator's
`--list`); `ricemath.teos10.version()` returns `rm_teos10_version()` as text.
The five buffer APIs `ct_first_derivatives`, `ct_first_derivatives_wrt_t`,
`pt_first_derivatives`, `melting_ice_into_seawater` and
`ct_freezing_first_derivatives` are not bound; use the C API for them.

For a scalar-result function, `out = ricemath.teos10.rho_t(sa, t, p)` throws
on a core error; `[out, err] = ricemath.teos10.rho_t(sa, t, p)` returns an empty
`out` and error details instead. On success `err` is empty. Profile calls
append the optional error output after their normal outputs:
`[n2, p_mid, err]` or `[tu, rsubrho, p_mid, err]`. On failure all requested
numeric outputs are empty, including results computed before an array error.

The error structure has `status` (C code), `kind_name`, `field`, `reason` and
`message` (Rust Display text). Optional C numeric details are present only
when set: `expected`, `found`, `index` are `uint64`; `expected_value` and
`found_value` are double. A C status encodes kind and argument position as
described in the C API; `field` gives the core argument name.

Thrown core identifiers are `ricemath:teos10:invalid_input`,
`ricemath:teos10:no_value`, `ricemath:teos10:no_convergence`,
`ricemath:teos10:null_pointer`, `ricemath:teos10:panic` and
`ricemath:teos10:unknown_error`. Gateway shape and type errors use
`ricemath:teos10:invalid_input`, call-form errors `ricemath:teos10:usage`,
and unknown dispatch names `ricemath:teos10:unknown_function`. Gateway errors
throw even when an optional error output is requested.

## Bits

The gateway calls the Rust C library without reimplementing formulas. f64
outputs retain Rust f64 bits; f32 inputs are rounded before the core call,
and f32 outputs retain Rust f32 bits. The gate replays all 8268 native
fixture rows (4134 per precision), comparing result bits, status and fields.
The replay test pins functions without native fixture rows; profile tests
also compare with pair calls. These checks cover the fixture states, not
every possible input or a MATLAB compiler build.

## Lint and tests

Run `nice -n 10 tools/gate.sh` from the repository root. Its last line must
be `GATE GREEN`. MATLAB steps check generated files with
`python3 -I tools/matlab/gen_mex.py --check`; run miss_hit `mh_style`,
`mh_lint` and `mh_metric`; lint the C gateway with GCC (plus clang-tidy and
cppcheck when available); build with `mkoctfile --mex`; produce native
fixture results; then run every `matlab/tests/test_*.m` via `run_tests`.
No generator or fixture edits are needed to run the tests.

For a focused run after building the MEX file:

```sh
octave --no-gui --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); assert(test('test_docs')); assert(test('test_pkg'));"
```

`test_docs.m` compares the exact script and output below and names the
first differing output line; a mutation test checks this rejection.
`test_pkg.m` builds and installs into a temporary prefix and package list in
a child Octave process, removes checkout binding paths, loads the package,
calls it in both precisions, uninstalls it, and removes temporary folders
with `onCleanup`. The child keeps user package settings untouched.
The package test also checks archive metadata, licences, wrappers and the
function index, verifies that staging is removed, and rejects a missing MEX
file before creating an output folder. Child errors return a failing exit code.
All Octave tests must finish in under one minute.

Lint exceptions require a reason and the smallest scope. MATLAB syntax is
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>`. Generated wrappers are checked by the
generator and excluded by their generated miss_hit configuration. No new
lint exception is needed here.

## Example

[`matlab/examples/example.m`](../matlab/examples/example.m) uses five
modules and one core error in the two-output form. Each number uses `%.12g`.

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
