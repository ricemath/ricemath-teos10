# Guide index: TEOS-10 seawater how-to pages

Find the page for a seawater quantity computed by `ricemath-teos10`. Each page has a runnable example, inputs with
units and ranges, errors and accuracy. The [README](../../README.md) lists every function signature.

## Pages

- [Compute seawater density and sound speed from temperature](seawater-density-and-sound-speed.md): density, specific volume, expansion, contraction, compressibility and sound speed.
- [Convert potential and Conservative Temperature](potential-and-conservative-temperature.md): potential temperature, Conservative Temperature, potential enthalpy and the inverse conversions.
- [Convert Practical, Reference and Absolute Salinity](practical-reference-and-absolute-salinity.md): salinity conversions with a caller-supplied anomaly.
- [Compute seawater entropy, enthalpy and heat capacity](seawater-entropy-enthalpy-and-heat-capacity.md): entropy, enthalpy, internal energy and cp.
- [Compute Gibbs derivatives and chemical potentials](seawater-gibbs-derivatives-and-chemical-potentials.md): Gibbs energy derivatives, chemical potentials and the dilution coefficient.
- [Compute ice density and seawater freezing temperature](ice-density-and-seawater-freezing-temperature.md): ice Ih density and the freezing point of air-free seawater.
- [Compute buoyancy frequency from a water-column profile](buoyancy-frequency-from-water-column-profile.md): N² between two bottles or along a profile.
- [Bulk data: one call for a whole column](bulk-data.md): call a function for all rows of a column in Rust, C and Python.
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): give a std_dev with each input and get a std_dev with the result. Plain calls do not change.

## Which function do I need?

| Question or synonym | Page | Functions |
|---|---|---|
| Seawater density, rho, in-situ density | [density and sound speed](seawater-density-and-sound-speed.md) | `rho_t`, `rho` |
| Speed of sound in seawater | [density and sound speed](seawater-density-and-sound-speed.md) | `sound_speed_t`, `sound_speed` |
| Thermal expansion, haline contraction, compressibility | [density and sound speed](seawater-density-and-sound-speed.md) | `alpha`, `beta`, `kappa_t` |
| Potential density anomaly, sigma0 | [density and sound speed](seawater-density-and-sound-speed.md) | `sigma0` |
| Potential temperature, theta | [temperature conversion](potential-and-conservative-temperature.md) | `pt0_from_t`, `pt_from_t` |
| Conservative Temperature, CT, potential enthalpy | [temperature conversion](potential-and-conservative-temperature.md) | `ct_from_t`, `t_from_ct`, `pot_enthalpy_from_pt` |
| Practical Salinity, PSS-78, Reference Salinity, Absolute Salinity | [salinity conversion](practical-reference-and-absolute-salinity.md) | `sa_from_sp`, `sp_from_sa`, `sr_from_sp`, `sp_from_sr` |
| Specific heat, heat capacity, cp | [entropy, enthalpy and heat capacity](seawater-entropy-enthalpy-and-heat-capacity.md) | `cp_t` |
| Entropy, enthalpy, internal energy | [entropy, enthalpy and heat capacity](seawater-entropy-enthalpy-and-heat-capacity.md) | `entropy_t`, `enthalpy_t`, `internal_energy_t` |
| Gibbs energy, Gibbs function derivative | [Gibbs derivatives](seawater-gibbs-derivatives-and-chemical-potentials.md) | `gibbs` |
| Chemical potential, water activity, dilution coefficient | [Gibbs derivatives](seawater-gibbs-derivatives-and-chemical-potentials.md) | `chem_potential_water_t`, `chem_potential_relative_t`, `dilution_coefficient_t` |
| Freezing point of seawater | [ice and freezing](ice-density-and-seawater-freezing-temperature.md) | `t_freezing`, `ct_freezing` |
| Ice density, ice Ih, IAPWS-06 | [ice and freezing](ice-density-and-seawater-freezing-temperature.md) | `rho_ice`, `gibbs_ice` |
| Buoyancy frequency, Brunt-Väisälä, stratification, N² | [buoyancy frequency](buoyancy-frequency-from-water-column-profile.md) | `n_squared`, `n_squared_profile` |

## Pages still to write

None. Every task group in the README has a page.
