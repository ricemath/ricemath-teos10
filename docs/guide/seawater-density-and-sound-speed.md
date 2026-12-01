# Compute seawater density and sound speed from temperature

Compute seawater density (kg/m³) and speed of sound (m/s) with TEOS-10 from Absolute Salinity (g/kg), in-situ temperature (°C)
and sea pressure (dbar). `rho_t` and `sound_speed_t` use the IAPWS-08 and IAPWS-09 Gibbs function of seawater.
The same call pattern gives specific volume, thermal expansion, haline contraction and compressibility.

## Complete example

Run the body in a function that returns `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_teos10::{alpha_wrt_t, beta_const_t, kappa_t, rho_t, sound_speed_t};
use std::io::Write;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let t = 10.0; // in-situ temperature, degrees C (ITS-90)
let p = 1000.0; // sea pressure, dbar
let rho = rho_t(sa, t, p)?; // kg/m^3
let c = sound_speed_t(sa, t, p)?; // m/s
let alpha = alpha_wrt_t(sa, t, p)?; // 1/K
let beta = beta_const_t(sa, t, p)?; // kg/g
let kappa = kappa_t(sa, t, p)?; // 1/Pa
writeln!(std::io::stdout(), "rho = {rho} kg/m^3, c = {c} m/s")?;
writeln!(
    std::io::stdout(),
    "alpha = {alpha}, beta = {beta}, kappa = {kappa}"
)?;
assert!((rho - 1031.3).abs() < 0.1 && (c - 1506.0).abs() < 1.0);
Ok(())
```

## Inputs

| Input | Unit | Accepted | Validated states | Outside |
|---|---|---|---|---|
| `sa` Absolute Salinity | g/kg | finite, ≥ 0 | 0 to 42; also 50 and 120 at `p` = 0 | not accepted: `InvalidInput`; unvalidated: no accuracy statement |
| `t` in-situ temperature | °C, ITS-90 | finite | -5 to 40; also 70 at `p` = 0 | same as `sa` |
| `p` sea pressure | dbar | finite, ≥ 0 | 0 to 10000 | same as `sa` |

## Handle errors

- `InvalidInput { name, .. }`: `name` is the first bad input (`"sa"`, `"t"`, `"p"`). Correct that value.
  `beta_const_t` also rejects `sa = 0`.
- `NoValue`: the result is not finite. Check that the state is physical.
- Match with a `_` arm: `Error` is non-exhaustive.

## Accuracy

From [the validation report](../validation-report.json). `max_error` and the bound `k` are in units of `eps × scale`
(`scale` includes rounding sensitivity). This is not a uniform relative error.

| Function | Rows per type | max_error f64 | max_error f32 | Bound k |
|---|---|---|---|---|
| `rho_t` | 130 | 1.750 | 1.928 | 16 |
| `specvol_t` | 130 | 1.815 | 1.831 | 16 |
| `sound_speed_t` | 130 | 1.489 | 0.892 | 16 |
| `alpha_wrt_t` | 130 | 0.687 | 0.866 | 16 |
| `beta_const_t` | 107 | 1.112 | 1.026 | 16 |
| `kappa_t` | 130 | 1.826 | 0.989 | 16 |
| `kappa_const_t` | 130 | 1.831 | 0.888 | 16 |

## Pitfalls

- Pass Absolute Salinity, not Practical Salinity. [Convert it first](practical-reference-and-absolute-salinity.md).
- `p` is sea pressure: absolute pressure minus 10.1325 dbar. Do not pass absolute pressure or Pa.
- With Conservative Temperature, use `rho` and `sound_speed`, not the `_t` functions.
- `f32` has `eps` = 2^-23 (`f64`: 2^-52). Use `f64` to resolve small density differences.

## Related

- [Potential and Conservative Temperature](potential-and-conservative-temperature.md)
- `specvol_t`, `kappa_const_t`, `rho`, `specvol`, `alpha`, `beta`, `sound_speed`, `sigma0`: [function index](../../README.md#find-a-function-by-quantity)
