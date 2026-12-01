# Compute Gibbs function derivatives and chemical potentials of seawater

Compute the TEOS-10 specific Gibbs energy of seawater (J/kg), its first and second derivatives, the chemical potential
of water in seawater, the relative chemical potential and the dilution coefficient (J/g). `gibbs(ns, nt, np, ...)` takes the
derivative orders in salinity (g/kg), temperature (K) and pressure (Pa). It uses the IAPWS-08 and IAPWS-09 formulations.

## Complete example

Run the body in a function that returns `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_teos10::{
    chem_potential_relative_t, chem_potential_water_t, dilution_coefficient_t, gibbs,
};
use std::io::Write;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let t = 10.0; // in-situ temperature, degrees C (ITS-90)
let p = 1000.0; // sea pressure, dbar
let g = gibbs(0, 0, 0, sa, t, p)?; // J/kg
let g_p = gibbs(0, 0, 1, sa, t, p)?; // specific volume, m^3/kg
let mu_w = chem_potential_water_t(sa, t, p)?; // J/g
let mu = chem_potential_relative_t(sa, t, p)?; // J/g
let d = dilution_coefficient_t(sa, t, p)?; // J/g
writeln!(std::io::stdout(), "g = {g} J/kg, g_p = {g_p} m^3/kg")?;
writeln!(std::io::stdout(), "mu_w = {mu_w}, mu = {mu}, D = {d} J/g")?;
assert!(g_p > 0.0 && d > 0.0);
Ok(())
```

## Inputs

| Input | Unit | Accepted | Validated states | Outside |
|---|---|---|---|---|
| `ns, nt, np` orders | none | sum ≤ 2 | see `spec/gibbs.yaml` | `InvalidInput` `"order"` |
| `sa` Absolute Salinity | g/kg | finite, ≥ 0; > 0 for salinity derivatives | 0 to 42; also 50 and 120 at `p` = 0 | not accepted: `InvalidInput`; unvalidated: no accuracy statement |
| `t` in-situ temperature | °C, ITS-90 | finite | -5 to 40; also 70 at `p` = 0 | same as `sa` |
| `p` sea pressure | dbar | finite, ≥ 0 | 0 to 10000 | same as `sa` |

## Handle errors

- `gibbs` checks the order first, then `sa`, `t`, `p`.
- `InvalidInput { name: "sa", .. }`: `sa = 0` with `ns ≥ 1`, `chem_potential_relative_t` or `dilution_coefficient_t`.
  `chem_potential_water_t` accepts `sa = 0`.
- `NoValue`: the result is not finite.

## Accuracy

From [the validation report](../validation-report.json). `max_error` and the bound `k` are in units of `eps × scale`
(`scale` includes rounding sensitivity). This is not a uniform relative error.

| Function | Rows per type | max_error f64 | max_error f32 | Bound k |
|---|---|---|---|---|
| `gibbs` | 1180 | 2.194 | 1.964 | 16 |
| `chem_potential_water_t` | 130 | 1.550 | 1.479 | 16 |
| `chem_potential_relative_t` | 107 | 1.114 | 1.964 | 16 |
| `dilution_coefficient_t` | 107 | 2.198 | 1.110 | 16 |

## Pitfalls

- Chemical potentials are in J/g. `gibbs` is in J/kg.
- Pressure derivatives are per Pa, not per dbar.
- The Gibbs function has an `x² ln x` salinity term, so salinity derivatives need `sa > 0`.
- `p` is sea pressure: absolute pressure minus 10.1325 dbar. Do not pass absolute pressure or Pa.
- `f32` has `eps` = 2^-23 (`f64`: 2^-52).

## Related

- [Entropy, enthalpy and heat capacity](seawater-entropy-enthalpy-and-heat-capacity.md)
- [Ice density and freezing temperature](ice-density-and-seawater-freezing-temperature.md)
- All signatures: [function index](../../README.md#find-a-function-by-quantity)
