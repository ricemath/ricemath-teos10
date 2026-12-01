# Compute ice density and seawater freezing temperature

Compute the density of ice Ih (kg/m³) with the IAPWS-06 equation of state, and the freezing point of air-free seawater
(°C) with TEOS-10, as in-situ or Conservative Temperature. The freezing temperature is where the chemical potential of
water in seawater equals that of ice.

## Complete example

Run the body in a function that returns `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_teos10::{ct_freezing, gibbs_ice, rho_ice, t_freezing};
use std::io::Write;
let t_ice = -10.0_f64; // ice temperature, degrees C (ITS-90)
let sa = 35.0; // Absolute Salinity, g/kg
let p = 0.0; // sea pressure, dbar
let rho = rho_ice(t_ice, p)?; // kg/m^3
let g = gibbs_ice(0, 0, t_ice, p)?; // J/kg
let tf = t_freezing(sa, p)?; // degrees C
let ctf = ct_freezing(sa, p)?; // degrees C
writeln!(
    std::io::stdout(),
    "ice density = {rho} kg/m^3, g = {g} J/kg"
)?;
writeln!(std::io::stdout(), "freezing t = {tf}, CT = {ctf} degrees C")?;
assert!(rho > 900.0 && rho < 930.0 && tf > -2.0 && tf < -1.0);
Ok(())
```

## Inputs

| Input | Unit | Accepted | Validated states | Outside |
|---|---|---|---|---|
| `t` ice temperature | °C, ITS-90 | finite | -30 to 0 | not finite: `InvalidInput`; unvalidated: no accuracy statement |
| `sa` Absolute Salinity (freezing) | g/kg | finite, ≥ 0 | 0 to 42 | negative or not finite: `InvalidInput` |
| `p` sea pressure | dbar | finite, ≥ 0 | 0 to 10000 | negative or not finite: `InvalidInput` |
| `nt, np` orders (`gibbs_ice`) | none | sum ≤ 2 | see `spec/ice.yaml` | `InvalidInput` `"order"` |

## Handle errors

- `InvalidInput { name, .. }`: `name` is `"order"`, `"t"`, `"sa"` or `"p"`.
- `NoConvergence`: the Newton iteration for freezing did not stop. Check the inputs.
- `NoValue`: the result is not finite.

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

- The freezing temperature is for air-free seawater. There is no air-saturation correction.
- Pure water at `p` = 0 freezes near 0.0024 °C here, not exactly 0.
- `rho_ice` takes no salinity. Its argument order is `(t, p)`.
- `p` is sea pressure: absolute pressure minus 10.1325 dbar. Do not pass absolute pressure or Pa.
- `ct_freezing` returns Conservative Temperature; `t_freezing` returns in-situ temperature.
- `f32` has `eps` = 2^-23 (`f64`: 2^-52).

## Related

- [Gibbs derivatives and chemical potentials](seawater-gibbs-derivatives-and-chemical-potentials.md)
- [Potential and Conservative Temperature](potential-and-conservative-temperature.md)
- All signatures: [function index](../../README.md#find-a-function-by-quantity)
