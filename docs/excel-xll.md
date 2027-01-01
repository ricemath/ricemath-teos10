# Excel XLL

The XLL supports **64-bit Excel for Windows only**.

## Install

The add-in is not published. It is never code-signed. Install and unblock it by hand on your computer.

1. Obtain the built `ricemath_teos10.xll` and copy it to a trusted folder you
   control. Keep it there after Excel registers it.
2. The add-in is never signed. For a downloaded file, right-click the
   copied XLL in Windows Explorer, select **Properties**, tick **Unblock** if
   present, and select **Apply**, then **OK**. Do this before adding it to Excel.
3. In 64-bit Excel for Windows, select **File > Options > Add-ins**. In
   **Manage**, choose **Excel Add-ins**, then **Go > Browse**. Select the XLL,
   check its entry, and select **OK**.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. Verify its
   origin before allowing it. Organization policy can prevent loading it;
   consult your administrator instead of disabling security globally.
5. Try the formulas in the example below. Disable the Office.js TEOS10 add-in
   first if it is loaded, since the names overlap.

Do these steps by hand on your computer. The add-in supports
neither 32-bit Excel, Excel for Mac, nor Excel on the web.

## Which route

The Office.js add-in in `excel/`, where available, serves Excel on the web,
Mac and Windows. It needs its web assets to be hosted. The XLL serves Windows
desktop Excel without a web server and is intended to be faster on large sheets
by calling the native library directly; this is not a measured speed guarantee.
Both routes use the same names, `TEOS10.<ID>`. Load only one route at a time.

## Functions

All 184 registered UDFs are listed below. Inputs and computation use binary64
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
2 second derivative; their sum must be at most 2. Metadata function IDs use
the C bulk catalogue. The C status enum numbers are 0 success,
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
| `TEOS10.ADIABATIC_LAPSE_RATE_ICE` | t (°C), p (dbar) | `rm_teos10_adiabatic_lapse_rate_ice` | Adiabatic lapse rate of ice Ih. K/Pa. |
| `TEOS10.ALPHA_WRT_T_ICE` | t (°C), p (dbar) | `rm_teos10_alpha_wrt_t_ice` | Thermal expansion coefficient of ice Ih. 1/K. |
| `TEOS10.CHEM_POTENTIAL_WATER_ICE` | t (°C), p (dbar) | `rm_teos10_chem_potential_water_ice` | Chemical potential of water in ice Ih. J/kg. |
| `TEOS10.CP_ICE` | t (°C), p (dbar) | `rm_teos10_cp_ice` | Isobaric heat capacity of ice Ih. J/(kg K). |
| `TEOS10.ENTROPY_ICE` | t (°C), p (dbar) | `rm_teos10_entropy_ice` | Specific entropy of ice Ih. J/(kg K). |
| `TEOS10.HELMHOLTZ_ENERGY_ICE` | t (°C), p (dbar) | `rm_teos10_helmholtz_energy_ice` | Helmholtz energy of ice Ih. J/kg. |
| `TEOS10.INTERNAL_ENERGY_ICE` | t (°C), p (dbar) | `rm_teos10_internal_energy_ice` | Specific internal energy of ice Ih. J/kg. |
| `TEOS10.KAPPA_ICE` | t (°C), p (dbar) | `rm_teos10_kappa_ice` | Isentropic compressibility of ice Ih. 1/Pa. |
| `TEOS10.KAPPA_T_ICE` | t (°C), p (dbar) | `rm_teos10_kappa_t_ice` | Isothermal compressibility of ice Ih. 1/Pa. |
| `TEOS10.PRESSURE_COEFFICIENT_ICE` | t (°C), p (dbar) | `rm_teos10_pressure_coefficient_ice` | Pressure coefficient of ice Ih. Pa/K. |
| `TEOS10.PT0_FROM_T_ICE` | t (°C), p (dbar) | `rm_teos10_pt0_from_t_ice` | Potential temperature of ice Ih at sea pressure 0. degrees C. |
| `TEOS10.SOUND_SPEED_ICE` | t (°C), p (dbar) | `rm_teos10_sound_speed_ice` | Sound speed in ice Ih. m/s. |
| `TEOS10.SPECVOL_ICE` | t (°C), p (dbar) | `rm_teos10_specvol_ice` | Specific volume of ice Ih. m3/kg. |
| `TEOS10.ENTHALPY_ICE` | t (°C), p (dbar) | `rm_teos10_enthalpy_ice` | Specific enthalpy of ice Ih. J/kg. |
| `TEOS10.PT_FROM_T_ICE` | t (°C), p (dbar), p_ref (dbar) | `rm_teos10_pt_from_t_ice` | Potential temperature of ice Ih at a reference sea pressure. degrees C. |
| `TEOS10.T_FROM_PT0_ICE` | pt0 (°C), p (dbar) | `rm_teos10_t_from_pt0_ice` | In-situ temperature of ice Ih from potential temperature at sea pressure 0. degrees C. |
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
| `TEOS10.T_FREEZING_AIR` | sa (g/kg), p (dbar), saturation_fraction (0 to 1) | `rm_teos10_t_freezing_air` | Air-saturated freezing temperature. degrees C. |
| `TEOS10.CT_FREEZING_AIR` | sa (g/kg), p (dbar), saturation_fraction (0 to 1) | `rm_teos10_ct_freezing_air` | Air-saturated freezing CT. degrees C. |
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
| `TEOS10.CORIOLIS` | lat (degrees north) | `rm_teos10_coriolis` | Coriolis parameter. 1/s. |
| `TEOS10.GEOSTROPHIC_VELOCITY` | strf_a (m²/s²), strf_b (m²/s²), distance (m), lat (degrees north) | `rm_teos10_geostrophic_velocity` | Geostrophic velocity between two stations. m/s. |
| `TEOS10.FRAZIL_RATIOS_ADIABATIC` | sa (g/kg), p (dbar), w_ih (unitless) | `rm_teos10_frazil_ratios_adiabatic` | Frazil ratios of adiabatic change. (g/kg)/K, (g/kg)/Pa, K/Pa. |
| `TEOS10.FRAZIL_PROPERTIES` | sa_bulk (g/kg), h_bulk (J/kg), p (dbar) | `rm_teos10_frazil_properties` | Seawater and frazil ice from bulk enthalpy. g/kg, degC, mass fraction. |
| `TEOS10.FRAZIL_PROPERTIES_POTENTIAL` | sa_bulk (g/kg), h_pot_bulk (J/kg), p (dbar) | `rm_teos10_frazil_properties_potential` | Seawater and frazil ice from bulk potential enthalpy. g/kg, degC, mass fraction. |
| `TEOS10.GEO_STRF_DYN_HEIGHT_TRAPZ` | sa (g/kg), ct (°C), p (dbar), p_ref (dbar) | `rm_teos10_geo_strf_dyn_height_trapz` | Dynamic height anomaly of a profile. m2/s2. |
| `TEOS10.GEO_STRF_MONTGOMERY_TRAPZ` | sa (g/kg), ct (°C), p (dbar), p_ref (dbar) | `rm_teos10_geo_strf_montgomery_trapz` | Montgomery streamfunction of a profile. m2/s2. |
| `TEOS10.ALPHA_U` | sa, sa_sd, ct, ct_sd, p, p_sd | `rm_teos10_alpha_u` | Uncertain form of `TEOS10.ALPHA`. Gives one row: value, std_dev, note. |
| `TEOS10.ALPHA_ON_BETA_U` | sa, sa_sd, ct, ct_sd, p, p_sd | `rm_teos10_alpha_on_beta_u` | Uncertain form of `TEOS10.ALPHA_ON_BETA`. Gives one row: value, std_dev, note. |
| `TEOS10.ALPHA_WRT_T_U` | sa, sa_sd, t, t_sd, p, p_sd | `rm_teos10_alpha_wrt_t_u` | Uncertain form of `TEOS10.ALPHA_WRT_T`. Gives one row: value, std_dev, note. |
| `TEOS10.BETA_U` | sa, sa_sd, ct, ct_sd, p, p_sd | `rm_teos10_beta_u` | Uncertain form of `TEOS10.BETA`. Gives one row: value, std_dev, note. |
| `TEOS10.BETA_CONST_T_U` | sa, sa_sd, t, t_sd, p, p_sd | `rm_teos10_beta_const_t_u` | Uncertain form of `TEOS10.BETA_CONST_T`. Gives one row: value, std_dev, note. |
| `TEOS10.CHEM_POTENTIAL_RELATIVE_T_U` | sa, sa_sd, t, t_sd, p, p_sd | `rm_teos10_chem_potential_relative_t_u` | Uncertain form of `TEOS10.CHEM_POTENTIAL_RELATIVE_T`. Gives one row: value, std_dev, note. |
| `TEOS10.CHEM_POTENTIAL_WATER_T_U` | sa, sa_sd, t, t_sd, p, p_sd | `rm_teos10_chem_potential_water_t_u` | Uncertain form of `TEOS10.CHEM_POTENTIAL_WATER_T`. Gives one row: value, std_dev, note. |
| `TEOS10.CP_T_U` | sa, sa_sd, t, t_sd, p, p_sd | `rm_teos10_cp_t_u` | Uncertain form of `TEOS10.CP_T`. Gives one row: value, std_dev, note. |
| `TEOS10.CT_FREEZING_U` | sa, sa_sd, p, p_sd | `rm_teos10_ct_freezing_u` | Uncertain form of `TEOS10.CT_FREEZING`. Gives one row: value, std_dev, note. |
| `TEOS10.CT_FREEZING_AIR_U` | sa, sa_sd, p, p_sd, saturation_fraction, saturation_fraction_sd | `rm_teos10_ct_freezing_air_u` | Uncertain form of `TEOS10.CT_FREEZING_AIR`. Gives one row: value, std_dev, note. |
| `TEOS10.CT_FREEZING_FIRST_DERIVATIVES_U` | sa, sa_sd, p, p_sd | `rm_teos10_ct_freezing_first_derivatives_u` | Uncertain form of `TEOS10.CT_FREEZING_FIRST_DERIVATIVES`. Gives 2 rows (one for each output): value, std_dev, note. |
| `TEOS10.CT_FROM_PT_U` | sa, sa_sd, pt, pt_sd | `rm_teos10_ct_from_pt_u` | Uncertain form of `TEOS10.CT_FROM_PT`. Gives one row: value, std_dev, note. |
| `TEOS10.CT_FROM_T_U` | sa, sa_sd, t, t_sd, p, p_sd | `rm_teos10_ct_from_t_u` | Uncertain form of `TEOS10.CT_FROM_T`. Gives one row: value, std_dev, note. |
| `TEOS10.CT_MAXDENSITY_U` | sa, sa_sd, p, p_sd | `rm_teos10_ct_maxdensity_u` | Uncertain form of `TEOS10.CT_MAXDENSITY`. Gives one row: value, std_dev, note. |
| `TEOS10.DILUTION_COEFFICIENT_T_U` | sa, sa_sd, t, t_sd, p, p_sd | `rm_teos10_dilution_coefficient_t_u` | Uncertain form of `TEOS10.DILUTION_COEFFICIENT_T`. Gives one row: value, std_dev, note. |
| `TEOS10.DYNAMIC_ENTHALPY_U` | sa, sa_sd, ct, ct_sd, p, p_sd | `rm_teos10_dynamic_enthalpy_u` | Uncertain form of `TEOS10.DYNAMIC_ENTHALPY`. Gives one row: value, std_dev, note. |
| `TEOS10.ENTHALPY_U` | sa, sa_sd, ct, ct_sd, p, p_sd | `rm_teos10_enthalpy_u` | Uncertain form of `TEOS10.ENTHALPY`. Gives one row: value, std_dev, note. |
| `TEOS10.ENTHALPY_ICE_U` | t, t_sd, p, p_sd | `rm_teos10_enthalpy_ice_u` | Uncertain form of `TEOS10.ENTHALPY_ICE`. Gives one row: value, std_dev, note. |
| `TEOS10.ENTHALPY_T_U` | sa, sa_sd, t, t_sd, p, p_sd | `rm_teos10_enthalpy_t_u` | Uncertain form of `TEOS10.ENTHALPY_T`. Gives one row: value, std_dev, note. |
| `TEOS10.ENTROPY_T_U` | sa, sa_sd, t, t_sd, p, p_sd | `rm_teos10_entropy_t_u` | Uncertain form of `TEOS10.ENTROPY_T`. Gives one row: value, std_dev, note. |
| `TEOS10.FRAZIL_PROPERTIES_U` | sa_bulk, sa_bulk_sd, h_bulk, h_bulk_sd, p, p_sd | `rm_teos10_frazil_properties_u` | Uncertain form of `TEOS10.FRAZIL_PROPERTIES`. Gives 3 rows (one for each output): value, std_dev, note. |
| `TEOS10.FRAZIL_PROPERTIES_POTENTIAL_U` | sa_bulk, sa_bulk_sd, h_pot_bulk, h_pot_bulk_sd, p, p_sd | `rm_teos10_frazil_properties_potential_u` | Uncertain form of `TEOS10.FRAZIL_PROPERTIES_POTENTIAL`. Gives 3 rows (one for each output): value, std_dev, note. |
| `TEOS10.FRAZIL_RATIOS_ADIABATIC_U` | sa, sa_sd, p, p_sd, w_ih, w_ih_sd | `rm_teos10_frazil_ratios_adiabatic_u` | Uncertain form of `TEOS10.FRAZIL_RATIOS_ADIABATIC`. Gives 3 rows (one for each output): value, std_dev, note. |
| `TEOS10.GIBBS_U` | ns, nt, np, sa, sa_sd, t, t_sd, p, p_sd | `rm_teos10_gibbs_u` | Uncertain form of `TEOS10.GIBBS`. Gives one row: value, std_dev, note. |
| `TEOS10.GIBBS_ICE_U` | nt, np, t, t_sd, p, p_sd | `rm_teos10_gibbs_ice_u` | Uncertain form of `TEOS10.GIBBS_ICE`. Gives one row: value, std_dev, note. |
| `TEOS10.GRAV_U` | lat, lat_sd, z, z_sd | `rm_teos10_grav_u` | Uncertain form of `TEOS10.GRAV`. Gives one row: value, std_dev, note. |
| `TEOS10.INTERNAL_ENERGY_U` | sa, sa_sd, ct, ct_sd, p, p_sd | `rm_teos10_internal_energy_u` | Uncertain form of `TEOS10.INTERNAL_ENERGY`. Gives one row: value, std_dev, note. |
| `TEOS10.INTERNAL_ENERGY_T_U` | sa, sa_sd, t, t_sd, p, p_sd | `rm_teos10_internal_energy_t_u` | Uncertain form of `TEOS10.INTERNAL_ENERGY_T`. Gives one row: value, std_dev, note. |
| `TEOS10.KAPPA_U` | sa, sa_sd, ct, ct_sd, p, p_sd | `rm_teos10_kappa_u` | Uncertain form of `TEOS10.KAPPA`. Gives one row: value, std_dev, note. |
| `TEOS10.KAPPA_CONST_T_U` | sa, sa_sd, t, t_sd, p, p_sd | `rm_teos10_kappa_const_t_u` | Uncertain form of `TEOS10.KAPPA_CONST_T`. Gives one row: value, std_dev, note. |
| `TEOS10.KAPPA_T_U` | sa, sa_sd, t, t_sd, p, p_sd | `rm_teos10_kappa_t_u` | Uncertain form of `TEOS10.KAPPA_T`. Gives one row: value, std_dev, note. |
| `TEOS10.LATENTHEAT_MELTING_U` | sa, sa_sd, p, p_sd | `rm_teos10_latentheat_melting_u` | Uncertain form of `TEOS10.LATENTHEAT_MELTING`. Gives one row: value, std_dev, note. |
| `TEOS10.MELTING_ICE_EQUILIBRIUM_SA_CT_RATIO_U` | sa, sa_sd, p, p_sd | `rm_teos10_melting_ice_equilibrium_sa_ct_ratio_u` | Uncertain form of `TEOS10.MELTING_ICE_EQUILIBRIUM_SA_CT_RATIO`. Gives one row: value, std_dev, note. |
| `TEOS10.MELTING_ICE_INTO_SEAWATER_U` | sa, sa_sd, ct, ct_sd, p, p_sd, w_ih, w_ih_sd, t_ih, t_ih_sd | `rm_teos10_melting_ice_into_seawater_u` | Uncertain form of `TEOS10.MELTING_ICE_INTO_SEAWATER`. Gives 2 rows (one for each output): value, std_dev, note. |
| `TEOS10.MELTING_ICE_SA_CT_RATIO_U` | sa, sa_sd, ct, ct_sd, p, p_sd, t_ih, t_ih_sd | `rm_teos10_melting_ice_sa_ct_ratio_u` | Uncertain form of `TEOS10.MELTING_ICE_SA_CT_RATIO`. Gives one row: value, std_dev, note. |
| `TEOS10.N_SQUARED_U` | sa1, sa1_sd, ct1, ct1_sd, p1, p1_sd, sa2, sa2_sd, ct2, ct2_sd, p2, p2_sd, grav, grav_sd | `rm_teos10_n_squared_u` | Uncertain form of `TEOS10.N_SQUARED`. Gives one row: value, std_dev, note. |
| `TEOS10.POT_ENTHALPY_FROM_PT_U` | sa, sa_sd, pt, pt_sd | `rm_teos10_pot_enthalpy_from_pt_u` | Uncertain form of `TEOS10.POT_ENTHALPY_FROM_PT`. Gives one row: value, std_dev, note. |
| `TEOS10.POT_ENTHALPY_ICE_FREEZING_U` | sa, sa_sd, p, p_sd | `rm_teos10_pot_enthalpy_ice_freezing_u` | Uncertain form of `TEOS10.POT_ENTHALPY_ICE_FREEZING`. Gives one row: value, std_dev, note. |
| `TEOS10.PRESSURE_FREEZING_CT_U` | sa, sa_sd, ct, ct_sd | `rm_teos10_pressure_freezing_ct_u` | Uncertain form of `TEOS10.PRESSURE_FREEZING_CT`. Gives one row: value, std_dev, note. |
| `TEOS10.PT0_FROM_T_U` | sa, sa_sd, t, t_sd, p, p_sd | `rm_teos10_pt0_from_t_u` | Uncertain form of `TEOS10.PT0_FROM_T`. Gives one row: value, std_dev, note. |
| `TEOS10.PT_FROM_CT_U` | sa, sa_sd, ct, ct_sd | `rm_teos10_pt_from_ct_u` | Uncertain form of `TEOS10.PT_FROM_CT`. Gives one row: value, std_dev, note. |
| `TEOS10.PT_FROM_T_U` | sa, sa_sd, t, t_sd, p, p_sd, p_ref, p_ref_sd | `rm_teos10_pt_from_t_u` | Uncertain form of `TEOS10.PT_FROM_T`. Gives one row: value, std_dev, note. |
| `TEOS10.RHO_U` | sa, sa_sd, ct, ct_sd, p, p_sd | `rm_teos10_rho_u` | Uncertain form of `TEOS10.RHO`. Gives one row: value, std_dev, note. |
| `TEOS10.RHO_ICE_U` | t, t_sd, p, p_sd | `rm_teos10_rho_ice_u` | Uncertain form of `TEOS10.RHO_ICE`. Gives one row: value, std_dev, note. |
| `TEOS10.ADIABATIC_LAPSE_RATE_ICE_U` | t, t_sd, p, p_sd | `rm_teos10_adiabatic_lapse_rate_ice_u` | Uncertain form of `TEOS10.ADIABATIC_LAPSE_RATE_ICE`. Gives one row: value, std_dev, note. |
| `TEOS10.ALPHA_WRT_T_ICE_U` | t, t_sd, p, p_sd | `rm_teos10_alpha_wrt_t_ice_u` | Uncertain form of `TEOS10.ALPHA_WRT_T_ICE`. Gives one row: value, std_dev, note. |
| `TEOS10.CHEM_POTENTIAL_WATER_ICE_U` | t, t_sd, p, p_sd | `rm_teos10_chem_potential_water_ice_u` | Uncertain form of `TEOS10.CHEM_POTENTIAL_WATER_ICE`. Gives one row: value, std_dev, note. |
| `TEOS10.CP_ICE_U` | t, t_sd, p, p_sd | `rm_teos10_cp_ice_u` | Uncertain form of `TEOS10.CP_ICE`. Gives one row: value, std_dev, note. |
| `TEOS10.ENTROPY_ICE_U` | t, t_sd, p, p_sd | `rm_teos10_entropy_ice_u` | Uncertain form of `TEOS10.ENTROPY_ICE`. Gives one row: value, std_dev, note. |
| `TEOS10.HELMHOLTZ_ENERGY_ICE_U` | t, t_sd, p, p_sd | `rm_teos10_helmholtz_energy_ice_u` | Uncertain form of `TEOS10.HELMHOLTZ_ENERGY_ICE`. Gives one row: value, std_dev, note. |
| `TEOS10.INTERNAL_ENERGY_ICE_U` | t, t_sd, p, p_sd | `rm_teos10_internal_energy_ice_u` | Uncertain form of `TEOS10.INTERNAL_ENERGY_ICE`. Gives one row: value, std_dev, note. |
| `TEOS10.KAPPA_ICE_U` | t, t_sd, p, p_sd | `rm_teos10_kappa_ice_u` | Uncertain form of `TEOS10.KAPPA_ICE`. Gives one row: value, std_dev, note. |
| `TEOS10.KAPPA_T_ICE_U` | t, t_sd, p, p_sd | `rm_teos10_kappa_t_ice_u` | Uncertain form of `TEOS10.KAPPA_T_ICE`. Gives one row: value, std_dev, note. |
| `TEOS10.PRESSURE_COEFFICIENT_ICE_U` | t, t_sd, p, p_sd | `rm_teos10_pressure_coefficient_ice_u` | Uncertain form of `TEOS10.PRESSURE_COEFFICIENT_ICE`. Gives one row: value, std_dev, note. |
| `TEOS10.PT0_FROM_T_ICE_U` | t, t_sd, p, p_sd | `rm_teos10_pt0_from_t_ice_u` | Uncertain form of `TEOS10.PT0_FROM_T_ICE`. Gives one row: value, std_dev, note. |
| `TEOS10.SOUND_SPEED_ICE_U` | t, t_sd, p, p_sd | `rm_teos10_sound_speed_ice_u` | Uncertain form of `TEOS10.SOUND_SPEED_ICE`. Gives one row: value, std_dev, note. |
| `TEOS10.SPECVOL_ICE_U` | t, t_sd, p, p_sd | `rm_teos10_specvol_ice_u` | Uncertain form of `TEOS10.SPECVOL_ICE`. Gives one row: value, std_dev, note. |
| `TEOS10.PT_FROM_T_ICE_U` | t, t_sd, p, p_sd, p_ref, p_ref_sd | `rm_teos10_pt_from_t_ice_u` | Uncertain form of `TEOS10.PT_FROM_T_ICE`. Gives one row: value, std_dev, note. |
| `TEOS10.T_FROM_PT0_ICE_U` | pt0, pt0_sd, p, p_sd | `rm_teos10_t_from_pt0_ice_u` | Uncertain form of `TEOS10.T_FROM_PT0_ICE`. Gives one row: value, std_dev, note. |
| `TEOS10.RHO_T_U` | sa, sa_sd, t, t_sd, p, p_sd | `rm_teos10_rho_t_u` | Uncertain form of `TEOS10.RHO_T`. Gives one row: value, std_dev, note. |
| `TEOS10.SA_FREEZING_FROM_CT_U` | ct, ct_sd, p, p_sd | `rm_teos10_sa_freezing_from_ct_u` | Uncertain form of `TEOS10.SA_FREEZING_FROM_CT`. Gives one row: value, std_dev, note. |
| `TEOS10.SA_FREEZING_FROM_T_U` | t, t_sd, p, p_sd | `rm_teos10_sa_freezing_from_t_u` | Uncertain form of `TEOS10.SA_FREEZING_FROM_T`. Gives one row: value, std_dev, note. |
| `TEOS10.SA_FROM_RHO_U` | rho, rho_sd, ct, ct_sd, p, p_sd | `rm_teos10_sa_from_rho_u` | Uncertain form of `TEOS10.SA_FROM_RHO`. Gives one row: value, std_dev, note. |
| `TEOS10.SA_FROM_SP_U` | sp, sp_sd, delta_sa, delta_sa_sd | `rm_teos10_sa_from_sp_u` | Uncertain form of `TEOS10.SA_FROM_SP`. Gives one row: value, std_dev, note. |
| `TEOS10.SIGMA0_U` | sa, sa_sd, ct, ct_sd | `rm_teos10_sigma0_u` | Uncertain form of `TEOS10.SIGMA0`. Gives one row: value, std_dev, note. |
| `TEOS10.SIGMA1_U` | sa, sa_sd, ct, ct_sd | `rm_teos10_sigma1_u` | Uncertain form of `TEOS10.SIGMA1`. Gives one row: value, std_dev, note. |
| `TEOS10.SOUND_SPEED_U` | sa, sa_sd, ct, ct_sd, p, p_sd | `rm_teos10_sound_speed_u` | Uncertain form of `TEOS10.SOUND_SPEED`. Gives one row: value, std_dev, note. |
| `TEOS10.SOUND_SPEED_T_U` | sa, sa_sd, t, t_sd, p, p_sd | `rm_teos10_sound_speed_t_u` | Uncertain form of `TEOS10.SOUND_SPEED_T`. Gives one row: value, std_dev, note. |
| `TEOS10.SP_FROM_SA_U` | sa, sa_sd, delta_sa, delta_sa_sd | `rm_teos10_sp_from_sa_u` | Uncertain form of `TEOS10.SP_FROM_SA`. Gives one row: value, std_dev, note. |
| `TEOS10.SP_FROM_SR_U` | sr, sr_sd | `rm_teos10_sp_from_sr_u` | Uncertain form of `TEOS10.SP_FROM_SR`. Gives one row: value, std_dev, note. |
| `TEOS10.SPECVOL_U` | sa, sa_sd, ct, ct_sd, p, p_sd | `rm_teos10_specvol_u` | Uncertain form of `TEOS10.SPECVOL`. Gives one row: value, std_dev, note. |
| `TEOS10.SPECVOL_ANOM_STANDARD_U` | sa, sa_sd, ct, ct_sd, p, p_sd | `rm_teos10_specvol_anom_standard_u` | Uncertain form of `TEOS10.SPECVOL_ANOM_STANDARD`. Gives one row: value, std_dev, note. |
| `TEOS10.SPECVOL_T_U` | sa, sa_sd, t, t_sd, p, p_sd | `rm_teos10_specvol_t_u` | Uncertain form of `TEOS10.SPECVOL_T`. Gives one row: value, std_dev, note. |
| `TEOS10.SR_FROM_SP_U` | sp, sp_sd | `rm_teos10_sr_from_sp_u` | Uncertain form of `TEOS10.SR_FROM_SP`. Gives one row: value, std_dev, note. |
| `TEOS10.STABILITY_RATIO_U` | sa1, sa1_sd, ct1, ct1_sd, p1, p1_sd, sa2, sa2_sd, ct2, ct2_sd, p2, p2_sd | `rm_teos10_stability_ratio_u` | Uncertain form of `TEOS10.STABILITY_RATIO`. Gives one row: value, std_dev, note. |
| `TEOS10.T_FREEZING_U` | sa, sa_sd, p, p_sd | `rm_teos10_t_freezing_u` | Uncertain form of `TEOS10.T_FREEZING`. Gives one row: value, std_dev, note. |
| `TEOS10.T_FREEZING_AIR_U` | sa, sa_sd, p, p_sd, saturation_fraction, saturation_fraction_sd | `rm_teos10_t_freezing_air_u` | Uncertain form of `TEOS10.T_FREEZING_AIR`. Gives one row: value, std_dev, note. |
| `TEOS10.T_FREEZING_DP_U` | sa, sa_sd, p, p_sd | `rm_teos10_t_freezing_dp_u` | Uncertain form of `TEOS10.T_FREEZING_DP`. Gives one row: value, std_dev, note. |
| `TEOS10.T_FREEZING_DSA_U` | sa, sa_sd, p, p_sd | `rm_teos10_t_freezing_dsa_u` | Uncertain form of `TEOS10.T_FREEZING_DSA`. Gives one row: value, std_dev, note. |
| `TEOS10.T_FROM_CT_U` | sa, sa_sd, ct, ct_sd, p, p_sd | `rm_teos10_t_from_ct_u` | Uncertain form of `TEOS10.T_FROM_CT`. Gives one row: value, std_dev, note. |
| `TEOS10.TURNER_ANGLE_U` | sa1, sa1_sd, ct1, ct1_sd, p1, p1_sd, sa2, sa2_sd, ct2, ct2_sd, p2, p2_sd | `rm_teos10_turner_angle_u` | Uncertain form of `TEOS10.TURNER_ANGLE`. Gives one row: value, std_dev, note. |

Multi-result scalar calls spill one row: `CT_FIRST_DERIVATIVES` returns
`[CT_SA, CT_pt]`, `CT_FIRST_DERIVATIVES_WRT_T` returns `[CT_SA, CT_t, CT_p]`,
and `PT_FIRST_DERIVATIVES` returns `[pt_SA, pt_CT]`. Temperature derivatives
are per K, salinity derivatives per g/kg, and pressure derivatives per Pa.
`T_FREEZING_AIR` and `CT_FREEZING_AIR` give `#NUM!` when `sa`, `p` or the fraction is outside its range (fraction 0 to 1). Example: `=TEOS10.T_FREEZING_AIR(35.16504, 0, 1)` gives -1.921014315441 (the value of the Python page for the same call); `=TEOS10.CT_FREEZING_AIR(35.16504, 0, 1)` gives -1.918431173806.

`CT_FREEZING_FIRST_DERIVATIVES` returns `[CTf_SA, CTf_p]` in K/(g/kg), K/Pa.
`MELTING_ICE_INTO_SEAWATER` returns `[sa_final, ct_final]` in g/kg, °C.
`N_SQUARED_PROFILE` returns one row per interval, columns `[N², p_mid]`.
`TURNER_PROFILE` returns columns `[angle, ratio, p_mid]`, one row per interval.
Use an Excel version that supports array results, leaving the output cells clear.

## Library metadata

| Excel function | Arguments | C function | Result |
| --- | --- | --- | --- |
| `TEOS10.VERSION` | none | `rm_teos10_version` | Library version text. |
| `TEOS10.BULK_FUNCTION_ID` | name | `rm_teos10_bulk_function_id` | Function ID for an exact ASCII catalogue name (for example `rho_t`); -1 for an unknown name. |
| `TEOS10.BULK_INPUT_COUNT` | function | `rm_teos10_bulk_input_count` | Input column count; -1 for an unknown uint32 ID. |
| `TEOS10.BULK_OUTPUT_COUNT` | function | `rm_teos10_bulk_output_count` | Output column count; -1 for an unknown uint32 ID. |
| `TEOS10.BULK_STATS_SIZE` | none | `rm_teos10_bulk_stats_size` | Native statistics structure size in bytes. |

Names are case-sensitive ASCII text, at most 255 characters, without embedded NULs.
IDs are integers from 0 through 4294967295. Invalid arguments give `#NUM!`.
For example, `=TEOS10.BULK_INPUT_COUNT(TEOS10.BULK_FUNCTION_ID("rho_t"))`
returns the number of input columns for density.
The bulk APIs that mutate native statistics records are excluded for the technical
reasons in [language coverage](language-coverage.md); worksheet cells do not carry
mutable C records or native buffer pointers. See [the folder README](../excel-xll/README.md)
for the metadata replay checks.

## Uncertain forms (the `_U` functions)

For 66 functions the XLL has an uncertain form with the ending `_U`, for example
`TEOS10.RHO_T_U`. Each real input is followed by its standard deviation, so
`TEOS10.RHO_T_U(sa, sa_sd, t, t_sd, p, p_sd)`. The integer orders of `GIBBS_U`
and `GIBBS_ICE_U` have no standard deviation. The result is an array with 3 columns
(value, std_dev, note) and one row for each output; `FRAZIL_PROPERTIES_U`,
`FRAZIL_PROPERTIES_POTENTIAL_U` and `FRAZIL_RATIOS_ADIABATIC_U` give 3 rows and
`CT_FREEZING_FIRST_DERIVATIVES_U` and `MELTING_ICE_INTO_SEAWATER_U` give 2 rows.
The value is the number of the plain function. The note is 0, or kind + 256 * (input
position + 1): kind 1 is near a limit; kind 2 is no deviation (the cell is `#NUM!`).
A negative, infinite or NaN standard deviation gives `#NUM!`, as does an invalid input.
Functions that take a callback are not in the XLL. The harness compares each `_U`
function with the C call bit for bit and tests a negative standard deviation and a NaN
value. The list is generated by `tools/gen_xll_uncertain.py` into `excel-xll/src/udf_list_u.h`.

## Errors

`#NUM!` means invalid numeric input or no defined value: examples include negative
salinity, nonfinite values, unsupported derivative orders, or invalid profile
lengths and pressure ordering. C error kinds 1 and 2 map to this error
(`xlerrNum = 36`). `#VALUE!` means a failure such as non-convergence, panic,
allocation failure or inability to coerce a profile range to numbers
(`xlerrValue = 15`; other C error kinds map here). Excel can also reject a
worksheet argument during its own conversion, before the UDF runs.
No error detail object or status number is returned to the worksheet.

## Example

Enter these formulas with `=` in worksheet cells. They compute density
(`density` module), Conservative Temperature (`conservative`), and enthalpy
(`energy`), followed by an invalid-salinity case. Inputs are 35 g/kg, 10 °C,
1000 dbar; the last case uses -1 g/kg. The harness prints numeric results with
12 significant digits (`%.12g`); Excel display formatting can differ.

<!-- expected output of the XLL harness example -->
```text
TEOS10.RHO_T(35,10,1000) = 1031.30562139
TEOS10.CT_FROM_T(35,10,1000) = 9.87226395591
TEOS10.ENTHALPY_T(35,10,1000) = 49126.1660842
TEOS10.RHO_T(-1,10,1000) = #NUM!
```

## Technical notes

### The declarations

`excel-xll/src/xll_abi.h` contains this project’s own text describing the small
Excel C API subset used here, based on the public reference. No Microsoft SDK
file is in the tree, copied, or fetched by the build. These declarations use the
project licence, **MIT OR Apache-2.0**; they do not incorporate SDK source text.
This guide adds no external formula citations.

Compile-time size checks pin the Win64 layout: pointers are 8 bytes, `XCHAR`
is 2 bytes, the `XLOPER12` tag is at offset 24, and the whole object is 32 bytes.
The harness checks registration signatures and callback argument order through
its exported `MdCallBack12`, so it exercises the ABI without an Excel process.
That is not a substitute for an owner installation test in Excel.

### Build

Run from the repository root. The gate uses installed tools; it does not install
them. XLL builds need mingw-w64 (`x86_64-w64-mingw32-gcc`) and the Rust
`x86_64-pc-windows-gnu` target. Running the harness also needs wine.

```sh
nice -n 10 bash tools/gate.sh
```

The gate builds the C API archive with:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-teos10-capi
```

It links `excel-xll/src/xll.c` with that archive and its Rust native system
libraries to produce `target/xll/ricemath_teos10.xll`, and builds
`target/xll/harness.exe` from `excel-xll/tests/harness.c`. The gate determines
the native libraries with `cargo rustc --print native-static-libs`.
The harness includes `replay.h` and `docs.h` in the same translation unit.
Missing optional build tools cause the corresponding gate steps to be skipped;
a skip does not prove that an XLL was built or tested. A successful full gate
ends with `GATE GREEN`.

### Lint and tests

The gate uses GCC C11 with `-O2 -Wall -Wextra -Wpedantic -Werror`, plus
`-Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes
-Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef
-Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer`.
Includes are `-Icapi/include -Iexcel-xll/src`.
It runs clang-tidy with `excel-xll/.clang-tidy`, warnings as errors, and the
mingw system headers. It runs cppcheck with `--platform=win64
--enable=warning,style,performance,portability --error-exitcode=1
--inline-suppr --std=c11`. Local exceptions must identify the check and reason:
`// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

The gate generates C-library fixture results through the wasm crate’s
`fixture_results` example, then runs the Windows harness:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_teos10.xll target/xll/fixture_results.tsv tests/fixtures
```

The wine prefix stays in `target/xll/wine`; the DLL overrides disable Mono and
HTML runtime loading. Run from the repository root so `docs/excel-xll.md` and
fixture paths resolve. The harness checks all 184 registrations, exported UDF
results and invalid inputs, array/profile results, fixture value bits, and
lifecycle behavior. `docs.h` prints four example lines, compares them with the
marked block below, and checks every registered Excel id has a function-table
row. It fails on a missing document or changed output and prints the first
differing line, including both the guide text and the computed result.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-teos10/blob/main/LICENSE-APACHE), at your option.
