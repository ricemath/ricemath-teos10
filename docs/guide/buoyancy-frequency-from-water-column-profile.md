# Compute buoyancy frequency from a water-column profile

Compute the buoyancy frequency squared N² (1/s²), also called Brunt-Väisälä frequency squared, between two
bottles with `n_squared`, or along a profile with `n_squared_profile`. Inputs are Absolute Salinity, Conservative
Temperature, sea pressure and gravity that you supply. Positive N² means stable stratification.

## Complete example

Run the body in a function that returns `Result<(), Box<dyn core::error::Error>>`.

```rust
use ricemath_teos10::{n_squared, n_squared_profile};
use std::io::Write;
let sa = [35.0_f64, 35.0, 35.0]; // Absolute Salinity, g/kg
let ct = [10.0, 7.0, 5.0]; // Conservative Temperature, degrees C
let p = [0.0, 500.0, 1000.0]; // sea pressure, dbar
let grav = 9.81; // m/s^2, supplied by you
let mut n2 = [0.0; 2]; // N^2, 1/s^2
let mut p_mid = [0.0; 2]; // midpoint pressures, dbar
n_squared_profile(&sa, &ct, &p, grav, &mut n2, &mut p_mid)?;
let pair = n_squared(sa[0], ct[0], p[0], sa[1], ct[1], p[1], grav)?;
writeln!(std::io::stdout(), "N2 = {n2:?} 1/s^2 at {p_mid:?} dbar")?;
assert!(n2[0] > 0.0 && (n2[0] - pair).abs() < 1e-18);
Ok(())
```

## Inputs

| Input | Unit | Accepted | Notes |
|---|---|---|---|
| `sa` Absolute Salinity | g/kg | finite, > 0 | zero salinity is not supported |
| `ct` Conservative Temperature | °C | finite | not in-situ temperature |
| `p` sea pressure | dbar | finite, ≥ 0, strictly increasing | |
| `grav` gravity | m/s² | finite, > 0 | you supply it; there is no latitude model |

A profile needs input slices of equal length, at least two, and output slices one shorter.

## Handle errors

- `InvalidInput { name, .. }`: `name` is the first invalid input, or `"p2"` when pressure does not increase. Correct it.
- `NoConvergence`: a midpoint temperature inversion failed.
- `NoValue`: a midpoint property or the result is not finite.
- On a profile error, earlier pairs can already have been written to the output buffers.

## Accuracy

From [the validation report](../validation-report.json). `max_error` and the bound `k` are in units of `eps × scale`
(`scale` includes rounding sensitivity). This is not a uniform relative error.

| Function | Rows per type | max_error f64 | max_error f32 | Bound k |
|---|---|---|---|---|
| `n_squared` | 32 | 0.005 | 0.005 | 32 |

`n_squared_profile` has no fixture rows; it is checked against pair calls.

## Pitfalls

- `p` is sea pressure: absolute pressure minus 10.1325 dbar.
- Coefficients are taken at the arithmetic midpoint of each pair; close levels give a local N².
- Pass Conservative Temperature. Convert in-situ values with `ct_from_t`.

## Related

- [Potential and Conservative Temperature](potential-and-conservative-temperature.md)
- All signatures: [function index](../../README.md#find-a-function-by-quantity)
