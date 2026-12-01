# Convert potential temperature and Conservative Temperature

Convert in-situ temperature to potential temperature (°C) and TEOS-10 Conservative Temperature (CT, °C), and back.
Conservative Temperature is potential enthalpy (J/kg) divided by the TEOS-10 reference heat capacity `cp0`.
Potential temperature is the root of the entropy equation at a reference pressure.

## Complete example

Run the body in a function that returns `Result<(), Box<dyn std::error::Error>>`.

```rust
use ricemath_teos10::{
    ct_from_t, pot_enthalpy_from_pt, pt_from_ct, pt_from_t, pt0_from_t, t_from_ct,
};
use std::io::Write;
let sa = 35.0_f64; // Absolute Salinity, g/kg
let t = 10.0; // in-situ temperature, degrees C (ITS-90)
let p = 1000.0; // sea pressure, dbar
let pt0 = pt0_from_t(sa, t, p)?; // potential temperature at 0 dbar, degrees C
let pt500 = pt_from_t(sa, t, p, 500.0)?; // reference pressure 500 dbar
let ct = ct_from_t(sa, t, p)?; // Conservative Temperature, degrees C
let h0 = pot_enthalpy_from_pt(sa, pt0)?; // J/kg
writeln!(
    std::io::stdout(),
    "pt0 = {pt0}, pt500 = {pt500}, CT = {ct}, h0 = {h0}"
)?;
let back_pt = pt_from_ct(sa, ct)?;
let back_t = t_from_ct(sa, ct, p)?;
writeln!(std::io::stdout(), "pt = {back_pt}, t = {back_t} degrees C")?;
assert!((back_pt - pt0).abs() < 1e-9 && (back_t - t).abs() < 1e-9);
Ok(())
```

`ct_from_pt(sa, pt)` gives CT when you already have potential temperature at 0 dbar.

## Inputs

| Input | Unit | Accepted | Validated states | Outside |
|---|---|---|---|---|
| `sa` Absolute Salinity | g/kg | finite, ≥ 0 | fixture grid (PLAN.md C10) | rejected: `InvalidInput`; unvalidated: no accuracy statement |
| `t`, `pt`, `ct` temperature | °C | finite | fixture grid (PLAN.md C10) | same as `sa` |
| `p`, `p_ref` sea pressure | dbar | finite, ≥ 0 | fixture grid (PLAN.md C10) | same as `sa` |

## Handle errors

- `InvalidInput { name, .. }`: `name` is `"sa"`, `"t"`, `"pt"`, `"ct"`, `"p"` or `"p_ref"`.
- `NoConvergence`: a Newton iteration did not stop. Check the inputs.
- `NoValue`: the result is not finite.

## Accuracy

From [the validation report](../validation-report.json). `max_error` and the bound `k` are in units of `eps × scale`
(`scale` includes rounding sensitivity). This is not a uniform relative error.

| Function | Rows per type | max_error f64 | max_error f32 | Bound k |
|---|---|---|---|---|
| `pt_from_t` | 256 | 1.746 | 1.129 | 32 |
| `pt0_from_t` | 130 | 1.393 | 0.788 | 32 |
| `ct_from_t` | 70 | 0.836 | 0.707 | 32 |
| `ct_from_pt` | 29 | 0.820 | 0.619 | 16 |
| `pt_from_ct` | 29 | 1.046 | 0.542 | 32 |
| `t_from_ct` | 70 | 0.819 | 0.835 | 32 |
| `pot_enthalpy_from_pt` | 29 | 0.644 | 0.539 | 16 |

## Pitfalls

- In-situ temperature `t`, potential temperature `pt` and `ct` are different quantities. All are in °C, not kelvin.
- `p` is sea pressure: absolute pressure minus 10.1325 dbar. Do not pass absolute pressure or Pa.
- `pt0_from_t` and `ct_from_pt` refer to 0 dbar. `pt_from_t` takes any `p_ref`.
- `f32` has `eps` = 2^-23, so a round trip is coarser than in `f64`.

## Related

- [Density and sound speed](seawater-density-and-sound-speed.md)
- [Entropy, enthalpy and heat capacity](seawater-entropy-enthalpy-and-heat-capacity.md)
- All signatures: [function index](../../README.md#find-a-function-by-quantity)
