# Convert Practical Salinity to Reference and Absolute Salinity

Convert Practical Salinity (SP, dimensionless) to TEOS-10 Reference Salinity and Absolute Salinity (g/kg), and back.
Reference Salinity is `SR = uPS × SP` with `uPS = 35.16504 / 35`. Absolute Salinity is `SA = SR + delta_sa`.
You supply the Absolute Salinity Anomaly `delta_sa`; this release has no anomaly atlas.

## Complete example

Run the body in a function that returns `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_teos10::{sa_from_sp, sp_from_sa, sp_from_sr, sr_from_sp};
use std::io::Write;
let sp = 35.0_f64; // Practical Salinity, dimensionless
let delta_sa = 0.0; // Absolute Salinity Anomaly, g/kg (0 gives Reference Salinity)
let sr = sr_from_sp(sp)?; // g/kg
let sa = sa_from_sp(sp, delta_sa)?; // g/kg
writeln!(std::io::stdout(), "SR = {sr} g/kg, SA = {sa} g/kg")?;
let back = sp_from_sa(sa, delta_sa)?;
let also = sp_from_sr(sr)?;
writeln!(std::io::stdout(), "SP = {back}, {also}")?;
assert!((sr - 35.165_04).abs() < 1e-9 && (back - sp).abs() < 1e-9);
Ok(())
```

## Inputs

The specs give no numeric range for the validated salinity states.

| Input | Unit | Accepted | Outside |
|---|---|---|---|
| `sp` Practical Salinity | none | finite, ≥ 0 | `InvalidInput` |
| `sr` Reference Salinity | g/kg | finite, ≥ 0 | `InvalidInput` |
| `sa` Absolute Salinity | g/kg | finite, ≥ 0 | `InvalidInput` |
| `delta_sa` anomaly | g/kg | finite | `InvalidInput` if not finite; `NoValue` if the result would be negative |

## Handle errors

- `InvalidInput { name, .. }`: `name` is `"sp"`, `"sr"`, `"sa"` or `"delta_sa"`.
- `NoValue`: `uPS × sp + delta_sa` or `sa - delta_sa` is below 0, or the result is not finite.
  Check the sign of `delta_sa`.

## Accuracy

From [the validation report](../validation-report.json). `max_error` and the bound `k` are in units of `eps × scale`
(`scale` includes rounding sensitivity). This is not a uniform relative error.

| Function | Rows per type | max_error f64 | max_error f32 | Bound k |
|---|---|---|---|---|
| `sr_from_sp` | 7 | 0.000 | 0.112 | 16 |
| `sp_from_sr` | 7 | 0.000 | 0.217 | 16 |
| `sa_from_sp` | 15 | 0.455 | 0.312 | 16 |
| `sp_from_sa` | 12 | 0.402 | 0.265 | 16 |

## Pitfalls

- Practical Salinity 35 is not 35 g/kg: it gives `SR` = 35.16504 g/kg.
- Pass `delta_sa = 0.0` only when Reference Salinity is what you want.
- The crate does not compute Practical Salinity from conductivity.
- `f32` has `eps` = 2^-23 and rounds more coarsely than `f64`.

## Related

- [Density and sound speed](seawater-density-and-sound-speed.md)
- All signatures: [function index](../../README.md#find-a-function-by-quantity)
