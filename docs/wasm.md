# WebAssembly module and JavaScript wrapper
The `wasm/` crate exposes all 38 C-library thermodynamic functions through numbered plain C ABI calls in f64 and f32.
It has no imports, wasm-bindgen, wasm-pack or npm dependency; one instance serves one thread, allocates its lists, and traps on a Rust panic.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Crate wasm/: call exports for all 38 functions | done |
| 2 | JavaScript wrapper wasm/js/ with types | planned |
| 3 | Gate step: build, types check, fixture replay under Node with equal bits | planned |
| 4 | Document, Node example, README | planned |

## Module ABI
All addresses are u32 byte offsets into the exported linear `memory`; strings are static NUL-terminated UTF-8.
Export names below have the prefix `rm_teos10_wasm_`:

| Export | Parameters | Return |
|---|---|---|
| `args` | `count: u32` | u32 address of `count` zeroed f64 slots |
| `call` | `function: u32` | i32 status, f64 computation |
| `call_f32` | `function: u32` | i32 status, f32 computation |
| `result_ptr` | none | u32 address of f64 results |
| `result_len` | none | u32 number of results |
| `detail_ptr` | none | u32 address of the last detail |
| `function_count` | none | u32, 38 |
| `function_name` | `function: u32` | u32 name address; zero for unknown numbers |
| `kind_name` | `code: i32` | u32 error-kind name address |
| `version` | none | u32 core version string address |
Call `args(count)`, obtain a fresh memory view, and write the f64 arguments in table order, then call `call(number)` or `call_f32(number)`.
Read `result_len`, `result_ptr` and `detail_ptr` after the call; refresh memory views after any export that can allocate because memory can grow.
The next `args` invalidates the argument address; the next call invalidates result contents and replaces the detail. Do not free these addresses or write outside the argument slots.
For f32, floats are rounded to f32 before the core call, and results are widened exactly to f64. Orders remain integers from 0 to 255; other values give 100.
Profile arguments are `grav`, then `n` salinities, `n` CT values and `n` pressures; the length must be `1 + 3n`. Success returns `n - 1` N² values followed by `n - 1` midpoint pressures.
For `n < 2`, the core receives empty slices and returns the C-library error. Every failed call empties the result list; success resets every detail field to zero.
The detail uses the C library's 208-byte layout; numeric fields are valid only when their `set` bit is set (1 expected, 2 found, 4 index, 8 expected_value, 16 found_value). Currently all are unset and zero.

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
Status is `kind + 256 * (position + 1)` for a known zero-based C argument position, including derivative orders; otherwise it is the kind alone. Invalid Gibbs `order` and profile pair errors have no position.
Kinds are 0 `ok`, 1 `invalid_input`, 2 `no_value`, 3 `no_convergence`, 4 `null_pointer`, 5 `panic`, and 6 `unknown_error`, matching the C library. This boundary traps on panic and takes numeric addresses internally, so it does not generate kinds 4 or 5.
Kind 100 `bad_call` means an unknown function number, wrong argument count or malformed order; `field` is empty and `reason` describes the request error. Other details and kind names match the C library; unrecognized kinds are named `unknown`.
Argument units and validity are those of [the C API](c-api.md#names-arguments-and-units); scalar results below give their units.

| Number | Function | Arguments | Results |
|---|---|---|---|
| 0 | `sr_from_sp` | `sp` | g/kg |
| 1 | `sp_from_sr` | `sr` | dimensionless |
| 2 | `sa_from_sp` | `sp, delta_sa` | g/kg |
| 3 | `sp_from_sa` | `sa, delta_sa` | dimensionless |
| 4 | `pt_from_t` | `sa, t, p, p_ref` | °C at `p_ref` |
| 5 | `pt0_from_t` | `sa, t, p` | °C at 0 dbar |
| 6 | `rho_t` | `sa, t, p` | kg/m³ |
| 7 | `specvol_t` | `sa, t, p` | m³/kg |
| 8 | `alpha_wrt_t` | `sa, t, p` | 1/K |
| 9 | `beta_const_t` | `sa, t, p` | kg/g |
| 10 | `kappa_t` | `sa, t, p` | 1/Pa (isentropic) |
| 11 | `kappa_const_t` | `sa, t, p` | 1/Pa (isothermal) |
| 12 | `sound_speed_t` | `sa, t, p` | m/s |
| 13 | `gibbs` | `ns, nt, np, sa, t, p` | J/kg / ((g/kg)^ns K^nt Pa^np) |
| 14 | `pot_enthalpy_from_pt` | `sa, pt` | J/kg |
| 15 | `ct_from_pt` | `sa, pt` | °C |
| 16 | `pt_from_ct` | `sa, ct` | °C |
| 17 | `ct_from_t` | `sa, t, p` | °C |
| 18 | `t_from_ct` | `sa, ct, p` | °C |
| 19 | `rho` | `sa, ct, p` | kg/m³ |
| 20 | `specvol` | `sa, ct, p` | m³/kg |
| 21 | `alpha` | `sa, ct, p` | 1/K (with respect to CT) |
| 22 | `beta` | `sa, ct, p` | kg/g (at fixed CT) |
| 23 | `sound_speed` | `sa, ct, p` | m/s |
| 24 | `sigma0` | `sa, ct` | kg/m³ (density at 0 dbar minus 1000) |
| 25 | `entropy_t` | `sa, t, p` | J/(kg K) |
| 26 | `enthalpy_t` | `sa, t, p` | J/kg |
| 27 | `internal_energy_t` | `sa, t, p` | J/kg |
| 28 | `cp_t` | `sa, t, p` | J/(kg K) |
| 29 | `chem_potential_water_t` | `sa, t, p` | J/g |
| 30 | `chem_potential_relative_t` | `sa, t, p` | J/g |
| 31 | `dilution_coefficient_t` | `sa, t, p` | J/g |
| 32 | `t_freezing` | `sa, p` | °C (air-free) |
| 33 | `ct_freezing` | `sa, p` | °C (air-free CT) |
| 34 | `rho_ice` | `t, p` | kg/m³ |
| 35 | `n_squared` | `sa1, ct1, p1, sa2, ct2, p2, grav` | 1/s² |
| 36 | `gibbs_ice` | `nt, np, t, p` | J/kg / (K^nt Pa^np) |
| 37 | `n_squared_profile` | `grav, sa[n], ct[n], p[n]` | `n2[n-1], p_mid[n-1]` (1/s², dbar) |
