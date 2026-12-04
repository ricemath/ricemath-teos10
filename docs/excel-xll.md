# Excel XLL

## Status

The XLL supports **64-bit Excel for Windows only**. It is not signed and is not
published. Under owner decision D55, it is never code-signed. Installation is
an owner action. No signing step or certificate placeholder is part of the build.

## Which route

The Office.js add-in in `excel/`, where available, serves Excel on the web,
Mac and Windows. It needs its web assets to be hosted. The XLL serves Windows
desktop Excel without a web server and is intended to be faster on large sheets
by calling the native library directly; this is not a measured speed guarantee.
Both routes use the same names, `TEOS10.<ID>`. Load only one route at a time.

## Functions

All 73 registered UDFs are listed below. Inputs and computation use binary64
(`double`). Excel names are case-insensitive. Arguments appear in call order;
the C function column names the underlying call, without its output and detail
pointers. The exported XLL entry point is `xll_` plus the C name without
`rm_teos10_`. See [the C library guide](c-api.md) for its calling conventions.

`sa` is Absolute Salinity, `sr` Reference Salinity, `sp` Practical Salinity,
and `delta_sa` the caller-supplied salinity anomaly (there is no atlas).
`t` is in-situ temperature, `ct` Conservative Temperature, `pt` surface potential
temperature, and `t_ih` ice temperature, all in °C (ITS-90). Sea pressure in dbar
is absolute pressure minus 10.1325 dbar. Pressure derivatives are per Pa.
Profile `sa,ct,p` arguments are numeric ranges of equal size, at least two cells,
read in row order; pressures must increase. `grav` must be positive.
`w_ih` is the ice mass fraction. `z` is height, positive upward.

Derivative orders are integers: 0 means no derivative, 1 first derivative,
2 second derivative; their sum must be at most 2. There are no other enum
arguments in the worksheet UDFs. The C status enum numbers are 0 success,
1 invalid input, 2 no value, 3 no convergence, 4 null pointer, 5 panic,
6 unknown error; Excel displays the mapped errors below, not those numbers.

| Excel name | Arguments with units | C function | Result / meaning |
|---|---|---|---|
| `TEOS10.GIBBS` | ns (order), nt (order), np (order), sa (g/kg), t (°C), p (dbar) | `rm_teos10_gibbs` | Specific Gibbs energy of seawater or its derivative. J/kg / ((g/kg)^ns K^nt Pa^np). |
| `TEOS10.CHEM_POTENTIAL_WATER_T` | sa (g/kg), t (°C), p (dbar) | `rm_teos10_chem_potential_water_t` | Chemical potential of water in seawater. J/g. |
| `TEOS10.CHEM_POTENTIAL_RELATIVE_T` | sa (g/kg), t (°C), p (dbar) | `rm_teos10_chem_potential_relative_t` | Relative chemical potential of seawater. J/g. |
| `TEOS10.DILUTION_COEFFICIENT_T` | sa (g/kg), t (°C), p (dbar) | `rm_teos10_dilution_coefficient_t` | Dilution coefficient of seawater. J/g. |
| `TEOS10.RHO_T` | sa (g/kg), t (°C), p (dbar) | `rm_teos10_rho_t` | In-situ density from Absolute Salinity, temperature and sea pressure. kg/m3. |
| `TEOS10.SPECVOL_T` | sa (g/kg), t (°C), p (dbar) | `rm_teos10_specvol_t` | In-situ specific volume from Absolute Salinity, temperature and sea pressure. m3/kg. |
| `TEOS10.ALPHA_WRT_T` | sa (g/kg), t (°C), p (dbar) | `rm_teos10_alpha_wrt_t` | Thermal expansion coefficient with respect to in-situ temperature. 1/K. |
| `TEOS10.BETA_CONST_T` | sa (g/kg), t (°C), p (dbar) | `rm_teos10_beta_const_t` | Haline contraction coefficient at constant in-situ temperature. kg/g. |
| `TEOS10.KAPPA_T` | sa (g/kg), t (°C), p (dbar) | `rm_teos10_kappa_t` | Isentropic compressibility from in-situ temperature. 1/Pa. |
| `TEOS10.KAPPA_CONST_T` | sa (g/kg), t (°C), p (dbar) | `rm_teos10_kappa_const_t` | Isothermal compressibility from in-situ temperature. 1/Pa. |
| `TEOS10.SOUND_SPEED_T` | sa (g/kg), t (°C), p (dbar) | `rm_teos10_sound_speed_t` | Sound speed from in-situ temperature. m/s. |
| `TEOS10.ENTROPY_T` | sa (g/kg), t (°C), p (dbar) | `rm_teos10_entropy_t` | Specific entropy from in-situ temperature. J/(kg K). |
| `TEOS10.ENTHALPY_T` | sa (g/kg), t (°C), p (dbar) | `rm_teos10_enthalpy_t` | Specific enthalpy from in-situ temperature. J/kg. |
| `TEOS10.INTERNAL_ENERGY_T` | sa (g/kg), t (°C), p (dbar) | `rm_teos10_internal_energy_t` | Specific internal energy from in-situ temperature. J/kg. |
| `TEOS10.CP_T` | sa (g/kg), t (°C), p (dbar) | `rm_teos10_cp_t` | Isobaric heat capacity from in-situ temperature. J/(kg K). |
| `TEOS10.GIBBS_ICE` | nt (order), np (order), t (°C), p (dbar) | `rm_teos10_gibbs_ice` | Specific Gibbs energy of ice Ih or its derivative. J/kg / (K^nt Pa^np). |
| `TEOS10.RHO_ICE` | t (°C), p (dbar) | `rm_teos10_rho_ice` | Density of ice Ih. kg/m3. |
| `TEOS10.PT_FROM_T` | sa (g/kg), t (°C), p (dbar), p_ref (dbar) | `rm_teos10_pt_from_t` | Potential temperature at a reference sea pressure. degrees C. |
| `TEOS10.PT0_FROM_T` | sa (g/kg), t (°C), p (dbar) | `rm_teos10_pt0_from_t` | Potential temperature at sea pressure 0. degrees C. |
| `TEOS10.SR_FROM_SP` | sp (dimensionless) | `rm_teos10_sr_from_sp` | Reference Salinity from Practical Salinity. g/kg. |
| `TEOS10.SP_FROM_SR` | sr (g/kg) | `rm_teos10_sp_from_sr` | Practical Salinity from Reference Salinity. dimensionless. |
| `TEOS10.SA_FROM_SP` | sp (dimensionless), delta_sa (g/kg) | `rm_teos10_sa_from_sp` | Absolute Salinity from Practical Salinity and a salinity anomaly. g/kg. |
| `TEOS10.SP_FROM_SA` | sa (g/kg), delta_sa (g/kg) | `rm_teos10_sp_from_sa` | Practical Salinity from Absolute Salinity and a salinity anomaly. dimensionless. |
| `TEOS10.ENTROPY_FROM_PT` | sa (g/kg), pt (°C) | `rm_teos10_entropy_from_pt` | Specific entropy from potential temperature. J/(kg K). |
| `TEOS10.PT_FROM_ENTROPY` | sa (g/kg), entropy (J/(kg K)) | `rm_teos10_pt_from_entropy` | Potential temperature from specific entropy. degrees C. |
| `TEOS10.ENTROPY_FROM_CT` | sa (g/kg), ct (°C) | `rm_teos10_entropy_from_ct` | Specific entropy from Conservative Temperature. J/(kg K). |
| `TEOS10.CT_FROM_ENTROPY` | sa (g/kg), entropy (J/(kg K)) | `rm_teos10_ct_from_entropy` | Conservative Temperature from specific entropy. degrees C. |
| `TEOS10.POT_ENTHALPY_FROM_PT` | sa (g/kg), pt (°C) | `rm_teos10_pot_enthalpy_from_pt` | Potential enthalpy from potential temperature. J/kg. |
| `TEOS10.CT_FROM_PT` | sa (g/kg), pt (°C) | `rm_teos10_ct_from_pt` | Conservative Temperature from potential temperature. degrees C. |
| `TEOS10.PT_FROM_CT` | sa (g/kg), ct (°C) | `rm_teos10_pt_from_ct` | Potential temperature from Conservative Temperature. degrees C. |
| `TEOS10.CT_FROM_T` | sa (g/kg), t (°C), p (dbar) | `rm_teos10_ct_from_t` | Conservative Temperature from in-situ temperature. degrees C. |
| `TEOS10.T_FROM_CT` | sa (g/kg), ct (°C), p (dbar) | `rm_teos10_t_from_ct` | In-situ temperature from Conservative Temperature. degrees C. |
| `TEOS10.CT_FIRST_DERIVATIVES` | sa (g/kg), pt (°C) | `rm_teos10_ct_first_derivatives` | Conservative Temperature derivatives CT_SA and CT_pt. per g/kg and per K. |
| `TEOS10.CT_FIRST_DERIVATIVES_WRT_T` | sa (g/kg), t (°C), p (dbar) | `rm_teos10_ct_first_derivatives_wrt_t` | Conservative Temperature derivatives CT_SA, CT_t and CT_p. per g/kg, per K and per Pa. |
| `TEOS10.PT_FIRST_DERIVATIVES` | sa (g/kg), ct (°C) | `rm_teos10_pt_first_derivatives` | Potential temperature derivatives pt_SA and pt_CT. per g/kg and per K. |
| `TEOS10.CT_FROM_ENTHALPY` | sa (g/kg), h (J/kg), p (dbar) | `rm_teos10_ct_from_enthalpy` | Conservative Temperature from specific enthalpy. degrees C. |
| `TEOS10.RHO` | sa (g/kg), ct (°C), p (dbar) | `rm_teos10_rho` | In-situ density from Conservative Temperature. kg/m3. |
| `TEOS10.SPECVOL` | sa (g/kg), ct (°C), p (dbar) | `rm_teos10_specvol` | Specific volume from Conservative Temperature. m3/kg. |
| `TEOS10.ALPHA` | sa (g/kg), ct (°C), p (dbar) | `rm_teos10_alpha` | Thermal expansion coefficient with respect to Conservative Temperature. 1/K. |
| `TEOS10.BETA` | sa (g/kg), ct (°C), p (dbar) | `rm_teos10_beta` | Haline contraction at fixed CT. kg/g. |
| `TEOS10.SOUND_SPEED` | sa (g/kg), ct (°C), p (dbar) | `rm_teos10_sound_speed` | Sound speed from CT. m/s. |
| `TEOS10.SIGMA0` | sa (g/kg), ct (°C) | `rm_teos10_sigma0` | Potential density anomaly at 0 dbar. kg/m3. |
| `TEOS10.SIGMA1` | sa (g/kg), ct (°C) | `rm_teos10_sigma1` | Potential density anomaly at 1000 dbar. kg/m3. |
| `TEOS10.SIGMA2` | sa (g/kg), ct (°C) | `rm_teos10_sigma2` | Potential density anomaly at 2000 dbar. kg/m3. |
| `TEOS10.SIGMA3` | sa (g/kg), ct (°C) | `rm_teos10_sigma3` | Potential density anomaly at 3000 dbar. kg/m3. |
| `TEOS10.SIGMA4` | sa (g/kg), ct (°C) | `rm_teos10_sigma4` | Potential density anomaly at 4000 dbar. kg/m3. |
| `TEOS10.ENTHALPY` | sa (g/kg), ct (°C), p (dbar) | `rm_teos10_enthalpy` | Specific enthalpy. J/kg. |
| `TEOS10.INTERNAL_ENERGY` | sa (g/kg), ct (°C), p (dbar) | `rm_teos10_internal_energy` | Specific internal energy. J/kg. |
| `TEOS10.KAPPA` | sa (g/kg), ct (°C), p (dbar) | `rm_teos10_kappa` | Isentropic compressibility. 1/Pa. |
| `TEOS10.ALPHA_ON_BETA` | sa (g/kg), ct (°C), p (dbar) | `rm_teos10_alpha_on_beta` | Expansion to contraction ratio. g/(kg K). |
| `TEOS10.SPECVOL_ANOM_STANDARD` | sa (g/kg), ct (°C), p (dbar) | `rm_teos10_specvol_anom_standard` | Standard specific volume anomaly. m3/kg. |
| `TEOS10.DYNAMIC_ENTHALPY` | sa (g/kg), ct (°C), p (dbar) | `rm_teos10_dynamic_enthalpy` | Dynamic enthalpy. J/kg. |
| `TEOS10.SA_FROM_RHO` | rho (kg/m³), ct (°C), p (dbar) | `rm_teos10_sa_from_rho` | Absolute Salinity from density. g/kg. |
| `TEOS10.CT_MAXDENSITY` | sa (g/kg), p (dbar) | `rm_teos10_ct_maxdensity` | CT of maximum density. degrees C. |
| `TEOS10.T_FREEZING` | sa (g/kg), p (dbar) | `rm_teos10_t_freezing` | Air-free freezing temperature. degrees C. |
| `TEOS10.CT_FREEZING` | sa (g/kg), p (dbar) | `rm_teos10_ct_freezing` | Air-free freezing CT. degrees C. |
| `TEOS10.T_FREEZING_DSA` | sa (g/kg), p (dbar) | `rm_teos10_t_freezing_dsa` | Freezing temperature salinity derivative. K/(g/kg). |
| `TEOS10.T_FREEZING_DP` | sa (g/kg), p (dbar) | `rm_teos10_t_freezing_dp` | Freezing temperature pressure derivative. K/Pa. |
| `TEOS10.LATENTHEAT_MELTING` | sa (g/kg), p (dbar) | `rm_teos10_latentheat_melting` | Latent heat of melting. J/kg. |
| `TEOS10.SA_FREEZING_FROM_T` | t (°C), p (dbar) | `rm_teos10_sa_freezing_from_t` | Freezing Absolute Salinity from temperature. g/kg. |
| `TEOS10.MELTING_ICE_SA_CT_RATIO` | sa (g/kg), ct (°C), p (dbar), t_ih (°C) | `rm_teos10_melting_ice_sa_ct_ratio` | Melting ice salinity to CT ratio. g/(kg K). |
| `TEOS10.MELTING_ICE_EQUILIBRIUM_SA_CT_RATIO` | sa (g/kg), p (dbar) | `rm_teos10_melting_ice_equilibrium_sa_ct_ratio` | Equilibrium melting salinity to CT ratio. g/(kg K). |
| `TEOS10.MELTING_ICE_INTO_SEAWATER` | sa (g/kg), ct (°C), p (dbar), w_ih (mass fraction), t_ih (°C) | `rm_teos10_melting_ice_into_seawater` | Final salinity and CT after ice melts. g/kg, degrees C. |
| `TEOS10.CT_FREEZING_FIRST_DERIVATIVES` | sa (g/kg), p (dbar) | `rm_teos10_ct_freezing_first_derivatives` | Freezing CT salinity and pressure derivatives. K/(g/kg), K/Pa. |
| `TEOS10.SA_FREEZING_FROM_CT` | ct (°C), p (dbar) | `rm_teos10_sa_freezing_from_ct` | Freezing Absolute Salinity from CT. g/kg. |
| `TEOS10.PRESSURE_FREEZING_CT` | sa (g/kg), ct (°C) | `rm_teos10_pressure_freezing_ct` | Freezing sea pressure from CT. dbar. |
| `TEOS10.POT_ENTHALPY_ICE_FREEZING` | sa (g/kg), p (dbar) | `rm_teos10_pot_enthalpy_ice_freezing` | Potential enthalpy of ice at freezing. J/kg. |
| `TEOS10.N_SQUARED` | sa1 (g/kg), ct1 (°C), p1 (dbar), sa2 (g/kg), ct2 (°C), p2 (dbar), grav (m/s²) | `rm_teos10_n_squared` | Buoyancy frequency squared. 1/s2. |
| `TEOS10.N_SQUARED_PROFILE` | sa (g/kg), ct (°C), p (dbar), grav (m/s²) | `rm_teos10_n_squared_profile` | Profile buoyancy frequency and midpoint pressure. 1/s2, dbar. |
| `TEOS10.TURNER_ANGLE` | sa1 (g/kg), ct1 (°C), p1 (dbar), sa2 (g/kg), ct2 (°C), p2 (dbar) | `rm_teos10_turner_angle` | Turner angle. degrees. |
| `TEOS10.STABILITY_RATIO` | sa1 (g/kg), ct1 (°C), p1 (dbar), sa2 (g/kg), ct2 (°C), p2 (dbar) | `rm_teos10_stability_ratio` | Stability ratio. dimensionless. |
| `TEOS10.TURNER_PROFILE` | sa (g/kg), ct (°C), p (dbar) | `rm_teos10_turner_profile` | Profile Turner angle, stability ratio and midpoint pressure. degrees, dimensionless, dbar. |
| `TEOS10.GRAV` | lat (degrees north), z (m, positive upward) | `rm_teos10_grav` | Gravity from latitude and height. m/s2. |
