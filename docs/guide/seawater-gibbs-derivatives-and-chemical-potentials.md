# Compute Gibbs derivatives and chemical potentials

Compute the TEOS-10 seawater Gibbs energy and its derivatives with `gibbs`, the chemical potential of water
and the relative chemical potential (J/g), and the dilution coefficient (J/g). Inputs are Absolute Salinity,
in-situ temperature and sea pressure. The Gibbs function is the IAPWS-08 and IAPWS-09 formulation.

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
let g = gibbs(0, 0, 0, sa, t, p)?; // Gibbs energy, J/kg
let g_p = gibbs(0, 0, 1, sa, t, p)?; // pressure derivative, m^3/kg
let mu_w = chem_potential_water_t(sa, t, p)?; // J/g
let mu = chem_potential_relative_t(sa, t, p)?; // J/g
let dilution = dilution_coefficient_t(sa, t, p)?; // J/g
writeln!(
    std::io::stdout(),
    "g = {g} J/kg, 1/g_p = {} kg/m^3",
    1.0 / g_p
)?;
writeln!(
    std::io::stdout(),
    "mu_w = {mu_w} J/g, mu = {mu} J/g, dilution = {dilution} J/g"
)?;
assert!(g_p > 0.0 && mu_w.is_finite() && mu.is_finite() && dilution.is_finite());
Ok(())
```

## Inputs

`gibbs(ns, nt, np, sa, t, p)` takes derivative orders for salinity, temperature and pressure.
Their sum is at most 2; zero orders give the Gibbs energy.

| Input | Unit | Accepted | Validated states | Outside |
|---|---|---|---|---|
| `sa` Absolute Salinity | g/kg | finite, ≥ 0 (> 0 when a salinity derivative is taken, and for the relative potential and dilution coefficient) | 0 to 42; also 50 and 120 at `p` = 0 | not accepted: `InvalidInput`; unvalidated: no accuracy statement |
| `t` in-situ temperature | °C, ITS-90 | finite | -5 to 40; also 70 at `p` = 0 | same as `sa` |
| `p` sea pressure | dbar | finite, ≥ 0 | 0 to 10000 | same as `sa` |

## Handle errors

- `InvalidInput { name, .. }`: `name` is `"order"`, `"sa"`, `"t"` or `"p"`. Correct that value.
- `NoValue`: the result is not finite. Check that the state is physical.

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

- `gibbs` is in J/kg; the chemical potentials are in J/g.
- `p` is sea pressure: absolute pressure minus 10.1325 dbar. Derivatives with respect to pressure are per Pa.
- Salinity derivatives at `sa` = 0 return `InvalidInput`.
- Use `f64` where you need small differences of large values.

## Related

- [Seawater entropy, enthalpy and heat capacity](seawater-entropy-enthalpy-and-heat-capacity.md)
- All signatures: [function index](../../README.md#find-a-function-by-quantity)
