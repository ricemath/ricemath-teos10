# Ada package

**Languages:** [Rust](https://github.com/ricemath/ricemath-teos10/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-teos10/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-teos10/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-teos10/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-teos10/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-teos10/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-teos10/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-teos10/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-teos10/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-teos10/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-teos10/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-teos10/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-teos10/blob/main/cobol/README.md)

`ricemath_teos10` is a native Ada 2022 library. It gives you the TEOS-10 functions for seawater: density, sound speed, freezing point, heat content, stability and more. You give it salt content, temperature and pressure. It gives you the result, or an error that says what was wrong. It has no dependency and no heap use. Its results are the same as those of the other languages of this project, up to rounding in the last bits.

The Alire page shows the same text as the description of the crate. The home page is https://ricemath.com/teos10.

## Install

The library is not in the Alire index yet. Use a copy of this repository. Two ways work today.

With Alire, in your own crate, point `alr with` at the `ada/` folder of the copy. The crate name is the name in `ada/alire.toml`:

```sh
alr with ricemath_teos10 --use=<path of the copy>/ada
```

With GPRbuild, build the project file in `ada/` from the copy:

```sh
gprbuild -P ada/ricemath_teos10.gpr
```

To run the checked example from a clone, use:

```sh
gprbuild -P ada/examples/examples.gpr
```

## How to use it

The library is generic over the float type. First make an instance of `Ricemath_Teos10.Numerics` for `Long_Float` or `Float`. Then make an instance of each child package that you need. A function returns a `Result` record. Test `Kind`: when it is `Ok`, read `Value`. For every other kind, `Failure` holds the error.

| Child package | Instance name used here | Functions |
|---|---|---|

| `Ricemath_Teos10.Numerics.Gibbs` | `Gib` | `Gibbs` |
| `Ricemath_Teos10.Numerics.Density` | `Dens` | `Rho_T`, `Specvol_T`, `Alpha_Wrt_T`, `Beta_Const_T`, `Kappa_T`, `Kappa_Const_T`, `Sound_Speed_T` |
| `Ricemath_Teos10.Numerics.Ct_Props` | `Ct_P` | `Rho`, `Specvol`, `Alpha`, `Beta`, `Sound_Speed`, `Sigma0`, `Sigma1`, `Sigma2`, `Sigma3`, `Sigma4`, `Enthalpy`, `Internal_Energy`, `Kappa`, `Alpha_On_Beta`, `Specvol_Anom_Standard`, `Dynamic_Enthalpy` |
| `Ricemath_Teos10.Numerics.Energy` | `Eng` | `Entropy_T`, `Enthalpy_T`, `Internal_Energy_T`, `Cp_T` |
| `Ricemath_Teos10.Numerics.Chemical` | `Chem` | `Chem_Potential_Water_T`, `Chem_Potential_Relative_T`, `Dilution_Coefficient_T` |
| `Ricemath_Teos10.Numerics.Potential` | `Pot` | `Pt_From_T`, `Pt0_From_T` |
| `Ricemath_Teos10.Numerics.Conservative` | `Cons` | `Entropy_From_Pt`, `Pt_From_Entropy`, `Entropy_From_Ct`, `Ct_From_Entropy`, `Pot_Enthalpy_From_Pt`, `Ct_From_Pt`, `Pt_From_Ct`, `Ct_From_T`, `T_From_Ct`, `Ct_First_Derivatives`, `Ct_First_Derivatives_Wrt_T`, `Pt_First_Derivatives`, `Ct_From_Enthalpy` |
| `Ricemath_Teos10.Numerics.Salinity` | `Sal` | `Sr_From_Sp`, `Sp_From_Sr`, `Sa_From_Sp`, `Sp_From_Sa` |
| `Ricemath_Teos10.Numerics.Freezing` | `Frz` | `T_Freezing`, `Ct_Freezing`, `T_Freezing_Air`, `Ct_Freezing_Air` |
| `Ricemath_Teos10.Numerics.Ice` | `Ice` | `Gibbs_Ice`, `Rho_Ice`, `Entropy_Ice`, `Enthalpy_Ice`, `Internal_Energy_Ice`, `Cp_Ice`, `Specvol_Ice`, `Alpha_Wrt_T_Ice`, `Kappa_T_Ice`, `Kappa_Ice`, `Sound_Speed_Ice`, `Adiabatic_Lapse_Rate_Ice`, `Pressure_Coefficient_Ice`, `Helmholtz_Energy_Ice`, `Chem_Potential_Water_Ice`, `Pt_From_T_Ice`, `Pt0_From_T_Ice`, `T_From_Pt0_Ice` |
| `Ricemath_Teos10.Numerics.Stability` | `Stab` | `N_Squared`, `N_Squared_Profile`, `Turner_Angle`, `Stability_Ratio`, `Turner_Profile`, `Grav` |
| `Ricemath_Teos10.Numerics.Geostrophy` | `Geo` | `Coriolis`, `Geo_Strf_Dyn_Height_Trapz`, `Geo_Strf_Montgomery_Trapz`, `Geostrophic_Velocity` |

Units: Absolute Salinity `SA` and Reference Salinity `SR` are in g/kg. Practical Salinity `SP` has no unit. Temperatures `T`, `CT` and `PT` are in degrees C (ITS-90). Pressure `P` is sea pressure in dbar (absolute pressure minus 10.1325 dbar). Latitude is in degrees and height `Z` is in metres, up is positive. Gibbs derivatives are per Pa for pressure. The inputs follow the order of the Rust functions.

## Errors

Each function checks its inputs first. `Invalid_Input` names the input and gives the reason. `No_Value` means the result is not finite or has no value. `No_Convergence` means a root search did not finish. `Ricemath_Teos10.Display (Result.Failure)` gives the text, for example `invalid input sa: must be finite and at least 0`. The library raises no exception for bad input.

## Functions

### Gibbs

**In plain words:** Gives the Gibbs energy of seawater, or one of its rates of change. You need it when you want a property that has no function of its own.

**Inputs:**

- `ns`, `nt`, `np`: how many times to take the rate of change with respect to salinity, temperature and pressure. Whole numbers; `ns + nt + np` is at most 2.
- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** The Gibbs energy in J/kg, or the chosen rate of change.

**It fails when:** `ns + nt + np` is more than 2; an input is not a finite number; `sa` or `p` is below 0; `sa` is 0 and `ns` is 1 or more; or the result is too large for the number type.

**Ada call:** `Gib.Gibbs (Ns, Nt, Np : Natural; SA, T, P : Real) return N.Result`, in an instance of `Gibbs`.

Example:

```ada
R : constant N.Result := Gib.Gibbs (0, 0, 0, 35.0, 10.0, 1_000.0);
```

### Rho_T

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Ada call:** `Dens.Rho_T (SA, T, P : Real) return N.Result`, in an instance of `Density`.

Example:

```ada
R : constant N.Result := Dens.Rho_T (35.0, 10.0, 1_000.0);
```

### Specvol_T

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills. It is the inverse of density.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific volume in m^3/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Ada call:** `Dens.Specvol_T (SA, T, P : Real) return N.Result`, in an instance of `Density`.

Example:

```ada
R : constant N.Result := Dens.Specvol_T (35.0, 10.0, 1_000.0);
```

### Alpha_Wrt_T

**In plain words:** Tells you how much the water expands when it gets warmer.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Thermal expansion coefficient in 1/K.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Ada call:** `Dens.Alpha_Wrt_T (SA, T, P : Real) return N.Result`, in an instance of `Density`.

Example:

```ada
R : constant N.Result := Dens.Alpha_Wrt_T (35.0, 10.0, 1_000.0);
```

### Beta_Const_T

**In plain words:** Tells you how much the water shrinks when you add salt.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Haline contraction coefficient in kg/g.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Ada call:** `Dens.Beta_Const_T (SA, T, P : Real) return N.Result`, in an instance of `Density`.

Example:

```ada
R : constant N.Result := Dens.Beta_Const_T (35.0, 10.0, 1_000.0);
```

### Kappa_T

**In plain words:** Tells you how much the water shrinks when you squeeze it fast, so that no heat flows in or out.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isentropic compressibility in 1/Pa.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Ada call:** `Dens.Kappa_T (SA, T, P : Real) return N.Result`, in an instance of `Density`.

Example:

```ada
R : constant N.Result := Dens.Kappa_T (35.0, 10.0, 1_000.0);
```

### Kappa_Const_T

**In plain words:** Tells you how much the water shrinks when you squeeze it at a constant temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isothermal compressibility in 1/Pa.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Ada call:** `Dens.Kappa_Const_T (SA, T, P : Real) return N.Result`, in an instance of `Density`.

Example:

```ada
R : constant N.Result := Dens.Kappa_Const_T (35.0, 10.0, 1_000.0);
```

### Sound_Speed_T

**In plain words:** Tells you how fast sound travels in the water. You need it for sonar and for acoustic work.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Sound speed in m/s.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Ada call:** `Dens.Sound_Speed_T (SA, T, P : Real) return N.Result`, in an instance of `Density`.

Example:

```ada
R : constant N.Result := Dens.Sound_Speed_T (35.0, 10.0, 1_000.0);
```

### Rho

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Ada call:** `Ct_P.Rho (SA, CT, P : Real) return N.Result`, in an instance of `Ct_Props`.

Example:

```ada
R : constant N.Result := Ct_P.Rho (35.0, 10.0, 1_000.0);
```

### Specvol

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific volume in m^3/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Ada call:** `Ct_P.Specvol (SA, CT, P : Real) return N.Result`, in an instance of `Ct_Props`.

Example:

```ada
R : constant N.Result := Ct_P.Specvol (35.0, 10.0, 1_000.0);
```

### Alpha

**In plain words:** Tells you how much the water expands when its Conservative Temperature rises.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Thermal expansion coefficient in 1/K.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Ada call:** `Ct_P.Alpha (SA, CT, P : Real) return N.Result`, in an instance of `Ct_Props`.

Example:

```ada
R : constant N.Result := Ct_P.Alpha (35.0, 10.0, 1_000.0);
```

### Beta

**In plain words:** Tells you how much the water shrinks when you add salt and keep Conservative Temperature constant.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Haline contraction coefficient in kg/g.

**It fails when:** an input is not a finite number, `sa` is 0 or below, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Ada call:** `Ct_P.Beta (SA, CT, P : Real) return N.Result`, in an instance of `Ct_Props`.

Example:

```ada
R : constant N.Result := Ct_P.Beta (35.0, 10.0, 1_000.0);
```

### Sound_Speed

**In plain words:** Tells you how fast sound travels in the water.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Sound speed in m/s.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Ada call:** `Ct_P.Sound_Speed (SA, CT, P : Real) return N.Result`, in an instance of `Ct_Props`.

Example:

```ada
R : constant N.Result := Ct_P.Sound_Speed (35.0, 10.0, 1_000.0);
```

### Sigma0

**In plain words:** Tells you the density that the water would have at the surface, minus 1000 kg/m^3. Oceanographers use it to see which water floats on which.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.

**Result:** Potential density anomaly in kg/m^3.

**It fails when:** an input is not a finite number, or `sa` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Ada call:** `Ct_P.Sigma0 (SA, CT : Real) return N.Result`, in an instance of `Ct_Props`.

Example:

```ada
R : constant N.Result := Ct_P.Sigma0 (35.0, 10.0);
```

### Sigma1

**In plain words:** Rho (sa, ct, 1000) - 1000; kg/m^3. Errors as Sigma0.

**Ada call:** `Ct_P.Sigma1 (SA, CT : Real) return N.Result`, in an instance of `Ct_Props`.

Example:

```ada
R : constant N.Result := Ct_P.Sigma1 (35.0, 10.0);
```

### Sigma2

**In plain words:** Rho (sa, ct, 2000) - 1000; kg/m^3. Errors as Sigma0.

**Ada call:** `Ct_P.Sigma2 (SA, CT : Real) return N.Result`, in an instance of `Ct_Props`.

Example:

```ada
R : constant N.Result := Ct_P.Sigma2 (35.0, 10.0);
```

### Sigma3

**In plain words:** Rho (sa, ct, 3000) - 1000; kg/m^3. Errors as Sigma0.

**Ada call:** `Ct_P.Sigma3 (SA, CT : Real) return N.Result`, in an instance of `Ct_Props`.

Example:

```ada
R : constant N.Result := Ct_P.Sigma3 (35.0, 10.0);
```

### Sigma4

**In plain words:** Rho (sa, ct, 4000) - 1000; kg/m^3. Errors as Sigma0.

**Ada call:** `Ct_P.Sigma4 (SA, CT : Real) return N.Result`, in an instance of `Ct_Props`.

Example:

```ada
R : constant N.Result := Ct_P.Sigma4 (35.0, 10.0);
```

### Enthalpy

**In plain words:** g - (T0+t) g_t at t = T_From_Ct; J/kg; errors as Rho.

**Ada call:** `Ct_P.Enthalpy (SA, CT, P : Real) return N.Result`, in an instance of `Ct_Props`.

Example:

```ada
R : constant N.Result := Ct_P.Enthalpy (35.0, 10.0, 1_000.0);
```

### Internal_Energy

**In plain words:** Enthalpy - (P0 + Dbar_To_Pa*p) g_p; J/kg; errors as Rho.

**Ada call:** `Ct_P.Internal_Energy (SA, CT, P : Real) return N.Result`, in an instance of `Ct_Props`.

Example:

```ada
R : constant N.Result := Ct_P.Internal_Energy (35.0, 10.0, 1_000.0);
```

### Kappa

**In plain words:** (g_tp*g_tp - g_tt*g_pp) / (g_p*g_tt); 1/Pa; errors as Rho.

**Ada call:** `Ct_P.Kappa (SA, CT, P : Real) return N.Result`, in an instance of `Ct_Props`.

Example:

```ada
R : constant N.Result := Ct_P.Kappa (35.0, 10.0, 1_000.0);
```

### Alpha_On_Beta

**In plain words:** Alpha / Beta; (g/kg)/K. Checks sa, ct, p before positive sa. Other errors as Rho; zero sa gives Invalid_Input "sa".

**Ada call:** `Ct_P.Alpha_On_Beta (SA, CT, P : Real) return N.Result`, in an instance of `Ct_Props`.

Example:

```ada
R : constant N.Result := Ct_P.Alpha_On_Beta (35.0, 10.0, 1_000.0);
```

### Specvol_Anom_Standard

**In plain words:** Specvol (sa,ct,p) - Specvol (SSO,0,p); m^3/kg; errors as Rho.

**Ada call:** `Ct_P.Specvol_Anom_Standard (SA, CT, P : Real) return N.Result`, in an instance of `Ct_Props`.

Example:

```ada
R : constant N.Result := Ct_P.Specvol_Anom_Standard (35.0, 10.0, 1_000.0);
```

### Dynamic_Enthalpy

**In plain words:** Enthalpy - CP0*ct; J/kg; errors as Rho.

**Ada call:** `Ct_P.Dynamic_Enthalpy (SA, CT, P : Real) return N.Result`, in an instance of `Ct_Props`.

Example:

```ada
R : constant N.Result := Ct_P.Dynamic_Enthalpy (35.0, 10.0, 1_000.0);
```

### Entropy_T

**In plain words:** Tells you the entropy of the water. Entropy is a measure of the heat that the water cannot turn into work.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific entropy in J/(kg K).

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Ada call:** `Eng.Entropy_T (SA, T, P : Real) return N.Result`, in an instance of `Energy`.

Example:

```ada
R : constant N.Result := Eng.Entropy_T (35.0, 10.0, 1_000.0);
```

### Enthalpy_T

**In plain words:** Tells you the heat content of the water at its pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific enthalpy in J/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Ada call:** `Eng.Enthalpy_T (SA, T, P : Real) return N.Result`, in an instance of `Energy`.

Example:

```ada
R : constant N.Result := Eng.Enthalpy_T (35.0, 10.0, 1_000.0);
```

### Internal_Energy_T

**In plain words:** Tells you the energy that is stored inside the water, without the work of the pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific internal energy in J/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Ada call:** `Eng.Internal_Energy_T (SA, T, P : Real) return N.Result`, in an instance of `Energy`.

Example:

```ada
R : constant N.Result := Eng.Internal_Energy_T (35.0, 10.0, 1_000.0);
```

### Cp_T

**In plain words:** Tells you how much heat 1 kg of water takes in to warm up by 1 degree at a constant pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isobaric heat capacity in J/(kg K).

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Ada call:** `Eng.Cp_T (SA, T, P : Real) return N.Result`, in an instance of `Energy`.

Example:

```ada
R : constant N.Result := Eng.Cp_T (35.0, 10.0, 1_000.0);
```

### Chem_Potential_Water_T

**In plain words:** Tells you the chemical potential of the water itself in seawater.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Chemical potential in J/g.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Ada call:** `Chem.Chem_Potential_Water_T (SA, T, P : Real) return N.Result`, in an instance of `Chemical`.

Example:

```ada
R : constant N.Result := Chem.Chem_Potential_Water_T (35.0, 10.0, 1_000.0);
```

### Chem_Potential_Relative_T

**In plain words:** Tells you the chemical potential of the salt relative to the water.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Relative chemical potential in J/g.

**It fails when:** an input is not a finite number, `sa` is 0 or below, or `p` is below 0; or the result is too large for the number type.

**Ada call:** `Chem.Chem_Potential_Relative_T (SA, T, P : Real) return N.Result`, in an instance of `Chemical`.

Example:

```ada
R : constant N.Result := Chem.Chem_Potential_Relative_T (35.0, 10.0, 1_000.0);
```

### Dilution_Coefficient_T

**In plain words:** Tells you how the chemical potential of the water changes when you add salt.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Dilution coefficient in J/g.

**It fails when:** an input is not a finite number, `sa` is 0 or below, or `p` is below 0; or the result is too large for the number type.

**Ada call:** `Chem.Dilution_Coefficient_T (SA, T, P : Real) return N.Result`, in an instance of `Chemical`.

Example:

```ada
R : constant N.Result := Chem.Dilution_Coefficient_T (35.0, 10.0, 1_000.0);
```

### Pt_From_T

**In plain words:** Tells you what temperature a water parcel would have if you moved it, without heat exchange, to another pressure. You need it to compare water from different depths.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.
- `p_ref`: reference sea pressure in dbar. Any finite number, 0 or more.

**Result:** Potential temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0, or `p_ref` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Ada call:** `Pot.Pt_From_T (SA, T, P, P_Ref : Real) return N.Result`, in an instance of `Potential`.

Example:

```ada
R : constant N.Result := Pot.Pt_From_T (35.0, 10.0, 1_000.0, 0.0);
```

### Pt0_From_T

**In plain words:** Tells you what temperature a water parcel would have at the sea surface. You need it to compare water from different depths.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Potential temperature at sea pressure 0, in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Ada call:** `Pot.Pt0_From_T (SA, T, P : Real) return N.Result`, in an instance of `Potential`.

Example:

```ada
R : constant N.Result := Pot.Pt0_From_T (35.0, 10.0, 1_000.0);
```

### Entropy_From_Pt

**In plain words:** -g_t(sa, pt, 0); J/(kg K); errors sa, pt.

**Ada call:** `Cons.Entropy_From_Pt (SA, PT : Real) return N.Result`, in an instance of `Conservative`.

Example:

```ada
R : constant N.Result := Cons.Entropy_From_Pt (35.0, 10.0);
```

### Pt_From_Entropy

**In plain words:** Solve -g_t(sa, x, 0) = entropy, start T0 (exp (s/CP0) - 1).

**Ada call:** `Cons.Pt_From_Entropy (SA, Entropy : Real) return N.Result`, in an instance of `Conservative`.

Example:

```ada
R : constant N.Result := Cons.Pt_From_Entropy (35.0, 100.0);
```

### Entropy_From_Ct

**In plain words:** Entropy_From_Pt at pt from CT; errors sa, ct.

**Ada call:** `Cons.Entropy_From_Ct (SA, CT : Real) return N.Result`, in an instance of `Conservative`.

Example:

```ada
R : constant N.Result := Cons.Entropy_From_Ct (35.0, 10.0);
```

### Ct_From_Entropy

**In plain words:** Ct_From_Pt at pt from entropy; errors sa, entropy.

**Ada call:** `Cons.Ct_From_Entropy (SA, Entropy : Real) return N.Result`, in an instance of `Conservative`.

Example:

```ada
R : constant N.Result := Cons.Ct_From_Entropy (35.0, 100.0);
```

### Pot_Enthalpy_From_Pt

**In plain words:** Tells you the heat content of water at the sea surface, from its potential temperature. You need it as a step towards Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `pt`: potential temperature in degrees C. Any finite number.

**Result:** Potential enthalpy in J/kg.

**It fails when:** an input is not a finite number, `sa` is below 0; or the result is too large for the number type.

**Ada call:** `Cons.Pot_Enthalpy_From_Pt (SA, PT : Real) return N.Result`, in an instance of `Conservative`.

Example:

```ada
R : constant N.Result := Cons.Pot_Enthalpy_From_Pt (35.0, 10.0);
```

### Ct_From_Pt

**In plain words:** Changes potential temperature into Conservative Temperature. Use Conservative Temperature when you track heat in the ocean.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `pt`: potential temperature in degrees C. Any finite number.

**Result:** Conservative Temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0; or the result is too large for the number type.

**Ada call:** `Cons.Ct_From_Pt (SA, PT : Real) return N.Result`, in an instance of `Conservative`.

Example:

```ada
R : constant N.Result := Cons.Ct_From_Pt (35.0, 10.0);
```

### Pt_From_Ct

**In plain words:** Changes Conservative Temperature into potential temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.

**Result:** Potential temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Ada call:** `Cons.Pt_From_Ct (SA, CT : Real) return N.Result`, in an instance of `Conservative`.

Example:

```ada
R : constant N.Result := Cons.Pt_From_Ct (35.0, 10.0);
```

### Ct_From_T

**In plain words:** Changes the temperature that you measure into Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Conservative Temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Ada call:** `Cons.Ct_From_T (SA, T, P : Real) return N.Result`, in an instance of `Conservative`.

Example:

```ada
R : constant N.Result := Cons.Ct_From_T (35.0, 10.0, 1_000.0);
```

### T_From_Ct

**In plain words:** Changes Conservative Temperature back into the temperature that a thermometer reads at a given depth.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** In-situ temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Ada call:** `Cons.T_From_Ct (SA, CT, P : Real) return N.Result`, in an instance of `Conservative`.

Example:

```ada
R : constant N.Result := Cons.T_From_Ct (35.0, 10.0, 1_000.0);
```

### Ct_First_Derivatives

**In plain words:** (dCT/dSA, dCT/dpt) at pt; errors sa, pt.

**Ada call:** `Cons.Ct_First_Derivatives (SA, PT : Real) return N.Pair_Result`, in an instance of `Conservative`.

Example:

```ada
R : constant N.Result := Cons.Ct_First_Derivatives (35.0, 10.0);
```

### Ct_First_Derivatives_Wrt_T

**In plain words:** (dCT/dSA, dCT/dt, dCT/dp) at t and p; errors sa, t, p.

**Ada call:** `Cons.Ct_First_Derivatives_Wrt_T (SA, T, P : Real) return N.Triple_Result`, in an instance of `Conservative`.

Example:

```ada
R : constant N.Result := Cons.Ct_First_Derivatives_Wrt_T (35.0, 10.0, 1_000.0);
```

### Pt_First_Derivatives

**In plain words:** (dpt/dSA, dpt/dCT) at ct; errors sa, ct.

**Ada call:** `Cons.Pt_First_Derivatives (SA, CT : Real) return N.Pair_Result`, in an instance of `Conservative`.

Example:

```ada
R : constant N.Result := Cons.Pt_First_Derivatives (35.0, 10.0);
```

### Ct_From_Enthalpy

**In plain words:** Solve enthalpy(sa, ct, p) = h for ct; errors sa, h, p.

**Ada call:** `Cons.Ct_From_Enthalpy (SA, H, P : Real) return N.Result`, in an instance of `Conservative`.

Example:

```ada
R : constant N.Result := Cons.Ct_From_Enthalpy (35.0, 100_000.0, 1_000.0);
```

### Sr_From_Sp

**In plain words:** Changes the salinity that an instrument reports into Reference Salinity, a value in g/kg.

**Inputs:**

- `sp`: Practical Salinity. It has no unit. Any finite number, 0 or more.

**Result:** Reference Salinity in g/kg.

**It fails when:** `sp` is not a finite number or is below 0; or the result is too large for the number type.

**Ada call:** `Sal.Sr_From_Sp (SP : Real) return N.Result`, in an instance of `Salinity`.

Example:

```ada
R : constant N.Result := Sal.Sr_From_Sp (35.0);
```

### Sp_From_Sr

**In plain words:** Changes Reference Salinity back into the salinity that an instrument reports.

**Inputs:**

- `sr`: Reference Salinity in g/kg. Any finite number, 0 or more.

**Result:** Practical Salinity, with no unit.

**It fails when:** `sr` is not a finite number or is below 0; or the result is too large for the number type.

**Ada call:** `Sal.Sp_From_Sr (SR : Real) return N.Result`, in an instance of `Salinity`.

Example:

```ada
R : constant N.Result := Sal.Sp_From_Sr (35.0);
```

### Sa_From_Sp

**In plain words:** Changes the salinity that an instrument reports into Absolute Salinity, when you know the local anomaly. Most other functions of this library need Absolute Salinity.

**Inputs:**

- `sp`: Practical Salinity. It has no unit. Any finite number, 0 or more.
- `delta_sa`: the Absolute Salinity Anomaly in g/kg. You supply it. Any finite number.

**Result:** Absolute Salinity in g/kg.

**It fails when:** `sp` is not a finite number or is below 0; `delta_sa` is not a finite number; the result is below 0; or the result is too large for the number type.

**Ada call:** `Sal.Sa_From_Sp (SP, Delta_SA : Real) return N.Result`, in an instance of `Salinity`.

Example:

```ada
R : constant N.Result := Sal.Sa_From_Sp (35.0, 0.0);
```

### Sp_From_Sa

**In plain words:** Changes Absolute Salinity into the salinity that an instrument reports, when you know the local anomaly.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `delta_sa`: the Absolute Salinity Anomaly in g/kg. You supply it. Any finite number.

**Result:** Practical Salinity, with no unit.

**It fails when:** `sa` is not a finite number or is below 0; `delta_sa` is not a finite number; `sa - delta_sa` is below 0; or the result is too large for the number type.

**Ada call:** `Sal.Sp_From_Sa (SA, Delta_SA : Real) return N.Result`, in an instance of `Salinity`.

Example:

```ada
R : constant N.Result := Sal.Sp_From_Sa (35.0, 0.0);
```

### T_Freezing

**In plain words:** Tells you the temperature at which seawater starts to freeze. You need it to know if sea water is near ice.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Freezing temperature in degrees C.

**It fails when:** `sa` or `p` is not a finite number or is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Ada call:** `Frz.T_Freezing (SA, P : Real) return N.Result`, in an instance of `Freezing`.

Example:

```ada
R : constant N.Result := Frz.T_Freezing (35.0, 1_000.0);
```

### Ct_Freezing

**In plain words:** Tells you the freezing point of seawater as a Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Freezing Conservative Temperature in degrees C.

**It fails when:** `sa` or `p` is not a finite number or is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Ada call:** `Frz.Ct_Freezing (SA, P : Real) return N.Result`, in an instance of `Freezing`.

Example:

```ada
R : constant N.Result := Frz.Ct_Freezing (35.0, 1_000.0);
```

### T_Freezing_Air

**In plain words:** Tells you the freezing point of seawater that holds dissolved air.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `p`: sea pressure in dbar. Any finite number, 0 or more.
- `saturation_fraction`: how much air the water holds, from 0 (no air) to 1 (full). With 0 the result is the air-free value.

**Result:** Freezing temperature of air-saturated seawater in degrees C.

**It fails when:** `sa`, `p` or `saturation_fraction` is not a finite number, `sa` or `p` is below 0, or the fraction is outside 0 to 1. The checks run in the order sa, p, saturation_fraction. The internal search can also fail to settle.

**Ada call:** `Frz.T_Freezing_Air (SA, P, Saturation_Fraction : Real) return N.Result`, in an instance of `Freezing`.

Example:

```ada
R : constant N.Result := Frz.T_Freezing_Air (35.16504, 0.0, 1.0);
--  R.Value is -1.92101431544 (the Go port gives -1.9210143154412254)
```

### Ct_Freezing_Air

**In plain words:** The same freezing point as a Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `p`: sea pressure in dbar. Any finite number, 0 or more.
- `saturation_fraction`: how much air the water holds, from 0 (no air) to 1 (full). With 0 the result is the air-free value.

**Result:** Freezing Conservative Temperature of air-saturated seawater in degrees C.

**It fails when:** `sa`, `p` or `saturation_fraction` is not a finite number, `sa` or `p` is below 0, or the fraction is outside 0 to 1. The checks run in the order sa, p, saturation_fraction. The internal search can also fail to settle.

**Ada call:** `Frz.Ct_Freezing_Air (SA, P, Saturation_Fraction : Real) return N.Result`, in an instance of `Freezing`.

Example:

```ada
R : constant N.Result := Frz.Ct_Freezing_Air (35.16504, 0.0, 1.0);
```

### T_Freezing_Dsa

**In plain words:** How the freezing temperature changes when the salinity changes.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. It must be positive.
- `p`: sea pressure in dbar. Any finite number, 0 or more.

**Result:** The rate of change of the freezing temperature with Absolute Salinity, in K/(g/kg) when read as a ratio of the derivatives of the freezing curve.

**It fails when:** `sa` is not positive, or the errors of `T_Freezing` apply.

**Ada call:** `Frz.T_Freezing_Dsa (SA, P : Real) return N.Result`, in an instance of `Freezing`.

Example:

```ada
R : constant N.Result := Frz.T_Freezing_Dsa (35.0, 1_000.0);
```

### T_Freezing_Dp

**In plain words:** How the freezing temperature changes when the pressure changes.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. Any finite number, 0 or more.
- `p`: sea pressure in dbar. Any finite number, 0 or more.

**Result:** The rate of change of the freezing temperature with pressure, in K/Pa.

**It fails when:** the errors of `T_Freezing` apply.

**Ada call:** `Frz.T_Freezing_Dp (SA, P : Real) return N.Result`, in an instance of `Freezing`.

Example:

```ada
R : constant N.Result := Frz.T_Freezing_Dp (35.0, 1_000.0);
```

### Latentheat_Melting

**In plain words:** The energy that it takes to melt ice into seawater at the freezing point.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. Any finite number, 0 or more.
- `p`: sea pressure in dbar. Any finite number, 0 or more.

**Result:** The latent heat of melting at the freezing point, in J/kg.

**It fails when:** the errors of `T_Freezing` apply.

**Ada call:** `Frz.Latentheat_Melting (SA, P : Real) return N.Result`, in an instance of `Freezing`.

Example:

```ada
R : constant N.Result := Frz.Latentheat_Melting (35.0, 1_000.0);
```

### Sa_Freezing_From_T

**In plain words:** The salinity of seawater that freezes at a given temperature and pressure. It is the reverse of `T_Freezing`.

**Inputs:**

- `t`: temperature in degrees C (ITS-90). Any finite number.
- `p`: sea pressure in dbar. Any finite number, 0 or more.

**Result:** Absolute Salinity in g/kg.

**It fails when:** `t` or `p` is not a finite number, or `p` is below 0. It gives `No_Value` above the freezing point of pure water or for a negative root, and `No_Convergence` when the search does not settle.

**Ada call:** `Frz.Sa_Freezing_From_T (T, P : Real) return N.Result`, in an instance of `Freezing`.

Example:

```ada
R : constant N.Result := Frz.Sa_Freezing_From_T (-1.9, 0.0);
```

### Melting_Ice_Sa_Ct_Ratio

**In plain words:** How much the Absolute Salinity and the Conservative Temperature change when ice melts into seawater, as a ratio.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. It must be positive.
- `ct`: Conservative Temperature in degrees C.
- `p`: sea pressure in dbar. Any finite number, 0 or more.
- `t_ih`: temperature of the ice in degrees C.

**Result:** The ratio sa h_ct / (h - h_ih - sa h_sa), in (g/kg)/K.

**It fails when:** `sa` is not positive, or `ct`, `p` or `t_ih` is not a finite number, or `p` is below 0.

**Ada call:** `Frz.Melting_Ice_Sa_Ct_Ratio (SA, CT, P, T_Ih : Real) return N.Result`, in an instance of `Freezing`.

Example:

```ada
R : constant N.Result :=
  Frz.Melting_Ice_Sa_Ct_Ratio (35.0, 0.0, 1_000.0, -10.0);
```

### Melting_Ice_Equilibrium_Sa_Ct_Ratio

**In plain words:** The same ratio as `Melting_Ice_Sa_Ct_Ratio`, taken at the freezing state of the seawater.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. It must be positive.
- `p`: sea pressure in dbar. Any finite number, 0 or more.

**Result:** The ratio at the freezing state, in (g/kg)/K.

**It fails when:** `sa` is not positive, or `p` is not a finite number or is below 0.

**Ada call:** `Frz.Melting_Ice_Equilibrium_Sa_Ct_Ratio (SA, P : Real) return N.Result`, in an instance of `Freezing`.

Example:

```ada
R : constant N.Result :=
  Frz.Melting_Ice_Equilibrium_Sa_Ct_Ratio (35.0, 1_000.0);
```

### Melting_Ice_Into_Seawater

**In plain words:** The new Absolute Salinity and Conservative Temperature of seawater after a mass fraction of ice melts into it at constant enthalpy.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C.
- `p`: sea pressure in dbar. Any finite number, 0 or more.
- `w_ih`: mass fraction of ice that melts. From 0 up to, but not including, 1.
- `t_ih`: temperature of the ice in degrees C.

**Result:** A pair: the new Absolute Salinity and the new Conservative Temperature.

**It fails when:** `sa`, `ct`, `p`, `w_ih` or `t_ih` is outside its range. The checks run in that order.

**Ada call:** `Frz.Melting_Ice_Into_Seawater (SA, CT, P, W_Ih, T_Ih : Real) return Pair_Result`, in an instance of `Freezing`.

Example:

```ada
R : constant Frz.Pair_Result :=
  Frz.Melting_Ice_Into_Seawater (35.0, 0.0, 1_000.0, 0.0, -10.0);
```

### Ct_Freezing_First_Derivatives

**In plain words:** How fast the freezing Conservative Temperature changes with salinity and with pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. It must be positive.
- `p`: sea pressure in dbar. Any finite number, 0 or more.

**Result:** A pair: the derivative with respect to Absolute Salinity in K/(g/kg), and the derivative with respect to pressure in K/Pa.

**It fails when:** the errors of `T_Freezing` apply.

**Ada call:** `Frz.Ct_Freezing_First_Derivatives (SA, P : Real) return Pair_Result`, in an instance of `Freezing`.

Example:

```ada
R : constant Frz.Pair_Result :=
  Frz.Ct_Freezing_First_Derivatives (35.0, 1_000.0);
```

### Sa_Freezing_From_Ct

**In plain words:** The salinity of seawater whose freezing Conservative Temperature is a given value. It is the reverse of `Ct_Freezing`.

**Inputs:**

- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. Any finite number, 0 or more.

**Result:** Absolute Salinity in g/kg.

**It fails when:** `ct` or `p` is not a finite number, or `p` is below 0. It gives `No_Value` above the pure-water limit or for a negative root.

**Ada call:** `Frz.Sa_Freezing_From_Ct (CT, P : Real) return N.Result`, in an instance of `Freezing`.

Example:

```ada
R : constant N.Result := Frz.Sa_Freezing_From_Ct (-1.9, 1_000.0);
```

### Pressure_Freezing_Ct

**In plain words:** The pressure at which seawater of a given salinity freezes at a given Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.

**Result:** Sea pressure in dbar.

**It fails when:** `sa` or `ct` is not a finite number, or `sa` is below 0. It gives `No_Value` above the surface limit or for a negative root.

**Ada call:** `Frz.Pressure_Freezing_Ct (SA, CT : Real) return N.Result`, in an instance of `Freezing`.

Example:

```ada
R : constant N.Result := Frz.Pressure_Freezing_Ct (35.0, -1.9);
```

Uncertain overloads of `Freezing` for `Melting_Ice_Sa_Ct_Ratio`, `Melting_Ice_Equilibrium_Sa_Ct_Ratio`, `Melting_Ice_Into_Seawater` and `Ct_Freezing_First_Derivatives` take a `Measured` for each input and an optional correlation (`Rho` for two inputs, `Correlation_4` or `Correlation_5` for more). The value has the bits of the plain call. The gradient is a 5-point finite difference of the plain call. A two-output function returns `Pair_Measured`.

Uncertain overloads of `Frazil` for `Frazil_Ratios_Adiabatic`, `Frazil_Properties` and `Frazil_Properties_Potential` take a `Measured` for each of the three inputs and an optional `Correlation_3`. Each returns a `Triple_Measured`: one `Measured_Result` (value, std_dev, gradient, note) for each output. The value has the bits of the plain call. The gradient is a 5-point finite difference that turns one-sided at a domain limit or at the regime change; the note `near_limit` names the input near a limit (for `Frazil_Properties`, `h_bulk` near the regime change).

### Pot_Enthalpy_Ice_Freezing

**In plain words:** The potential enthalpy of ice at the freezing point of seawater.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. Any finite number, 0 or more.
- `p`: sea pressure in dbar. Any finite number, 0 or more.

**Result:** The enthalpy of ice at the freezing temperature, in J/kg.

**It fails when:** the errors of `T_Freezing` apply.

**Ada call:** `Frz.Pot_Enthalpy_Ice_Freezing (SA, P : Real) return N.Result`, in an instance of `Freezing`.

Example:

```ada
R : constant N.Result := Frz.Pot_Enthalpy_Ice_Freezing (35.0, 1_000.0);
```

### Gibbs_Ice

**In plain words:** Gives the Gibbs energy of ice, or one of its rates of change. You need it for a property of ice that has no function of its own.

**Inputs:**

- `nt`, `np`: how many times to take the rate of change with respect to temperature and pressure. Whole numbers; `nt + np` is at most 2.
- `t`: ice temperature in degrees C (ITS-90). Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** The Gibbs energy of ice in J/kg, or the chosen rate of change.

**It fails when:** `nt + np` is more than 2; `t` is not a finite number; `p` is not finite or is below 0; or the result is too large for the number type.

**Ada call:** `Ice.Gibbs_Ice (Nt, Np : Natural; T, P : Real) return N.Result`, in an instance of `Ice`.

Example:

```ada
R : constant N.Result := Ice.Gibbs_Ice (0, 0, -10.0, 100.0);
```

### Rho_Ice

**In plain words:** Tells you the density of ice. You need it to know how much ice floats above the water.

**Inputs:**

- `t`: ice temperature in degrees C (ITS-90). Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**It fails when:** `t` is not a finite number; `p` is not finite or is below 0; or the result is too large for the number type.

**Ada call:** `Ice.Rho_Ice (T, P : Real) return N.Result`, in an instance of `Ice`.

Example:

```ada
R : constant N.Result := Ice.Rho_Ice (-10.0, 100.0);
```

### Entropy_Ice

**In plain words:** -g_t; J/(kg K); errors t/p, nonfinite.

**Ada call:** `Ice.Entropy_Ice (T, P : Real) return N.Result`, in an instance of `Ice`.

Example:

```ada
R : constant N.Result := Ice.Entropy_Ice (-10.0, 100.0);
```

### Enthalpy_Ice

**In plain words:** g-(T0+t)g_t; J/kg; errors t/p, nonfinite.

**Ada call:** `Ice.Enthalpy_Ice (T, P : Real) return N.Result`, in an instance of `Ice`.

Example:

```ada
R : constant N.Result := Ice.Enthalpy_Ice (-10.0, 100.0);
```

### Internal_Energy_Ice

**In plain words:** h-(P0+10000p)g_p; J/kg; errors t/p, nonfinite.

**Ada call:** `Ice.Internal_Energy_Ice (T, P : Real) return N.Result`, in an instance of `Ice`.

Example:

```ada
R : constant N.Result := Ice.Internal_Energy_Ice (-10.0, 100.0);
```

### Cp_Ice

**In plain words:** -(T0+t)g_tt; J/(kg K); errors t/p, nonfinite.

**Ada call:** `Ice.Cp_Ice (T, P : Real) return N.Result`, in an instance of `Ice`.

Example:

```ada
R : constant N.Result := Ice.Cp_Ice (-10.0, 100.0);
```

### Specvol_Ice

**In plain words:** g_p; m^3/kg; errors t/p, nonfinite.

**Ada call:** `Ice.Specvol_Ice (T, P : Real) return N.Result`, in an instance of `Ice`.

Example:

```ada
R : constant N.Result := Ice.Specvol_Ice (-10.0, 100.0);
```

### Alpha_Wrt_T_Ice

**In plain words:** g_tp/g_p; 1/K; errors t/p, nonfinite.

**Ada call:** `Ice.Alpha_Wrt_T_Ice (T, P : Real) return N.Result`, in an instance of `Ice`.

Example:

```ada
R : constant N.Result := Ice.Alpha_Wrt_T_Ice (-10.0, 100.0);
```

### Kappa_T_Ice

**In plain words:** -g_pp/g_p; 1/Pa; errors t/p, nonfinite.

**Ada call:** `Ice.Kappa_T_Ice (T, P : Real) return N.Result`, in an instance of `Ice`.

Example:

```ada
R : constant N.Result := Ice.Kappa_T_Ice (-10.0, 100.0);
```

### Kappa_Ice

**In plain words:** (g_tp^2-g_tt*g_pp)/(g_p*g_tt); 1/Pa; errors t/p, nonfinite.

**Ada call:** `Ice.Kappa_Ice (T, P : Real) return N.Result`, in an instance of `Ice`.

Example:

```ada
R : constant N.Result := Ice.Kappa_Ice (-10.0, 100.0);
```

### Sound_Speed_Ice

**In plain words:** g_p sqrt(g_tt/(g_tp^2-g_tt*g_pp)); m/s; errors t/p, nonfinite.

**Ada call:** `Ice.Sound_Speed_Ice (T, P : Real) return N.Result`, in an instance of `Ice`.

Example:

```ada
R : constant N.Result := Ice.Sound_Speed_Ice (-10.0, 100.0);
```

### Adiabatic_Lapse_Rate_Ice

**In plain words:** -g_tp/g_tt; K/Pa; errors t/p, nonfinite.

**Ada call:** `Ice.Adiabatic_Lapse_Rate_Ice (T, P : Real) return N.Result`, in an instance of `Ice`.

Example:

```ada
R : constant N.Result := Ice.Adiabatic_Lapse_Rate_Ice (-10.0, 100.0);
```

### Pressure_Coefficient_Ice

**In plain words:** -g_tp/g_pp; Pa/K; errors t/p, nonfinite.

**Ada call:** `Ice.Pressure_Coefficient_Ice (T, P : Real) return N.Result`, in an instance of `Ice`.

Example:

```ada
R : constant N.Result := Ice.Pressure_Coefficient_Ice (-10.0, 100.0);
```

### Helmholtz_Energy_Ice

**In plain words:** g-(P0+10000p)g_p; J/kg; errors t/p, nonfinite.

**Ada call:** `Ice.Helmholtz_Energy_Ice (T, P : Real) return N.Result`, in an instance of `Ice`.

Example:

```ada
R : constant N.Result := Ice.Helmholtz_Energy_Ice (-10.0, 100.0);
```

### Chem_Potential_Water_Ice

**In plain words:** g; J/kg; errors t/p, nonfinite.

**Ada call:** `Ice.Chem_Potential_Water_Ice (T, P : Real) return N.Result`, in an instance of `Ice`.

Example:

```ada
R : constant N.Result := Ice.Chem_Potential_Water_Ice (-10.0, 100.0);
```

### Pt_From_T_Ice

**In plain words:** Solve g_t(x,p_ref)=g_t(t,p); degrees C; checks t, p, p_ref. No_Value if nonfinite; No_Convergence after 50 failed Newton steps.

**Ada call:** `Ice.Pt_From_T_Ice (T, P, P_Ref : Real) return N.Result`, in an instance of `Ice`.

Example:

```ada
R : constant N.Result := Ice.Pt_From_T_Ice (-10.0, 100.0, 0.0);
```

### Pt0_From_T_Ice

**In plain words:** Solve g_t(x, 0) = g_t(t, p); degrees C; errors t/p, nonfinite.

**Ada call:** `Ice.Pt0_From_T_Ice (T, P : Real) return N.Result`, in an instance of `Ice`.

Example:

```ada
R : constant N.Result := Ice.Pt0_From_T_Ice (-10.0, 100.0);
```

### T_From_Pt0_Ice

**In plain words:** Solve g_t(x, p) = g_t(pt0, 0); degrees C; errors t/p, nonfinite.

**Ada call:** `Ice.T_From_Pt0_Ice (Pt0, P : Real) return N.Result`, in an instance of `Ice`.

Example:

```ada
R : constant N.Result := Ice.T_From_Pt0_Ice (-10.0, 100.0);
```

### N_Squared

**In plain words:** Tells you how stable the layering of the water is between two measurements. A positive number means stable layers.

**Inputs:**

- `sa1`, `sa2`: Absolute Salinity in g/kg at the upper and the lower point. Finite numbers, more than 0.
- `ct1`, `ct2`: Conservative Temperature in degrees C at the two points. Finite numbers.
- `p1`, `p2`: sea pressure in dbar at the two points. `p1` is 0 or more, and `p2` is more than `p1`.
- `grav`: gravity in m/s^2. A finite number, more than 0.

**Result:** The squared buoyancy frequency in 1/s^2.

**It fails when:** an input is not a finite number, `sa1` or `sa2` is 0 or below, `p1` is below 0, `p2` is not more than `p1`, or `grav` is 0 or below; the internal search for a temperature does not settle; or the result is too large for the number type.

**Ada call:** `Stab.N_Squared (SA1, CT1, P1, SA2, CT2, P2, Grav : Real) return N.Result`, in an instance of `Stability`.

Example:

```ada
R : constant N.Result := Stab.N_Squared (35.0, 10.0, 100.0, 35.1, 9.5, 200.0, 9.81);
```

### N_Squared_Profile

**In plain words:** Gives the stability for a whole column of measurements in one call. You need it for a full profile from a ship or a float.

**Inputs:**

- `sa`, `ct`, `p`: lists with the same length, at least 2, in the units of `n_squared`.
- `grav`: gravity in m/s^2. A finite number, more than 0.
- `n2`, `p_mid`: output lists. Each one has one place less than `sa`.

**Result:** Nothing. It writes the stability of each pair into `n2` and the middle pressure into `p_mid`.

**It fails when:** a list is too short or the lists have different lengths; or one pair fails like `n_squared`. The pairs before the failure stay written.

**Ada call:** `Stab.N_Squared_Profile (SA, CT, P : Vector; Grav : Real; N2, P_Mid : in out Vector) return N.Result`, in an instance of `Stability`.

Example: this function works on vectors. Fill `SA`, `CT` and `P` with at least two increasing pressures, and give output vectors that are one element shorter. Call it as `R := Stab.N_Squared_Profile (SA, CT, P, ...);`.

### Turner_Angle

**In plain words:** atan2 (alpha d_ct + beta d_sa, alpha d_ct - beta d_sa), degrees, d_ct = ct1 - ct2, d_sa = sa1 - sa2, alpha and beta at the midpoint. Invalid_Input as N_Squared without grav; No_Value: nonfinite result.

**Ada call:** `Stab.Turner_Angle (SA1, CT1, P1, SA2, CT2, P2 : Real) return N.Result`, in an instance of `Stability`.

Example:

```ada
R : constant N.Result := Stab.Turner_Angle (35.0, 10.0, 100.0, 35.1, 9.5, 200.0);
```

### Stability_Ratio

**In plain words:** alpha d_ct / (beta d_sa), no unit. Errors as Turner_Angle; No_Value also when d_sa is zero.

**Ada call:** `Stab.Stability_Ratio (SA1, CT1, P1, SA2, CT2, P2 : Real) return N.Result`, in an instance of `Stability`.

Example:

```ada
R : constant N.Result := Stab.Stability_Ratio (35.0, 10.0, 100.0, 35.1, 9.5, 200.0);
```

### Turner_Profile

**In plain words:** Turner angle (degrees) and ratio for each neighbour pair. Invalid_Input: "sa", "ct", "p", "tu", "rsubrho", "p_mid".

**Ada call:** `Stab.Turner_Profile (SA, CT, P : Vector; Tu, Rsubrho, P_Mid : in out Vector) return N.Result`, in an instance of `Stability`.

Example: this function works on vectors. Fill `SA`, `CT` and `P` with at least two increasing pressures, and give output vectors that are one element shorter. Call it as `R := Stab.Turner_Profile (SA, CT, P, ...);`.

### Grav

**In plain words:** 9.780327 (1 + (5.2792e-3 + 2.32e-5 s) s) (1 - 2.26e-7 z), with s = sin^2 (lat) computed in binary64. Lat degrees, |lat| <= 90; Z m, finite and <= 0; result m/s^2. Invalid_Input: "lat", "z". No_Value: nonfinite result.

**Ada call:** `Stab.Grav (Lat, Z : Real) return N.Result`, in an instance of `Stability`.

Example:

```ada
R : constant N.Result := Stab.Grav (45.0, -100.0);
```

### Coriolis

**In plain words:** 2 omega sin (lat), omega = 7.292115e-5 1/s; sine in binary64. Lat degrees, in [-90, 90]; result 1/s. Invalid_Input: "lat". No_Value: nonfinite result.

**Ada call:** `Geo.Coriolis (Lat : Real) return N.Result`, in an instance of `Geostrophy`.

Example:

```ada
R : constant N.Result := Geo.Coriolis (45.0);
```

### Geo_Strf_Dyn_Height_Trapz

**In plain words:** Dynamic height anomaly of a profile by the trapezoid rule on Specvol_Anom_Standard, zero at P_Ref (linear in between); m^2/s^2. SA g/kg, CT degrees C, P and P_Ref dbar, P strictly increasing. Invalid_Input: "sa" (fewer than two), "ct", "p", "p_ref", "out" (lengths), then each level, "p" when not increasing, "p_ref" when outside the range.

**Ada call:** `Geo.Geo_Strf_Dyn_Height_Trapz (SA, CT, P : Vector; P_Ref : Real; Strf : in out Vector) return N.Result`, in an instance of `Geostrophy`.

The vectors need at least two increasing pressures, and `Strf` has the same length, for example `R := Geo.Geo_Strf_Dyn_Height_Trapz (SA, CT, P, 1000.0, Strf);`.

### Geo_Strf_Montgomery_Trapz

**In plain words:** Dyn_Height + Dbar_To_Pa P Specvol_Anom_Standard; m^2/s^2. Errors as Geo_Strf_Dyn_Height_Trapz.

**Ada call:** `Geo.Geo_Strf_Montgomery_Trapz (SA, CT, P : Vector; P_Ref : Real; Strf : in out Vector) return N.Result`, in an instance of `Geostrophy`.

### Geostrophic_Velocity

**In plain words:** (strf_b - strf_a) / (f distance); m/s, f = Coriolis (lat). Invalid_Input: "strf_a", "strf_b", "distance" (not positive), then "lat" (also when f is 0). No_Value: nonfinite result.

**Ada call:** `Geo.Geostrophic_Velocity (Strf_A, Strf_B, Distance, Lat : Real) return N.Result`, in an instance of `Geostrophy`.

Example:

```ada
R : constant N.Result := Geo.Geostrophic_Velocity (1.0, 2.0, 1.0E3, 30.0);
```

Not in this language: none. Every public function of the library is in this page.

### Sa_From_Rho

**In plain words:** Finds the salinity that gives a stated density.

**Inputs:**

- `rho`: in-situ density in kg/m^3. Finite, above 0.
- `ct`: Conservative Temperature in degrees C. Finite.
- `p`: sea pressure in dbar. Finite, 0 or more.

**Result:** Absolute Salinity in g/kg.

**It fails when:** an input is bad (checks in the order rho, ct, p), or the density is below that of pure water (`No_Value`).

**Ada call:** `C.Sa_From_Rho (Rho_In, CT, P : Real) return N.Result`, in an instance of `Ct_Props`.

Example:

```ada
R : constant N.Result := C.Sa_From_Rho (1027.0, 10.0, 0.0);
--  R.Value is 35.2265895240574
```

### Ct_Maxdensity

**In plain words:** Finds the Conservative Temperature at which seawater is densest.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. Finite, 0 or more.
- `p`: sea pressure in dbar. Finite, 0 or more.

**Result:** Conservative Temperature of maximum density in degrees C, searched in -5 to 10.

**It fails when:** `sa` or `p` is bad, or the maximum is not inside the range (`No_Value`, for example at sa 120).

**Ada call:** `C.Ct_Maxdensity (SA, P : Real) return N.Result`, in an instance of `Ct_Props`.

Example:

```ada
R : constant N.Result := C.Ct_Maxdensity (20.0, 0.0);
--  R.Value is -0.392183863640409
```

### Frazil_Properties

**In plain words:** Gives the state after ice has frozen out of seawater with a given total salt and heat.

**Inputs:**

- `sa_bulk`: bulk Absolute Salinity in g/kg. Finite, above 0.
- `h_bulk`: bulk enthalpy in J/kg. Finite.
- `p`: sea pressure in dbar. Finite, 0 or more.

**Result:** `Triple_Result` with `Values` (1 .. 3): final salinity in g/kg, Conservative Temperature in degrees C, ice mass fraction.

**It fails when:** an input is bad (order sa_bulk, h_bulk, p), no ice fraction in 0 to below 1 fits (`No_Value`), or the Newton solve does not settle (`No_Convergence`).

**Ada call:** `Z.Frazil_Properties (SA_Bulk, H_Bulk, P : Real) return Triple_Result`, in an instance of `Frazil`.

Example:

```ada
R : constant Z.Triple_Result := Z.Frazil_Properties (34.65, -10842.58911218056267, 10.0);
--  R.Values is (35.0, -1.91456526526873, 0.0100000000000002)
--  Z.Frazil_Properties (0.0, 0.0, 0.0) gives: invalid input sa_bulk: must be finite and greater than 0
```

### Frazil_Properties_Potential

**In plain words:** The same as `Frazil_Properties`, with the bulk potential enthalpy as input.

**Inputs:** `sa_bulk` in g/kg, `h_pot_bulk` in J/kg, `p` in dbar; limits as above.

**Result:** `Triple_Result`: final salinity g/kg, Conservative Temperature degrees C, ice mass fraction.

**It fails when:** as `Frazil_Properties` (the second name is `h_pot_bulk`).

**Ada call:** `Z.Frazil_Properties_Potential (SA_Bulk, H_Pot_Bulk, P : Real) return Triple_Result`.

Example:

```ada
R : constant Z.Triple_Result := Z.Frazil_Properties_Potential (34.65, -10939.975897121746373, 10.0);
--  R.Values is (35.0, -1.91456526526873, 0.0100000000000002)
```

### Frazil_Ratios_Adiabatic

**In plain words:** Gives how the freezing state changes when ice melts or forms at constant entropy.

**Inputs:** `sa` in g/kg (above 0), `p` in dbar (0 or more), `w_ih` ice mass fraction (0 to below 1).

**Result:** `Triple_Result`: dsa/dct in (g/kg)/K, dsa/dp in g/kg per dbar, dct/dp in K per dbar.

**It fails when:** an input is bad (order sa, p, w_ih), or the freezing step fails.

**Ada call:** `Z.Frazil_Ratios_Adiabatic (SA, P, W_Ih : Real) return Triple_Result`.

Example:

```ada
R : constant Z.Triple_Result := Z.Frazil_Ratios_Adiabatic (35.0, 100.0, 0.1);
--  R.Values is (0.455370562582242, -3.41087301228381E-08, -7.49032390882270E-08)
```

## Example

The program below is `ada/examples/example_demo.adb`. It uses `Gibbs`, `Rho_T` and `Ct_From_T`, and it shows one error. The AUnit test of the repository checks that this code and this output equal the files, so a change in one place fails the test and names the line.

```ada
--  Copyright (c) 2026 Kevin J. Rice

with Ada.Characters.Latin_1;
with Ada.Long_Float_Text_IO;
with Ricemath_Teos10;
with Ricemath_Teos10.Numerics;
with Ricemath_Teos10.Numerics.Conservative;
with Ricemath_Teos10.Numerics.Density;
with Ricemath_Teos10.Numerics.Gibbs;

package body Example_Demo is
   package N is new Ricemath_Teos10.Numerics (Long_Float);
   package G is new N.Gibbs;
   package D is new N.Density;
   package C is new N.Conservative;

   use type Ricemath_Teos10.Status_Kind;

   function Image (Value : Long_Float) return String;
   function Image (Value : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, Value, Aft => 6, Exp => 0);
      for First in Buffer'Range loop
         if Buffer (First) /= ' ' then
            return Buffer (First .. Buffer'Last);
         end if;
      end loop;
      return Buffer;
   end Image;

   function Output return String is
      LF   : constant Character := Ada.Characters.Latin_1.LF;
      Gib  : constant N.Result := G.Gibbs (0, 0, 0, 0.0, 0.0, 0.0);
      Rho  : constant N.Result := D.Rho_T (35.0, 10.0, 1_000.0);
      Ct   : constant N.Result := C.Ct_From_T (35.0, 10.0, 1_000.0);
      Bad  : constant N.Result := D.Rho_T (-1.0, 10.0, 1_000.0);
      Text : constant String :=
        (if Gib.Kind = Ricemath_Teos10.Ok
         then "gibbs: " & Image (Gib.Value) & " J/kg" & LF
         else "gibbs: error" & LF)
        & (if Rho.Kind = Ricemath_Teos10.Ok
           then "rho_t: " & Image (Rho.Value) & " kg/m^3" & LF
           else "rho_t: error" & LF)
        & (if Ct.Kind = Ricemath_Teos10.Ok
           then "ct_from_t: " & Image (Ct.Value) & " degC" & LF
           else "ct_from_t: error" & LF);
   begin
      if Bad.Kind = Ricemath_Teos10.Ok then
         return Text & "no error" & LF;
      end if;
      return Text & "error: " & Ricemath_Teos10.Display (Bad.Failure) & LF;
   end Output;
end Example_Demo;
```

The checked output:

<!-- expected output of ada/examples/example_demo.adb -->
```text
gibbs: 101.342743 J/kg
rho_t: 1031.305621 kg/m^3
ct_from_t: 9.872264 degC
error: invalid input sa: must be finite and at least 0
```

## Numbers with an uncertainty

The [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-teos10/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side.

Plain calls do not change. A plain call has the same signature, error messages, result bits and
speed as before. The uncertain overloads below are extra functions with the same name.

An input is a `Measured` record: `Value` and `Std_Dev`. The overload returns a `Measured_Result`:
the value (same bits as the plain call), the `Std_Dev` of the result, the gradient `Grad` (one
entry per input) and a `Note`. Plain and uncertain calls side by side:

```ada
Plain : constant N.Result := I.Specvol_Ice (-10.0, 1000.0);
Unc   : constant N.Measured_Result :=
  I.Specvol_Ice ((Value => -10.0, Std_Dev => 0.1),
                 (Value => 1000.0, Std_Dev => 5.0));
--  Unc.Number = Plain.Value; N.Image (Unc) shows value, std_dev and note.
```

Variance of the result: the sum over i and j of `g(i) g(j) u(i) u(j) r(i)(j)`. The optional third
argument `Rho` is the correlation of the two inputs (0.0 when none). `Std_Dev` 0 is an exact input.

How to read the note: it is empty when nothing is near a limit. `near_limit: p` means that the
nominal input minus 2 `Std_Dev` leaves the range of that input (p below 0); the full result is
still returned with the success status. `Image` shows the note. A negative, infinite or NaN
`Std_Dev` gives `Invalid_Input` with the name `std_dev`. A nominal input outside the range gives
the error of the plain call. `Value_Of` raises `Unavailable_Output` for an error result.

Overloads exist for `Rho_Ice`, `Specvol_Ice`, `Entropy_Ice`, `Enthalpy_Ice`,
`Internal_Energy_Ice`, `Helmholtz_Energy_Ice` and `Chem_Potential_Water_Ice`, and for `Sr_From_Sp`,
`Sp_From_Sr`, `Sa_From_Sp` and `Sp_From_Sa` (`Rho` is the correlation of the two inputs). The `Ct_Props` functions `Rho`, `Specvol`, `Alpha`,
`Beta`, `Sound_Speed`, `Enthalpy`, `Internal_Energy`, `Kappa`, `Alpha_On_Beta`,
`Specvol_Anom_Standard` and `Dynamic_Enthalpy` take a `Measured` for each of `SA`, `CT` and `P` and an
optional `Correlation_3`; `Sigma0` to `Sigma4` take `SA` and `CT` and a real correlation (the
gradient has two entries). The gradient is exact (chain rule through the potential and in-situ
temperature). `Pt0_From_T` and `Ct_From_T` take a `Measured` for each of `SA`, `T` and `P` and an optional
`Correlation_3`. `T_Freezing` and `Ct_Freezing` take a `Measured` for `SA` and `P` and a real correlation
(the gradient has two entries; `SA = 0` with an `SA` std_dev above 0 is the seam error). `Pot_Enthalpy_From_Pt`, `Ct_From_Pt`, `Entropy_From_Pt`, `Pt_From_Ct` and `Entropy_From_Ct` take a `Measured` for
each of `SA` and the second input and a real correlation (two gradient entries; the seam error and
`near_limit: sa` as above). The other
functions follow in later changes: `Sa_From_Rho`, `Ct_Maxdensity` and the rest of the `Conservative`,
`Potential`, `Freezing`, `Frazil`, `Stability` and `Geostrophy` functions.

### Every uncertainty form: a plain call and a call with an uncertainty

Each function below has an overload with `Measured` inputs that is in the coverage test
`tests/ada_uncertain_coverage.rs` (it reads the C headers and fails when a form is missing). The
sample values show the call shape only. This list is generated by `tools/gen_ada_uncertain_docs.py`;
do not edit it by hand. A function with a correlation has an optional last argument.

<!-- ada-uncertain-examples:begin (generated by tools/gen_ada_uncertain_docs.py) -->
- `Chem_Potential_Water_T`: plain `Chemical.Chem_Potential_Water_T (35.0, 10.0, 100.0)`; with an uncertainty `Chemical.Chem_Potential_Water_T ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Chem_Potential_Relative_T`: plain `Chemical.Chem_Potential_Relative_T (35.0, 10.0, 100.0)`; with an uncertainty `Chemical.Chem_Potential_Relative_T ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Dilution_Coefficient_T`: plain `Chemical.Dilution_Coefficient_T (35.0, 10.0, 100.0)`; with an uncertainty `Chemical.Dilution_Coefficient_T ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Ct_From_T`: plain `Conservative.Ct_From_T (35.0, 10.0, 100.0)`; with an uncertainty `Conservative.Ct_From_T ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Pot_Enthalpy_From_Pt`: plain `Conservative.Pot_Enthalpy_From_Pt (35.0, 10.0)`; with an uncertainty `Conservative.Pot_Enthalpy_From_Pt ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01))` (a `Measured_Result`).
- `Ct_From_Pt`: plain `Conservative.Ct_From_Pt (35.0, 10.0)`; with an uncertainty `Conservative.Ct_From_Pt ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01))` (a `Measured_Result`).
- `Entropy_From_Pt`: plain `Conservative.Entropy_From_Pt (35.0, 10.0)`; with an uncertainty `Conservative.Entropy_From_Pt ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01))` (a `Measured_Result`).
- `Pt_From_Ct`: plain `Conservative.Pt_From_Ct (35.0, 10.0)`; with an uncertainty `Conservative.Pt_From_Ct ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01))` (a `Measured_Result`).
- `Entropy_From_Ct`: plain `Conservative.Entropy_From_Ct (35.0, 10.0)`; with an uncertainty `Conservative.Entropy_From_Ct ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01))` (a `Measured_Result`).
- `Pt_From_Entropy`: plain `Conservative.Pt_From_Entropy (35.0, 400.0)`; with an uncertainty `Conservative.Pt_From_Entropy ((Value => 35.0, Std_Dev => 0.01), (Value => 400.0, Std_Dev => 0.01))` (a `Measured_Result`).
- `Ct_From_Entropy`: plain `Conservative.Ct_From_Entropy (35.0, 400.0)`; with an uncertainty `Conservative.Ct_From_Entropy ((Value => 35.0, Std_Dev => 0.01), (Value => 400.0, Std_Dev => 0.01))` (a `Measured_Result`).
- `T_From_Ct`: plain `Conservative.T_From_Ct (35.0, 10.0, 100.0)`; with an uncertainty `Conservative.T_From_Ct ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Ct_From_Enthalpy`: plain `Conservative.Ct_From_Enthalpy (35.0, 40000.0, 100.0)`; with an uncertainty `Conservative.Ct_From_Enthalpy ((Value => 35.0, Std_Dev => 0.01), (Value => 40000.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Ct_First_Derivatives`: plain `Conservative.Ct_First_Derivatives (35.0, 10.0)`; with an uncertainty `Conservative.Ct_First_Derivatives ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01))` (a `Pair_Measured`).
- `Ct_First_Derivatives_Wrt_T`: plain `Conservative.Ct_First_Derivatives_Wrt_T (35.0, 10.0, 100.0)`; with an uncertainty `Conservative.Ct_First_Derivatives_Wrt_T ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Triple_Measured`).
- `Pt_First_Derivatives`: plain `Conservative.Pt_First_Derivatives (35.0, 10.0)`; with an uncertainty `Conservative.Pt_First_Derivatives ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01))` (a `Pair_Measured`).
- `Rho`: plain `Ct_Props.Rho (35.0, 10.0, 100.0)`; with an uncertainty `Ct_Props.Rho ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Specvol`: plain `Ct_Props.Specvol (35.0, 10.0, 100.0)`; with an uncertainty `Ct_Props.Specvol ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Alpha`: plain `Ct_Props.Alpha (35.0, 10.0, 100.0)`; with an uncertainty `Ct_Props.Alpha ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Beta`: plain `Ct_Props.Beta (35.0, 10.0, 100.0)`; with an uncertainty `Ct_Props.Beta ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Sound_Speed`: plain `Ct_Props.Sound_Speed (35.0, 10.0, 100.0)`; with an uncertainty `Ct_Props.Sound_Speed ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Enthalpy`: plain `Ct_Props.Enthalpy (35.0, 10.0, 100.0)`; with an uncertainty `Ct_Props.Enthalpy ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Internal_Energy`: plain `Ct_Props.Internal_Energy (35.0, 10.0, 100.0)`; with an uncertainty `Ct_Props.Internal_Energy ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Kappa`: plain `Ct_Props.Kappa (35.0, 10.0, 100.0)`; with an uncertainty `Ct_Props.Kappa ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Alpha_On_Beta`: plain `Ct_Props.Alpha_On_Beta (35.0, 10.0, 100.0)`; with an uncertainty `Ct_Props.Alpha_On_Beta ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Specvol_Anom_Standard`: plain `Ct_Props.Specvol_Anom_Standard (35.0, 10.0, 100.0)`; with an uncertainty `Ct_Props.Specvol_Anom_Standard ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Dynamic_Enthalpy`: plain `Ct_Props.Dynamic_Enthalpy (35.0, 10.0, 100.0)`; with an uncertainty `Ct_Props.Dynamic_Enthalpy ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Sigma0`: plain `Ct_Props.Sigma0 (35.0, 10.0)`; with an uncertainty `Ct_Props.Sigma0 ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01))` (a `Measured_Result`).
- `Sigma1`: plain `Ct_Props.Sigma1 (35.0, 10.0)`; with an uncertainty `Ct_Props.Sigma1 ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01))` (a `Measured_Result`).
- `Sigma2`: plain `Ct_Props.Sigma2 (35.0, 10.0)`; with an uncertainty `Ct_Props.Sigma2 ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01))` (a `Measured_Result`).
- `Sigma3`: plain `Ct_Props.Sigma3 (35.0, 10.0)`; with an uncertainty `Ct_Props.Sigma3 ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01))` (a `Measured_Result`).
- `Sigma4`: plain `Ct_Props.Sigma4 (35.0, 10.0)`; with an uncertainty `Ct_Props.Sigma4 ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01))` (a `Measured_Result`).
- `Sa_From_Rho`: plain `Ct_Props.Sa_From_Rho (1027.0, 10.0, 100.0)`; with an uncertainty `Ct_Props.Sa_From_Rho ((Value => 1027.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Ct_Maxdensity`: plain `Ct_Props.Ct_Maxdensity (35.0, 100.0)`; with an uncertainty `Ct_Props.Ct_Maxdensity ((Value => 35.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Alpha_Wrt_T`: plain `Density.Alpha_Wrt_T (35.0, 10.0, 100.0)`; with an uncertainty `Density.Alpha_Wrt_T ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Beta_Const_T`: plain `Density.Beta_Const_T (35.0, 10.0, 100.0)`; with an uncertainty `Density.Beta_Const_T ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Kappa_T`: plain `Density.Kappa_T (35.0, 10.0, 100.0)`; with an uncertainty `Density.Kappa_T ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Kappa_Const_T`: plain `Density.Kappa_Const_T (35.0, 10.0, 100.0)`; with an uncertainty `Density.Kappa_Const_T ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Rho_T`: plain `Density.Rho_T (35.0, 10.0, 100.0)`; with an uncertainty `Density.Rho_T ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Specvol_T`: plain `Density.Specvol_T (35.0, 10.0, 100.0)`; with an uncertainty `Density.Specvol_T ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Sound_Speed_T`: plain `Density.Sound_Speed_T (35.0, 10.0, 100.0)`; with an uncertainty `Density.Sound_Speed_T ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Entropy_T`: plain `Energy.Entropy_T (35.0, 10.0, 100.0)`; with an uncertainty `Energy.Entropy_T ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Enthalpy_T`: plain `Energy.Enthalpy_T (35.0, 10.0, 100.0)`; with an uncertainty `Energy.Enthalpy_T ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Internal_Energy_T`: plain `Energy.Internal_Energy_T (35.0, 10.0, 100.0)`; with an uncertainty `Energy.Internal_Energy_T ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Cp_T`: plain `Energy.Cp_T (35.0, 10.0, 100.0)`; with an uncertainty `Energy.Cp_T ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Frazil_Ratios_Adiabatic`: plain `Frazil.Frazil_Ratios_Adiabatic (35.0, 100.0, 0.1)`; with an uncertainty `Frazil.Frazil_Ratios_Adiabatic ((Value => 35.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0), (Value => 0.1, Std_Dev => 0.01))` (a `Triple_Measured`).
- `Frazil_Properties`: plain `Frazil.Frazil_Properties (35.0, -1.0E5, 100.0)`; with an uncertainty `Frazil.Frazil_Properties ((Value => 35.0, Std_Dev => 0.01), (Value => -1.0E5, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Triple_Measured`).
- `Frazil_Properties_Potential`: plain `Frazil.Frazil_Properties_Potential (35.0, -1.0E5, 100.0)`; with an uncertainty `Frazil.Frazil_Properties_Potential ((Value => 35.0, Std_Dev => 0.01), (Value => -1.0E5, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Triple_Measured`).
- `T_Freezing`: plain `Freezing.T_Freezing (35.0, 100.0)`; with an uncertainty `Freezing.T_Freezing ((Value => 35.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Ct_Freezing`: plain `Freezing.Ct_Freezing (35.0, 100.0)`; with an uncertainty `Freezing.Ct_Freezing ((Value => 35.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `T_Freezing_Air`: plain `Freezing.T_Freezing_Air (35.0, 100.0, 0.5)`; with an uncertainty `Freezing.T_Freezing_Air ((Value => 35.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0), 0.5)` (a `Measured_Result`).
- `Ct_Freezing_Air`: plain `Freezing.Ct_Freezing_Air (35.0, 100.0, 0.5)`; with an uncertainty `Freezing.Ct_Freezing_Air ((Value => 35.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0), 0.5)` (a `Measured_Result`).
- `T_Freezing_Dsa`: plain `Freezing.T_Freezing_Dsa (35.0, 100.0)`; with an uncertainty `Freezing.T_Freezing_Dsa ((Value => 35.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `T_Freezing_Dp`: plain `Freezing.T_Freezing_Dp (35.0, 100.0)`; with an uncertainty `Freezing.T_Freezing_Dp ((Value => 35.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Latentheat_Melting`: plain `Freezing.Latentheat_Melting (35.0, 100.0)`; with an uncertainty `Freezing.Latentheat_Melting ((Value => 35.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Pot_Enthalpy_Ice_Freezing`: plain `Freezing.Pot_Enthalpy_Ice_Freezing (35.0, 100.0)`; with an uncertainty `Freezing.Pot_Enthalpy_Ice_Freezing ((Value => 35.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Sa_Freezing_From_T`: plain `Freezing.Sa_Freezing_From_T (10.0, 100.0)`; with an uncertainty `Freezing.Sa_Freezing_From_T ((Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Sa_Freezing_From_Ct`: plain `Freezing.Sa_Freezing_From_Ct (10.0, 100.0)`; with an uncertainty `Freezing.Sa_Freezing_From_Ct ((Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Pressure_Freezing_Ct`: plain `Freezing.Pressure_Freezing_Ct (35.0, 10.0)`; with an uncertainty `Freezing.Pressure_Freezing_Ct ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01))` (a `Measured_Result`).
- `Melting_Ice_Equilibrium_Sa_Ct_Ratio`: plain `Freezing.Melting_Ice_Equilibrium_Sa_Ct_Ratio (35.0, 100.0)`; with an uncertainty `Freezing.Melting_Ice_Equilibrium_Sa_Ct_Ratio ((Value => 35.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Ct_Freezing_First_Derivatives`: plain `Freezing.Ct_Freezing_First_Derivatives (35.0, 100.0)`; with an uncertainty `Freezing.Ct_Freezing_First_Derivatives ((Value => 35.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Pair_Measured`).
- `Melting_Ice_Sa_Ct_Ratio`: plain `Freezing.Melting_Ice_Sa_Ct_Ratio (35.0, 10.0, 100.0, -5.0)`; with an uncertainty `Freezing.Melting_Ice_Sa_Ct_Ratio ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0), (Value => -5.0, Std_Dev => 0.01))` (a `Measured_Result`).
- `Melting_Ice_Into_Seawater`: plain `Freezing.Melting_Ice_Into_Seawater (35.0, 10.0, 100.0, 0.1, -5.0)`; with an uncertainty `Freezing.Melting_Ice_Into_Seawater ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0), (Value => 0.1, Std_Dev => 0.01), (Value => -5.0, Std_Dev => 0.01))` (a `Pair_Measured`).
- `Coriolis`: plain `Geostrophy.Coriolis (45.0)`; with an uncertainty `Geostrophy.Coriolis ((Value => 45.0, Std_Dev => 0.01))` (a `Measured_Result`).
- `Geostrophic_Velocity`: plain `Geostrophy.Geostrophic_Velocity (10.0, 9.0, 1000.0, 45.0)`; with an uncertainty `Geostrophy.Geostrophic_Velocity ((Value => 10.0, Std_Dev => 0.01), (Value => 9.0, Std_Dev => 0.01), (Value => 1000.0, Std_Dev => 0.01), (Value => 45.0, Std_Dev => 0.01))` (a `Measured_Result`).
- `Gibbs`: plain `Gibbs.Gibbs (0, 0, 0, 35.0, 10.0, 100.0)`; with an uncertainty `Gibbs.Gibbs (0, 0, 0, (Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Gibbs_Ice`: plain `Ice.Gibbs_Ice (0, 0, -10.0, 100.0)`; with an uncertainty `Ice.Gibbs_Ice (0, 0, (Value => -10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Rho_Ice`: plain `Ice.Rho_Ice (-10.0, 100.0)`; with an uncertainty `Ice.Rho_Ice ((Value => -10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Specvol_Ice`: plain `Ice.Specvol_Ice (-10.0, 100.0)`; with an uncertainty `Ice.Specvol_Ice ((Value => -10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Entropy_Ice`: plain `Ice.Entropy_Ice (-10.0, 100.0)`; with an uncertainty `Ice.Entropy_Ice ((Value => -10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Enthalpy_Ice`: plain `Ice.Enthalpy_Ice (-10.0, 100.0)`; with an uncertainty `Ice.Enthalpy_Ice ((Value => -10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Internal_Energy_Ice`: plain `Ice.Internal_Energy_Ice (-10.0, 100.0)`; with an uncertainty `Ice.Internal_Energy_Ice ((Value => -10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Helmholtz_Energy_Ice`: plain `Ice.Helmholtz_Energy_Ice (-10.0, 100.0)`; with an uncertainty `Ice.Helmholtz_Energy_Ice ((Value => -10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Chem_Potential_Water_Ice`: plain `Ice.Chem_Potential_Water_Ice (-10.0, 100.0)`; with an uncertainty `Ice.Chem_Potential_Water_Ice ((Value => -10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Cp_Ice`: plain `Ice.Cp_Ice (-10.0, 100.0)`; with an uncertainty `Ice.Cp_Ice ((Value => -10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Alpha_Wrt_T_Ice`: plain `Ice.Alpha_Wrt_T_Ice (-10.0, 100.0)`; with an uncertainty `Ice.Alpha_Wrt_T_Ice ((Value => -10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Adiabatic_Lapse_Rate_Ice`: plain `Ice.Adiabatic_Lapse_Rate_Ice (-10.0, 100.0)`; with an uncertainty `Ice.Adiabatic_Lapse_Rate_Ice ((Value => -10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Kappa_T_Ice`: plain `Ice.Kappa_T_Ice (-10.0, 100.0)`; with an uncertainty `Ice.Kappa_T_Ice ((Value => -10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Kappa_Ice`: plain `Ice.Kappa_Ice (-10.0, 100.0)`; with an uncertainty `Ice.Kappa_Ice ((Value => -10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Sound_Speed_Ice`: plain `Ice.Sound_Speed_Ice (-10.0, 100.0)`; with an uncertainty `Ice.Sound_Speed_Ice ((Value => -10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Pressure_Coefficient_Ice`: plain `Ice.Pressure_Coefficient_Ice (-10.0, 100.0)`; with an uncertainty `Ice.Pressure_Coefficient_Ice ((Value => -10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Pt_From_T_Ice`: plain `Ice.Pt_From_T_Ice (-10.0, 100.0, 0.0)`; with an uncertainty `Ice.Pt_From_T_Ice ((Value => -10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0), (Value => 0.0, Std_Dev => 0.01))` (a `Measured_Result`).
- `Pt0_From_T_Ice`: plain `Ice.Pt0_From_T_Ice (-10.0, 100.0)`; with an uncertainty `Ice.Pt0_From_T_Ice ((Value => -10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `T_From_Pt0_Ice`: plain `Ice.T_From_Pt0_Ice (-10.0, 100.0)`; with an uncertainty `Ice.T_From_Pt0_Ice ((Value => -10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Pt0_From_T`: plain `Potential.Pt0_From_T (35.0, 10.0, 100.0)`; with an uncertainty `Potential.Pt0_From_T ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0))` (a `Measured_Result`).
- `Pt_From_T`: plain `Potential.Pt_From_T (35.0, 10.0, 100.0, 0.0)`; with an uncertainty `Potential.Pt_From_T ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 1.0), (Value => 0.0, Std_Dev => 0.01))` (a `Measured_Result`).
- `Sr_From_Sp`: plain `Salinity.Sr_From_Sp (35.0)`; with an uncertainty `Salinity.Sr_From_Sp ((Value => 35.0, Std_Dev => 0.01))` (a `Measured_Result`).
- `Sp_From_Sr`: plain `Salinity.Sp_From_Sr (35.0)`; with an uncertainty `Salinity.Sp_From_Sr ((Value => 35.0, Std_Dev => 0.01))` (a `Measured_Result`).
- `Sa_From_Sp`: plain `Salinity.Sa_From_Sp (35.0, 0.1)`; with an uncertainty `Salinity.Sa_From_Sp ((Value => 35.0, Std_Dev => 0.01), (Value => 0.1, Std_Dev => 0.01))` (a `Measured_Result`).
- `Sp_From_Sa`: plain `Salinity.Sp_From_Sa (35.0, 0.1)`; with an uncertainty `Salinity.Sp_From_Sa ((Value => 35.0, Std_Dev => 0.01), (Value => 0.1, Std_Dev => 0.01))` (a `Measured_Result`).
- `N_Squared`: plain `Stability.N_Squared (35.0, 10.0, 100.0, 35.1, 9.9, 200.0, 9.8)`; with an uncertainty `Stability.N_Squared ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 0.01), (Value => 35.1, Std_Dev => 0.01), (Value => 9.9, Std_Dev => 0.01), (Value => 200.0, Std_Dev => 0.01), (Value => 9.8, Std_Dev => 0.01))` (a `Measured_Result`).
- `Turner_Angle`: plain `Stability.Turner_Angle (35.0, 10.0, 100.0, 35.1, 9.9, 200.0)`; with an uncertainty `Stability.Turner_Angle ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 0.01), (Value => 35.1, Std_Dev => 0.01), (Value => 9.9, Std_Dev => 0.01), (Value => 200.0, Std_Dev => 0.01))` (a `Measured_Result`).
- `Stability_Ratio`: plain `Stability.Stability_Ratio (35.0, 10.0, 100.0, 35.1, 9.9, 200.0)`; with an uncertainty `Stability.Stability_Ratio ((Value => 35.0, Std_Dev => 0.01), (Value => 10.0, Std_Dev => 0.01), (Value => 100.0, Std_Dev => 0.01), (Value => 35.1, Std_Dev => 0.01), (Value => 9.9, Std_Dev => 0.01), (Value => 200.0, Std_Dev => 0.01))` (a `Measured_Result`).
- `Grav`: plain `Stability.Grav (45.0, -100.0)`; with an uncertainty `Stability.Grav ((Value => 45.0, Std_Dev => 0.01), (Value => -100.0, Std_Dev => 0.01))` (a `Measured_Result`).
<!-- ada-uncertain-examples:end -->

## Release notes

- 0.1.2: the Ada port has every public function of the Rust crate, with replay checks, AUnit tests, the SPARK silver proof level of the foundation, and this page.

## Licence

MIT or Apache Licence 2.0, at your option. See the footer.

Not in this language: gibbs_u, gibbs_propagate, gibbs_ice_u, gibbs_ice_propagate, call_batch_stats, rm_teos10_bulk_call_stats, rm_teos10_bulk_stats_merge, rm_teos10_bulk_summary_merge (the statistics of the bulk call).

## Technical notes

These notes are for people who maintain the library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
