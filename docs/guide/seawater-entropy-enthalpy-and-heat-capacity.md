# Compute seawater entropy, enthalpy and heat capacity

Compute seawater specific entropy (J/(kg K)), specific enthalpy and internal energy (J/kg), and isobaric specific heat
capacity cp (J/(kg K)) with TEOS-10. Inputs are Absolute Salinity, in-situ temperature and sea pressure.
All four come from the IAPWS-08 and IAPWS-09 Gibbs function and its derivatives.

## Complete example

Run the body in a function that returns `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_teos10::{cp_t, enthalpy_t, entropy_t, internal_energy_t};
use std::io::Write;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let t = 10.0; // in-situ temperature, degrees C (ITS-90)
let p = 1000.0; // sea pressure, dbar
let eta = entropy_t(sa, t, p)?; // J/(kg K)
let h = enthalpy_t(sa, t, p)?; // J/kg
let u = internal_energy_t(sa, t, p)?; // J/kg
let cp = cp_t(sa, t, p)?; // J/(kg K)
writeln!(
    std::io::stdout(),
    "entropy = {eta} J/(kg K), cp = {cp} J/(kg K)"
)?;
writeln!(std::io::stdout(), "h = {h} J/kg, u = {u} J/kg")?;
assert!(cp > 0.0 && h > u);
Ok(())
```

## Inputs

| Input | Unit | Accepted | Validated states | Outside |
|---|---|---|---|---|
| `sa` Absolute Salinity | g/kg | finite, ≥ 0 | 0 to 42; also 50 and 120 at `p` = 0 | not accepted: `InvalidInput`; unvalidated: no accuracy statement |
| `t` in-situ temperature | °C, ITS-90 | finite | -5 to 40; also 70 at `p` = 0 | same as `sa` |
| `p` sea pressure | dbar | finite, ≥ 0 | 0 to 10000 | same as `sa` |

## Handle errors

- `InvalidInput { name, .. }`: `name` is `"sa"`, `"t"` or `"p"`. Correct that value.
- `NoValue`: the result is not finite. Check that the state is physical.

## Accuracy

From [the validation report](../validation-report.json). `max_error` and the bound `k` are in units of `eps × scale`
(`scale` includes rounding sensitivity). This is not a uniform relative error.

| Function | Rows per type | max_error f64 | max_error f32 | Bound k |
|---|---|---|---|---|
| `entropy_t` | 130 | 1.893 | 1.188 | 16 |
| `enthalpy_t` | 130 | 1.390 | 0.894 | 16 |
| `internal_energy_t` | 130 | 2.553 | 1.137 | 16 |
| `cp_t` | 130 | 1.568 | 1.345 | 16 |

## Pitfalls

- Enthalpy and entropy are near 0 at the reference state (`sa` = 35.16504, `t` = 0, `p` = 0).
  Do not judge them by relative error there.
- Energies are per kg, not per mole. cp is in J, not kJ.
- `p` is sea pressure: absolute pressure minus 10.1325 dbar. Do not pass absolute pressure or Pa.
- `h - u` is the absolute pressure, `101325 + 10000 × p` Pa, divided by density.
- `f32` has `eps` = 2^-23. Use `f64` for small enthalpy differences.

## Related

- [Potential and Conservative Temperature](potential-and-conservative-temperature.md)
- [Gibbs derivatives and chemical potentials](seawater-gibbs-derivatives-and-chemical-potentials.md)
- All signatures: [function index](../../README.md#find-a-function-by-quantity)
