# Worked examples

These examples use common seawater measurements to answer practical questions.

## Find density at depth

For seawater with Absolute Salinity 35 g/kg, in-situ temperature 10 °C, and sea pressure 1000 dbar, calculate density in kg/m³.

```rust
use ricemath_teos10::rho_t;
let sa = 35.0_f64;
let t = 10.0;
let p = 1000.0;
let density = rho_t(sa, t, p)?;
println!("{density:.4} kg/m^3");
Ok(())
```

```python
import pyrmathteos10 as rm

sa = 35.0
t = 10.0
p = 1000.0
density = rm.rho_t(sa, t, p)
print(f"{density:.4f} kg/m^3")
```

Printed result:

```text
1031.3056 kg/m^3
```

This value lets you estimate the mass of a known volume of seawater.

## Convert Practical Salinity

For Practical Salinity 35, convert to Reference Salinity in g/kg and check the reverse conversion.

```rust
use ricemath_teos10::{sp_from_sr, sr_from_sp};
let sp = 35.0_f64;
let sr = sr_from_sp(sp)?;
let back = sp_from_sr(sr)?;
println!("{sr:.5} g/kg; SP {back:.2}");
Ok(())
```

```python
import pyrmathteos10 as rm

sp = 35.0
sr = rm.sr_from_sp(sp)
back = rm.sp_from_sr(sr)
print(f"{sr:.5f} g/kg; SP {back:.2f}")
```

Printed result:

```text
35.16504 g/kg; SP 35.00
```

Use Reference Salinity when a calculation needs salt mass per kilogram.

## Compare temperature measures

For Absolute Salinity 35 g/kg and in-situ temperature 10 °C at 1000 dbar, calculate Conservative Temperature in °C.

```rust
use ricemath_teos10::ct_from_t;
let sa = 35.0_f64;
let t = 10.0;
let p = 1000.0;
let ct = ct_from_t(sa, t, p)?;
println!("{ct:.4} °C");
Ok(())
```

```python
import pyrmathteos10 as rm

sa = 35.0
t = 10.0
p = 1000.0
ct = rm.ct_from_t(sa, t, p)
print(f"{ct:.4f} °C")
```

Printed result:

```text
9.8723 °C
```

Use Conservative Temperature to compare water parcels after accounting for pressure effects.
