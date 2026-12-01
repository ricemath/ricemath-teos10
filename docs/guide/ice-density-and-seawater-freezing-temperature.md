# Compute ice density and seawater freezing temperature

Compute ice Ih density (kg/m³) with the IAPWS-06 ice Gibbs function, and the freezing temperature of air-free
seawater, as in-situ temperature (°C) and as Conservative Temperature (°C). Inputs are temperature or Absolute
Salinity, and sea pressure.

## Complete example

Run the body in a function that returns `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_teos10::{ct_freezing, gibbs_ice, rho_ice, t_freezing};
use std::io::Write;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let p = 0.0; // sea pressure, dbar
let t_f = t_freezing(sa, p)?; // in-situ freezing temperature, degrees C
let ct_f = ct_freezing(sa, p)?; // Conservative freezing temperature, degrees C
let ice = rho_ice(-10.0_f64, p)?; // ice Ih density, kg/m^3
let volume = gibbs_ice(0, 1, -10.0_f64, p)?; // specific volume, m^3/kg
writeln!(std::io::stdout(), "t_f = {t_f}, ct_f = {ct_f} degrees C")?;
writeln!(std::io::stdout(), "ice = {ice} kg/m^3")?;
assert!(t_f < t_freezing(0.0_f64, p)? && (1.0 / volume - ice).abs() < 1e-9);
Ok(())
```

## Inputs

| Input | Unit | Accepted | Validated states | Outside |
|---|---|---|---|---|
| `sa` Absolute Salinity (freezing) | g/kg | finite, ≥ 0 | 0 to 42 | not accepted: `InvalidInput`; unvalidated: no accuracy statement |
| `t` temperature (ice) | °C | finite | -30 to 0 | no accuracy statement |
| `p` sea pressure | dbar | finite, ≥ 0 | 0 to 10000 | same as `sa` |

`gibbs_ice(nt, np, t, p)` takes temperature and pressure derivative orders with `nt + np` at most 2.

## Handle errors

- `InvalidInput { name, .. }`: `name` is `"order"`, `"sa"`, `"t"` or `"p"`. Correct that value.
- `NoValue`: the result is not finite.
- `NoConvergence`: the Newton root iteration for freezing did not meet its stop rule.

## Accuracy

From [the validation report](../validation-report.json). `max_error` and the bound `k` are in units of `eps × scale`
(`scale` includes rounding sensitivity). This is not a uniform relative error.

| Function | Rows per type | max_error f64 | max_error f32 | Bound k |
|---|---|---|---|---|
| `rho_ice` | 20 | 0.810 | 0.309 | 16 |
| `gibbs_ice` | 102 | 0.960 | 0.197 | 16 |
| `t_freezing` | 20 | 0.384 | 0.064 | 32 |
| `ct_freezing` | 20 | 0.384 | 0.053 | 32 |

## Pitfalls

- Freezing functions assume air-free seawater. Dissolved air shifts the freezing point.
- `p` is sea pressure: absolute pressure minus 10.1325 dbar.
- Ice density is validated from -30 to 0 °C only.

## Related

- [Compute Gibbs derivatives and chemical potentials](seawater-gibbs-derivatives-and-chemical-potentials.md)
- All signatures: [function index](../../README.md#find-a-function-by-quantity)
