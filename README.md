# ricemath-teos10

TEOS-10 seawater thermodynamics in Rust for `f32` and `f64`, from the Gibbs functions: the Gibbs
function of seawater and its derivatives, potential and Conservative Temperature, density, expansion
and contraction coefficients, sound speed, entropy, enthalpy, heat capacity, chemical potentials, the
Gibbs function of ice Ih, the freezing temperature, salinity conversions and the buoyancy frequency
`N^2`. `no_std`, no allocation, no unsafe code, results bit-identical on every platform (all
transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API, the private Newton iteration, the Gibbs function of seawater
and the potential temperature, the oracle fixtures of every planned function and the gate. The SkyBuild
factory writes the other functions row by row (`PLAN.md`). Nothing is on crates.io; the crate has
`publish = false`.

Every function is checked against an mpmath oracle at 60 digits (two independent calculations that must
agree), against the gsw package (the TEOS-10 Gibbs SeaWater toolbox for Python) in float64, and by
properties (finite differences, signs, round trips). This crate implements the Gibbs function route
only; the 75-term polynomial of the specific volume is not in it.

```rust
use ricemath_teos10::{gibbs, pt0_from_t};

// Density at SA = 35 g/kg, t = 10 degrees C, p = 1000 dbar: 1 / g_p = 1031.3056... kg/m^3.
let rho = 1.0 / gibbs(0, 0, 1, 35.0_f64, 10.0, 1000.0).unwrap();
// Potential temperature at the surface: 9.8794... degrees C.
let pt = pt0_from_t(35.0_f64, 10.0, 1000.0).unwrap();
```

Units are those of TEOS-10: Absolute Salinity in g/kg, temperatures in degrees C (ITS-90), sea
pressure in dbar; results in SI units (a pressure derivative is per Pa).

## Functions

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
