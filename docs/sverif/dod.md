SVERIF definitions of done, written from the inputs only, 2026-12-06, base f7e09796

Input limits. Read: PLAN.md (section "Scope of release 0.1", design points C1 to C11), the names, fields and function lists of spec/ (21 files, all `status: implemented`), the `pub use` lines of src/lib.rs, the function names of capi/include/ricemath_teos10.h, and the names of wasm/, go/, go/cgo/ and python/ricemath_teos10/. Not read: function bodies, tests, tools/oracle, fixture values. The upstream source (gsw, IAPWS-08, IAPWS-09, IAPWS-06, TEOS-10 manual) was not opened: the GSW-C source is on the source denylist and no release text is in the repository. SKIPPED: upstream public-function list (D1.9 uses the spec names and the PLAN.md list only). No download was tried. Spec files hold more functions than the PLAN.md scope list (ice, melting, entropy and others); the done bar is the spec list.

Check routes: O = oracle (mpmath 60 digits, tools/oracle), X = gsw package float64, P = property test. "Fresh point" = an input not in tests/fixtures/, drawn by SVERIF-2.

| id | statement | input | check by SVERIF-2 |
|---|---|---|---|
| D1.1 | The Gibbs function `gibbs(ns, nt, np, sa, t, p)` exists for f32 and f64 with derivative orders up to 2 | PLAN.md scope bullet 1; spec/gibbs.yaml | `grep -n 'pub fn gibbs' src/gibbs.rs`; call orders (0,0,0) to (0,0,2) |
| D1.2 | `pt_from_t` and `pt0_from_t` exist for f32 and f64 | PLAN.md bullet 1; spec/potential.yaml | grep signatures vs spec `signatures` |
| D1.3 | The 7 `*_t` density functions exist: rho_t, specvol_t, alpha_wrt_t, beta_const_t, kappa_t, kappa_const_t, sound_speed_t | PLAN.md bullet 2; spec/density.yaml | grep in src/density.rs and lib.rs `pub use` |
| D1.4 | The 4 energy functions exist: entropy_t, enthalpy_t, internal_energy_t, cp_t | PLAN.md bullet 2; spec/energy.yaml | grep in src/energy.rs |
| D1.5 | The 3 chemical functions exist: chem_potential_water_t, chem_potential_relative_t, dilution_coefficient_t | PLAN.md bullet 2; spec/chemical.yaml | grep in src/chemical.rs |
| D1.6 | The 5 conservative functions exist: pot_enthalpy_from_pt, ct_from_pt, pt_from_ct, ct_from_t, t_from_ct | PLAN.md bullet 3; spec/conservative.yaml | grep in src/conservative.rs |
| D1.7 | The 6 CT functions exist: rho, specvol, alpha, beta, sound_speed, sigma0 | PLAN.md bullet 4; spec/ct_props.yaml | grep in src/ct_props.rs |
| D1.8 | The 4 salinity functions exist: sr_from_sp, sp_from_sr, sa_from_sp (with delta_sa), sp_from_sa | PLAN.md bullet 5; spec/salinity.yaml | grep in src/salinity.rs |
| D1.9 | Each upstream public function of the gsw seawater, ice and conversion modules is in the spec lists or in the PLAN.md "Later, not in 0.1" list: 75-term polynomial, delta_SA atlas, air-saturated freezing, gravity from latitude, geostrophic and dynamic height, ice-seawater melting and frazil. Any other name is a finding | PLAN.md lines 46-48; spec `functions` fields | list `dir(gsw)` names (names only, no source) and diff against spec and PLAN.md; SKIPPED here: gsw not opened |
| D1.10 | `gibbs_ice` and `rho_ice` exist for f32 and f64 | PLAN.md bullet 6; spec/ice.yaml | grep in src/ice.rs |
| D1.11 | `t_freezing` and `ct_freezing` exist for f32 and f64 | PLAN.md bullet 6; spec/freezing.yaml | grep in src/freezing.rs |
| D1.12 | `n_squared` (two bottles) and `n_squared_profile` exist for f32 and f64 | PLAN.md bullet 6; spec/stability.yaml | grep in src/stability.rs |
| D1.13 | The constants SSO, UPS, CP0, T0, P0, DBAR_TO_PA exist with the C2 values 35.16504, 1.0047154285714286, 3991.86795711963, 273.15, 101325, 1e4 | PLAN.md C2; src/constants.rs | grep values; compare with the IAPWS values in the spec citations |
| D1.14 | The type `Float` is sealed and implemented for f32 and f64 only with the operations of C1; `Error` is `#[non_exhaustive]` with InvalidInput, NoValue, NoConvergence, and has Display and core::error::Error | PLAN.md C1, C3; src/float.rs, src/error.rs | grep; compile a downstream impl of `Float` and expect failure |
| D1.15 | Every function named in a spec `functions` field exists as `pub fn` in its module with the spec `signatures` | spec/*.yaml fields functions, signatures | script: parse the 21 specs and grep each name and signature in src/ |
| D1.16 | The functions of specs beyond the PLAN.md list (ct_derivs, ct_props2, ct_props3, entropy_conv, freezing2, freezing3, ice_props, ice_props2, melting, turner) exist; those not re-exported at the crate root are public in their module | spec/*.yaml row fields | grep `pub mod` in src/lib.rs and `pub fn` in modules |
| D1.17 | No `todo!`, `unimplemented!`, stub error or `status: planned` remains | AGENTS.md 3.3, 3.4 | `grep -rn 'todo!\|unimplemented!' src`; `grep -L 'status: implemented' spec/*.yaml`; `python tools/check_specs.py` |
| D2.1 | Each `*_t` density function agrees with its spec formula at fresh points (SA 0 to 42, t -2 to 40, p 0 to 10000) within the spec tolerance | spec/density.yaml formula, validation | draw 20 points per function with route O; compare |
| D2.2 | The same functions agree with gsw route X at the same points (alpha, beta, N^2 only coarsely, per C9) | PLAN.md route X | gsw call vs crate, tolerance of the spec |
| D2.3 | The 4 energy functions agree with route O and X at fresh points | spec/energy.yaml | as D2.1 |
| D2.4 | The 3 chemical functions agree with route O and X at fresh points | spec/chemical.yaml | as D2.1 |
| D2.5 | `gibbs` at all orders up to 2 agrees with route O and gsw.gibbs at fresh points to 1e-14 relative | PLAN.md Sources paragraph | fresh points; relative error |
| D2.6 | `pt_from_t` and `pt0_from_t` agree with route O (root of g_t equality) at fresh points, including p_ref other than 0 | PLAN.md C7; spec/potential.yaml | route O points |
| D2.7 | The 5 conservative functions agree with route O and X at fresh points | PLAN.md C7; spec/conservative.yaml | as D2.1 |
| D2.8 | The 6 CT functions agree with route O and X (exact Gibbs route, not the 75-term polynomial) at fresh points | PLAN.md adjustment 1; spec/ct_props.yaml | as D2.1 |
| D2.9 | The 4 salinity functions agree with route O and X; sa_from_sp with delta_sa 0 equals sr_from_sp | PLAN.md adjustment 2; spec/salinity.yaml | fresh Sp; identity |
| D2.10 | `gibbs_ice` (all orders) and `rho_ice` agree with route O and gsw.gibbs_ice at fresh points t -30 to 0, p 0 to 10000 | PLAN.md C8; spec/ice.yaml | fresh points |
| D2.11 | `t_freezing` and `ct_freezing` agree with route O and X (saturation 0) at fresh points | PLAN.md adjustment 3; spec/freezing.yaml | fresh points |
| D2.12 | `n_squared` and the profile agree with route O and X with the caller gravity | PLAN.md adjustment 4; spec/stability.yaml | fresh two-bottle and 5-level profile |
| D2.13 | Each function of the other 10 specs agrees with its spec formula and route X at fresh points | spec/*.yaml formula fields | as D2.1 |
| D2.14 | The f32 result of each function is within the f32 bound of the spec (k eps scale, eps 2^-23) of route O at fresh points | PLAN.md C9 | compute f32, compare with O |
| D2.15 | The f64 result is within k eps scale (k 16 without root, 32 with root) of route O at fresh points | PLAN.md C9 | compare |
| D3.1 | At each `range_note` end of each spec (lowest and highest valid SA, t, p) the function returns a finite value equal to O within the spec tolerance | spec `range_note` fields | script from the specs; points at both ends |
| D3.2 | Just outside each range end where the spec states an error, the function returns that error, not a number | spec `range_note`, `validation` | points just outside |
| D3.3 | For NaN in each float input of each function the result is `InvalidInput` naming that input | PLAN.md C3 | NaN in each argument, in turn |
| D3.4 | For +inf and -inf in each float input the result is `InvalidInput` (or the spec-stated variant) | PLAN.md C3 | infinity in each argument |
| D3.5 | For sa < 0 and p < 0 the check_state functions return `InvalidInput`; t < 0 is accepted | PLAN.md C3 | negative values |
| D3.6 | A function with an SA derivative returns `InvalidInput` for sa = 0 | PLAN.md C3 | sa = 0 call per such function |
| D3.7 | For sa = 0, 0, and the subnormal 1e-310 (f64) and 1e-40 (f32) each function returns a finite value or `NoValue`, never a panic or NaN | PLAN.md C3 | call each function |
| D3.8 | For the largest finite f64 and f32 in each input the function returns an error or a finite value, never NaN or inf as `Ok` | PLAN.md C3 (non-finite result is `NoValue`) | f64::MAX and f32::MAX per argument |
| D3.9 | Where f32 overflows or loses range and f64 does not (pressure times 1e4 to Pa, large SA), the f32 function returns `NoValue` or a finite correct value, not a silent wrong one | PLAN.md C1, C2 | f32 at p 3e38 and at p 1e10 vs f64 |
| D3.10 | Each variant of `Error` (InvalidInput, NoValue, NoConvergence) is reachable from a public call | PLAN.md C3, C6 | find an input per variant; NoConvergence by a root function at a state with a zero slope, else report as unreachable |
| D3.11 | The Newton iteration stops in at most 50 steps and gives `NoConvergence` for a zero slope or a non-finite step | PLAN.md C6 | a root function at a point where the slope vanishes; step count read |
| D3.12 | The regime switch of the freezing root (state below the freezing line, p high) and of pt (p_ref equal to p returns t) are continuous: values on both sides agree within the tolerance | PLAN.md C7 | points either side; pt_from_t(sa,t,p,p) == t |
| D3.13 | Input errors report the first bad argument in argument order | PLAN.md C3 | two bad arguments; read the name |
| D3.14 | The profile functions return `InvalidInput` for a length below 2 or unequal slices, and do not write out of range | spec/stability.yaml, turner.yaml | calls with lengths 0, 1, 2 and unequal |
| D4.1 | specvol_t * rho_t = 1 within 4 eps at fresh points | spec/density.yaml | product |
| D4.2 | g_p > 0 and g_tt < 0 (so rho_t > 0, cp_t > 0, sound_speed_t > 0) over the valid grid | PLAN.md route P | grid scan |
| D4.3 | Density increases with SA at fixed t, p | field (haline contraction beta > 0) | scan; sign of beta |
| D4.4 | Potential temperature falls with depth at fixed in-situ t for warm or salty water: pt_from_t(sa,t,p,0) <= t for p >= 0 on the checked grid. Cold low-SA water is an exception (counterexample pt0_from_t(0.5,-1,4321) = -0.98467..., route O agrees); the crate must match route O there | PLAN.md route P | scan; pt0_from_t == pt_from_t(.,.,.,0) |
| D4.5 | Round trip: t_from_ct(sa, ct_from_t(sa,t,p), p) = t within the root tolerance | PLAN.md C7; spec/conservative.yaml | fresh points |
| D4.6 | Round trip: pt_from_ct(sa, ct_from_pt(sa,pt)) = pt | spec/conservative.yaml | fresh points |
| D4.7 | Round trip: sp_from_sr(sr_from_sp(sp)) = sp; sp_from_sa(sa_from_sp(sp, d), d) = sp | spec/salinity.yaml | fresh points |
| D4.8 | Freezing line: ct_freezing falls with p and with SA; at the returned t_freezing the seawater and ice chemical potentials are equal within the root tolerance | PLAN.md C7; spec/freezing.yaml | scan; g - sa g_s - g_ice residual |
| D4.9 | Ice density rho_ice is below 1000 kg/m3 at t 0 and p 0 and is about 917 at -10 C | spec/ice.yaml | value read; route O |
| D4.10 | Identities: entropy_t = -g_t; enthalpy_t = g - (T0 + t) g_t; internal_energy_t = enthalpy_t - (p0 + p dbar) specvol_t; cp_t = -(T0 + t) g_tt | PLAN.md C7; spec/energy.yaml | compare to gibbs() results |
| D4.11 | CT = pot_enthalpy_from_pt / CP0; pot_enthalpy_from_pt at pt = 0, SA = SSO (35.16504) is within the spec tolerance of the oracle | PLAN.md C7 | compare |
| D4.12 | Sound speed from CT equals sound_speed_t at the t from t_from_ct | PLAN.md C7 | fresh points |
| D4.13 | sigma0 = rho(sa, ct, 0) - 1000 | spec/ct_props.yaml | fresh points |
| D4.14 | sr_from_sp(35) = 35 UPS and sr_from_sp(0) = 0; at SSO, sp = 35 | PLAN.md C2 | values read |
| D4.15 | N^2 is positive for a stable pair (lighter over denser) and negative for an unstable pair, and equals g^2 / (specific volume) times the density difference form within tolerance | spec/stability.yaml | two-bottle cases; profile equals the pairwise values |
| D4.16 | Pressure derivatives are per Pa: a central difference of rho_t in p (converted from dbar) matches kappa_t within the spec tolerance | PLAN.md C2 | central difference |
| D4.17 | f32 results are within the f32 bound of f64 results at the same inputs on the whole grid | PLAN.md route P | grid replay |
| D4.18 | Each function is pure: the same input gives the same bits on two calls | no state in the crate | call twice |
| D5.1 | C library (capi/): each public Rust function has a `teos10_<name>` and a `teos10_<name>_f32` in capi/include/ricemath_teos10.h | PLAN.md owner decision (plan 13) | list the header names; diff against D1.15 names |
| D5.2 | C: `teos10_error_kind` and `teos10_error_kind_name` exist and map InvalidInput, NoValue, NoConvergence to codes 1, 2, 3 | header; python/_errors.py | call with each variant |
| D5.3 | C: each function returns the same value as the Rust function at fresh points, and the same error kind for NaN input | header | build capi, compare outputs |
| D5.4 | C: the C library replays values.tsv and values_f32.tsv within the route tolerances | PLAN.md C10 | run the capi replay test, read the count of rows |
| D5.5 | wasm (wasm/src/lib.rs, wasm/js/teos10.js, teos10.d.ts): each public Rust function is exposed with f64 and f32 where the spec names both, and the d.ts names equal the js names | wasm/ names | grep exports; diff against the list |
| D5.6 | wasm: each error variant reaches the caller as an error value with a distinct kind | wasm/js/teos10.js | call with NaN, and a no-value input |
| D5.7 | wasm: the module replays the fixtures within tolerance | PLAN.md C10 | run the Node script of wasm/tests |
| D5.8 | Go pure (go/): each public function has an exported Go func (`grep -n '^func [A-Z]' go/*.go`), the Go error type maps the three variants | go/errors.go | grep; diff against list |
| D5.9 | Go pure: the replay test reads the fixtures and passes within route tolerances | go/replay_test.go (name only) | `go test ./...` in go/ if go is installed, else report |
| D5.10 | Go cgo (go/cgo/teos10cgo.go): each C function of D5.1 has a Go wrapper that maps the error kind | go/cgo names | grep; compare with D5.1 |
| D5.11 | Go cgo agrees with Go pure within 4 eps at fresh points | go/cgo | run both on the same points |
| D5.12 | Python ctypes (python/ricemath_teos10/): each C function is wrapped, `__init__.pyi` types each, errors map code 1, 2, 3 to InvalidInputError, NoValueError, NoConvergenceError | python/_errors.py, __init__.pyi | list `__all__`; call error cases |
| D5.13 | Python: `_profile.py` profile functions agree with the C profile functions | python/_profile.py | fresh profile |
| D5.14 | Python replays the fixtures within the route tolerances | PLAN.md C10 | run the Python test as SVERIF-2 may (it only reads the fixtures) |
| D5.15 | A binding surface absent from the base (pyo3, SIMD, others) is not a finding; any present surface with a missing function is | SVERIF-1 task text | list the dirs present |
| D6.1 | Each public item of src/ has a `///` doc with units (SI result, sa g/kg, t degrees C, p dbar) | PLAN.md C2 | `cargo doc` with `missing_docs` read; grep the doc of each function for "dbar" |
| D6.2 | Each public function doc states the valid range | spec `range_note` | read each doc against the spec |
| D6.3 | Each public function doc states a citation, with a locator only if the spec has one and the citation `read` value written as in the spec | AGENTS.md section 4 | compare doc and spec citations; none with an unread locator |
| D6.4 | Each function doc states the f32 rule: published f64 coefficients compute in f64 and round once; general algorithms use the caller's type | owner decision D45 | grep "f32" in each doc |
| D6.5 | Each public function has one example that compiles and passes | PLAN.md docs rule | `cargo test --doc` count against the public function count |
| D6.6 | README.md and docs/ do not state a function or binding the crate does not have | README.md, docs/ | diff names against D1.15 |
| D6.7 | The PLAN.md sentences "later" for C library, wasm, Go, Python, ice rows that exist are outdated at most as a doc finding | SVERIF-1 task text | list sentences |
| D7.1 | Each fixture value comes from tools/oracle (route O, S or X), never from the crate | AGENTS.md 2.1, 2.4 | `python tools/check_fixtures.py`; grep tests for a call to the crate in the expected column |
| D7.2 | The fixture header names generator, version, Python, mpmath, numpy, gsw versions, date and precision | AGENTS.md 2.5 | read the header lines |
| D7.3 | No test tolerance is wider than the spec bound (k eps scale, k 16 or 32) | PLAN.md C9 | grep the tolerance in tests/ and compare |
| D7.4 | No test is `#[ignore]` without a reason string | AGENTS.md | `grep -rn '#\[ignore' tests src` |
| D7.5 | Each spec `validation` field names a test file that exists and a fixture function that has rows in values.tsv | spec/*.yaml | script |
| D7.6 | values.tsv and values_f32.tsv have the same function set and 4134 rows each, with error rows for every argument | PLAN.md C10 | `wc -l`; cut function column |
| D7.7 | The replay test fails if the crate result is changed by more than the fixture tolerance in a non-error row (the check is not vacuous); a one-ulp change inside the tolerance is not required to fail | SVERIF-1 purpose | mutate one return in a scratch copy; run replay |
| D7.8 | `tools/gate.sh` exits 0 and its last line is GATE GREEN | task text | run gate with run-local TMPDIR and XDG_CACHE_HOME |
