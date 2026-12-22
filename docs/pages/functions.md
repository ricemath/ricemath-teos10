# ricemath-teos10

**Languages:** [Rust](https://github.com/ricemath/ricemath-teos10/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-teos10/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-teos10/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-teos10/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-teos10/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-teos10/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-teos10/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-teos10/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-teos10/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-teos10/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-teos10/blob/main/docs/pages/under-construction.md#vb)

## In plain words

ricemath-teos10 is a library for people who work with seawater. It turns a few measurements into useful numbers. You give it the salt content, the temperature and the depth of the water. It tells you, for example, how heavy the water is, how fast sound travels in it and at what temperature it freezes. Ocean scientists, ship designers and sonar engineers need these numbers. The numbers follow TEOS-10, the international standard for seawater. Example: you measure water at a depth of 1000 m with a salinity of 35 g/kg and a temperature of 10 degrees C. The library tells you that one cubic metre of it weighs about 1031 kg.

## Words to know

- **TEOS-10**: The international standard for the properties of seawater, from 2010.
- **Gibbs function**: One formula for seawater from which all other properties follow by taking rates of change.
- **Absolute Salinity (`sa`)**: The mass of dissolved salt in 1 kg of seawater, in g/kg.
- **Practical Salinity (`sp`)**: The salinity that an instrument gets from the electrical conductivity of the water. It has no unit.
- **Reference Salinity (`sr`)**: Practical Salinity changed into g/kg with a fixed factor.
- **Absolute Salinity Anomaly (`delta_sa`)**: The small difference between Absolute Salinity and Reference Salinity at one place in the ocean.
- **In-situ temperature (`t`)**: The temperature that a thermometer shows in the water, in degrees C (ITS-90).
- **Potential temperature (`pt`)**: The temperature that the water would have if you moved it to the surface without heat exchange.
- **Conservative Temperature (`ct`)**: A temperature that measures the heat content of the water, in degrees C.
- **Sea pressure (`p`)**: The water pressure above the air pressure at the surface, in dbar. 10 dbar is about 10 m of depth.
- **Specific volume**: The space that 1 kg of the water fills, in m^3/kg.
- **Enthalpy**: The heat content of the water, in J/kg.
- **Entropy**: A measure of the heat that the water cannot turn into work.
- **Buoyancy frequency**: A measure of how strongly the layers of water resist mixing up and down.
- **Newton search**: A method that finds a number by trying better and better guesses.
- **dbar**: A unit of pressure: one tenth of a bar.

## Gibbs function

The Gibbs function is the one formula that all other seawater properties come from.

### gibbs

**In plain words:** Gives the Gibbs energy of seawater, or one of its rates of change. You need it when you want a property that has no function of its own.

**Inputs:**

- `ns`, `nt`, `np`: how many times to take the rate of change with respect to salinity, temperature and pressure. Whole numbers; `ns + nt + np` is at most 2.
- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** The Gibbs energy in J/kg, or the chosen rate of change.

**It fails when:** `ns + nt + np` is more than 2; an input is not a finite number; `sa` or `p` is below 0; `sa` is 0 and `ns` is 1 or more; or the result is too large for the number type.

**Method:** It sums the terms of the TEOS-10 Gibbs polynomial and takes the requested derivative.

## Temperature

These functions change one kind of temperature into another.

### pt_from_t

**In plain words:** Tells you what temperature a water parcel would have if you moved it, without heat exchange, to another pressure. You need it to compare water from different depths.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.
- `p_ref`: reference sea pressure in dbar. Any finite number, 0 or more.

**Result:** Potential temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0, or `p_ref` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It keeps entropy constant and finds the temperature with a Newton search.

### pt0_from_t

**In plain words:** Tells you what temperature a water parcel would have at the sea surface. You need it to compare water from different depths.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Potential temperature at sea pressure 0, in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It calls `pt_from_t` with a reference pressure of 0.

### pot_enthalpy_from_pt

**In plain words:** Tells you the heat content of water at the sea surface, from its potential temperature. You need it as a step towards Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `pt`: potential temperature in degrees C. Any finite number.

**Result:** Potential enthalpy in J/kg.

**It fails when:** an input is not a finite number, `sa` is below 0; or the result is too large for the number type.

**Method:** It evaluates the Gibbs function and its temperature derivative at pressure 0.

### ct_from_pt

**In plain words:** Changes potential temperature into Conservative Temperature. Use Conservative Temperature when you track heat in the ocean.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `pt`: potential temperature in degrees C. Any finite number.

**Result:** Conservative Temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0; or the result is too large for the number type.

**Method:** It divides the potential enthalpy by a fixed heat capacity.

### pt_from_ct

**In plain words:** Changes Conservative Temperature into potential temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.

**Result:** Potential temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It solves the `ct_from_pt` relation for the potential temperature with a Newton search.

### ct_from_t

**In plain words:** Changes the temperature that you measure into Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Conservative Temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It finds the potential temperature first, then converts it.

### t_from_ct

**In plain words:** Changes Conservative Temperature back into the temperature that a thermometer reads at a given depth.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** In-situ temperature in degrees C.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It finds the potential temperature first, then moves it to the pressure `p` with a Newton search.

## Density, sound and compressibility

These functions answer how heavy the water is and how it reacts to heat, salt and pressure. They take in-situ temperature.

### rho_t

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It takes 1 divided by the first pressure derivative of the Gibbs function.

### specvol_t

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills. It is the inverse of density.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific volume in m^3/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It takes the first pressure derivative of the Gibbs function.

### alpha_wrt_t

**In plain words:** Tells you how much the water expands when it gets warmer.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Thermal expansion coefficient in 1/K.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It divides a mixed temperature and pressure derivative of the Gibbs function by the specific volume.

### beta_const_t

**In plain words:** Tells you how much the water shrinks when you add salt.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Haline contraction coefficient in kg/g.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It divides a mixed salinity and pressure derivative of the Gibbs function by the specific volume, with a minus sign.

### kappa_t

**In plain words:** Tells you how much the water shrinks when you squeeze it at a constant temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isothermal compressibility in 1/Pa.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It divides the second pressure derivative of the Gibbs function by the specific volume, with a minus sign.

### kappa_const_t

**In plain words:** Tells you how much the water shrinks when you squeeze it fast, so that no heat flows in or out.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isentropic compressibility in 1/Pa.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It combines three second derivatives of the Gibbs function.

### sound_speed_t

**In plain words:** Tells you how fast sound travels in the water. You need it for sonar and for acoustic work.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Sound speed in m/s.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It combines the specific volume with three second derivatives of the Gibbs function.

## Heat and energy

These functions tell you how much energy the water holds.

### entropy_t

**In plain words:** Tells you the entropy of the water. Entropy is a measure of the heat that the water cannot turn into work.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific entropy in J/(kg K).

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It takes the negative temperature derivative of the Gibbs function.

### enthalpy_t

**In plain words:** Tells you the heat content of the water at its pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific enthalpy in J/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It subtracts the absolute temperature times the temperature derivative from the Gibbs function.

### internal_energy_t

**In plain words:** Tells you the energy that is stored inside the water, without the work of the pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific internal energy in J/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It subtracts the pressure term from the specific enthalpy.

### cp_t

**In plain words:** Tells you how much heat 1 kg of water takes in to warm up by 1 degree at a constant pressure.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Isobaric heat capacity in J/(kg K).

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It multiplies the second temperature derivative of the Gibbs function by the absolute temperature, with a minus sign.

## Properties from Conservative Temperature

These functions are like the density group, but they take Conservative Temperature. Use them when your data comes as Conservative Temperature.

### rho

**In plain words:** Tells you the density of seawater: how many kilograms one cubic metre weighs.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It converts to in-situ temperature, then takes 1 divided by the first pressure derivative of the Gibbs function.

### specvol

**In plain words:** Tells you how many cubic metres one kilogram of seawater fills.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Specific volume in m^3/kg.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It converts to in-situ temperature, then takes the first pressure derivative of the Gibbs function.

### alpha

**In plain words:** Tells you how much the water expands when its Conservative Temperature rises.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Thermal expansion coefficient in 1/K.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### beta

**In plain words:** Tells you how much the water shrinks when you add salt and keep Conservative Temperature constant.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Haline contraction coefficient in kg/g.

**It fails when:** an input is not a finite number, `sa` is 0 or below, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### sound_speed

**In plain words:** Tells you how fast sound travels in the water.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Sound speed in m/s.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It converts to in-situ temperature, then combines Gibbs function derivatives.

### sigma0

**In plain words:** Tells you the density that the water would have at the surface, minus 1000 kg/m^3. Oceanographers use it to see which water floats on which.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `ct`: Conservative Temperature in degrees C. Any finite number.

**Result:** Potential density anomaly in kg/m^3.

**It fails when:** an input is not a finite number, or `sa` is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It calls `rho` at pressure 0 and subtracts 1000.

## Salinity

Salinity tells how salty the water is. These functions change one kind of salinity into another.

### sr_from_sp

**In plain words:** Changes the salinity that an instrument reports into Reference Salinity, a value in g/kg.

**Inputs:**

- `sp`: Practical Salinity. It has no unit. Any finite number, 0 or more.

**Result:** Reference Salinity in g/kg.

**It fails when:** `sp` is not a finite number or is below 0; or the result is too large for the number type.

**Method:** It multiplies Practical Salinity by a fixed factor.

### sp_from_sr

**In plain words:** Changes Reference Salinity back into the salinity that an instrument reports.

**Inputs:**

- `sr`: Reference Salinity in g/kg. Any finite number, 0 or more.

**Result:** Practical Salinity, with no unit.

**It fails when:** `sr` is not a finite number or is below 0; or the result is too large for the number type.

**Method:** It divides Reference Salinity by a fixed factor.

### sa_from_sp

**In plain words:** Changes the salinity that an instrument reports into Absolute Salinity, when you know the local anomaly. Most other functions of this library need Absolute Salinity.

**Inputs:**

- `sp`: Practical Salinity. It has no unit. Any finite number, 0 or more.
- `delta_sa`: the Absolute Salinity Anomaly in g/kg. You supply it. Any finite number.

**Result:** Absolute Salinity in g/kg.

**It fails when:** `sp` is not a finite number or is below 0; `delta_sa` is not a finite number; the result is below 0; or the result is too large for the number type.

**Method:** It multiplies Practical Salinity by a fixed factor and adds the anomaly.

### sp_from_sa

**In plain words:** Changes Absolute Salinity into the salinity that an instrument reports, when you know the local anomaly.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `delta_sa`: the Absolute Salinity Anomaly in g/kg. You supply it. Any finite number.

**Result:** Practical Salinity, with no unit.

**It fails when:** `sa` is not a finite number or is below 0; `delta_sa` is not a finite number; `sa - delta_sa` is below 0; or the result is too large for the number type.

**Method:** It subtracts the anomaly and divides by a fixed factor.

## Chemical potential

Chemical potential tells how strongly a part of the water moves towards a place with less of it. Chemists and ocean modellers use it.

### chem_potential_water_t

**In plain words:** Tells you the chemical potential of the water itself in seawater.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Chemical potential in J/g.

**It fails when:** an input is not a finite number, `sa` is below 0, or `p` is below 0; or the result is too large for the number type.

**Method:** It combines the Gibbs function with its salinity derivative.

### chem_potential_relative_t

**In plain words:** Tells you the chemical potential of the salt relative to the water.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Relative chemical potential in J/g.

**It fails when:** an input is not a finite number, `sa` is 0 or below, or `p` is below 0; or the result is too large for the number type.

**Method:** It takes the salinity derivative of the Gibbs function.

### dilution_coefficient_t

**In plain words:** Tells you how the chemical potential of the water changes when you add salt.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, more than 0.
- `t`: in-situ temperature in degrees C (ITS-90). This is the temperature that a thermometer in the water reads. Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Dilution coefficient in J/g.

**It fails when:** an input is not a finite number, `sa` is 0 or below, or `p` is below 0; or the result is too large for the number type.

**Method:** It combines the second salinity derivative of the Gibbs function with the salinity.

## Ice and freezing

These functions describe ice and the point where seawater freezes.

### gibbs_ice

**In plain words:** Gives the Gibbs energy of ice, or one of its rates of change. You need it for a property of ice that has no function of its own.

**Inputs:**

- `nt`, `np`: how many times to take the rate of change with respect to temperature and pressure. Whole numbers; `nt + np` is at most 2.
- `t`: ice temperature in degrees C (ITS-90). Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** The Gibbs energy of ice in J/kg, or the chosen rate of change.

**It fails when:** `nt + np` is more than 2; `t` is not a finite number; `p` is not finite or is below 0; or the result is too large for the number type.

**Method:** It evaluates the IAPWS-06 Gibbs polynomial of ice Ih and its derivatives.

### rho_ice

**In plain words:** Tells you the density of ice. You need it to know how much ice floats above the water.

**Inputs:**

- `t`: ice temperature in degrees C (ITS-90). Any finite number.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Density in kg/m^3.

**It fails when:** `t` is not a finite number; `p` is not finite or is below 0; or the result is too large for the number type.

**Method:** It takes 1 divided by the first pressure derivative of the Gibbs function of ice.

### t_freezing

**In plain words:** Tells you the temperature at which seawater starts to freeze. You need it to know if sea water is near ice.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Freezing temperature in degrees C.

**It fails when:** `sa` or `p` is not a finite number or is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It finds the temperature at which the water and the ice have the same chemical potential, with a Newton search.

### ct_freezing

**In plain words:** Tells you the freezing point of seawater as a Conservative Temperature.

**Inputs:**

- `sa`: Absolute Salinity in g/kg (grams of salt per kilogram of water). Any finite number, 0 or more.
- `p`: sea pressure in dbar. It is the water pressure above the air pressure; 10 dbar is about 10 m of depth. Any finite number, 0 or more.

**Result:** Freezing Conservative Temperature in degrees C.

**It fails when:** `sa` or `p` is not a finite number or is below 0; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It finds the freezing temperature, then converts it to Conservative Temperature.

### t_freezing_air

**Bindings:** Rust (f64 and f32); C, Java and Python (ctypes and pyo3) now provide both precisions. Other language bindings are pending.

**In plain words:** Tells you the freezing point of seawater that holds dissolved air. Plain call: `t_freezing_air(sa, p, 1.0)` for fully air-saturated water. With fraction 0 you get `t_freezing`.

**Inputs:**

- `sa`: Absolute Salinity in g/kg. Finite, 0 or more.
- `p`: sea pressure in dbar. Finite, 0 or more.
- `saturation_fraction`: air saturation from 0 (air-free) to 1 (saturated).

**Result:** Freezing temperature in degrees C.

**It fails when:** an input is not finite, `sa` or `p` is below 0, or `saturation_fraction` is outside 0 to 1.

**Method:** It subtracts a lowering from `t_freezing`. The lowering is a straight line in `sa` through 2.4 mK (pure water) and 1.9 mK (`sa` = 35.16504 g/kg), the two values stated in TEOS-10 manual section 3.33, times the fraction. It has no pressure term and is an approximation.

### ct_freezing_air

**Bindings:** Rust (f64 and f32); C, Java and Python (ctypes and pyo3) now provide both precisions. Other language bindings are pending.

**In plain words:** The same freezing point as a Conservative Temperature. Plain call: `ct_freezing_air(sa, p, 1.0)`.

**Inputs:** as `t_freezing_air`.

**Result:** Freezing Conservative Temperature in degrees C.

**It fails when:** as `t_freezing_air`.

**Method:** It converts the result of `t_freezing_air` to Conservative Temperature.

## Stability

Stability tells if the water layers stay in place or mix. Water is stable when the heavy water is below the light water.

### n_squared

**In plain words:** Tells you how stable the layering of the water is between two measurements. A positive number means stable layers.

**Inputs:**

- `sa1`, `sa2`: Absolute Salinity in g/kg at the upper and the lower point. Finite numbers, more than 0.
- `ct1`, `ct2`: Conservative Temperature in degrees C at the two points. Finite numbers.
- `p1`, `p2`: sea pressure in dbar at the two points. `p1` is 0 or more, and `p2` is more than `p1`.
- `grav`: gravity in m/s^2. A finite number, more than 0.

**Result:** The squared buoyancy frequency in 1/s^2.

**It fails when:** an input is not a finite number, `sa1` or `sa2` is 0 or below, `p1` is below 0, `p2` is not more than `p1`, or `grav` is 0 or below; the internal search for a temperature does not settle; or the result is too large for the number type.

**Method:** It averages `alpha`, `beta` and density at the midpoint and multiplies by the changes of salinity and temperature.

### n_squared_profile

**In plain words:** Gives the stability for a whole column of measurements in one call. You need it for a full profile from a ship or a float.

**Inputs:**

- `sa`, `ct`, `p`: lists with the same length, at least 2, in the units of `n_squared`.
- `grav`: gravity in m/s^2. A finite number, more than 0.
- `n2`, `p_mid`: output lists. Each one has one place less than `sa`.

**Result:** Nothing. It writes the stability of each pair into `n2` and the middle pressure into `p_mid`.

**It fails when:** a list is too short or the lists have different lengths; or one pair fails like `n_squared`. The pairs before the failure stay written.

**Method:** It calls `n_squared` for each pair of neighbouring points.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
