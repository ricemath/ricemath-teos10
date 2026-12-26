/* C name, Excel id, argument shape, function help and result units. */
#ifndef XLL_SHAPES_DEFINED
#define XLL_SHAPES_DEFINED
#define TYPE_ONE "QB$"
#define TYPE_PAIR "QBB$"
#define TYPE_QUAD "QBBBB$"
#define TYPE_ICE TYPE_QUAD
#define TYPE_SP TYPE_ONE
#define TYPE_SR TYPE_ONE
#define TYPE_TP TYPE_PAIR
#define TYPE_TPP TYPE_STATE
#define TYPE_SP_SA TYPE_PAIR
#define TYPE_SA_SP TYPE_PAIR
#define TYPE_SA_PT TYPE_PAIR
#define TYPE_SA_ENT TYPE_PAIR
#define TYPE_SA_CT TYPE_PAIR
#define TYPE_PREF TYPE_QUAD
#define TYPE_SA_CTP TYPE_STATE
#define TYPE_SA_HP TYPE_STATE
#define TYPE_DERIV_PT TYPE_PAIR
#define TYPE_DERIV_CT TYPE_PAIR
#define TYPE_DERIV3 TYPE_STATE
#define TYPE_SA_P TYPE_PAIR
#define TYPE_RHO_CTP TYPE_STATE
#define TYPE_CT_P TYPE_PAIR
#define TYPE_SA_TIH TYPE_QUAD
#define TYPE_MELT "QBBBBB$"
#define TYPE_FREEZE_DERIV TYPE_PAIR
#define TYPE_BOTTLES "QBBBBBB$"
#define TYPE_N2 "QBBBBBBB$"
#define TYPE_N2_PROFILE "QQQQB$"
#define TYPE_TURNER_PROFILE "QQQQ$"
#define TYPE_LAT_Z TYPE_PAIR
#define TYPE_SA_P_AIR TYPE_STATE
#define ARGS_SA_P_AIR "sa,p,saturation_fraction"
#define ARGS_SA_P "sa,p"
#define ARGS_RHO_CTP "rho,ct,p"
#define ARGS_CT_P "ct,p"
#define ARGS_SA_TIH "sa,ct,p,t_ih"
#define ARGS_MELT "sa,ct,p,w_ih,t_ih"
#define ARGS_FREEZE_DERIV "sa,p"
#define ARGS_BOTTLES "sa1,ct1,p1,sa2,ct2,p2"
#define ARGS_N2 "sa1,ct1,p1,sa2,ct2,p2,grav"
#define ARGS_N2_PROFILE "sa,ct,p,grav"
#define ARGS_TURNER_PROFILE "sa,ct,p"
#define TYPE_LAT TYPE_ONE
#define ARGS_LAT "lat"
#define TYPE_GEO_VEL TYPE_QUAD
#define ARGS_GEO_VEL "strf_a,strf_b,distance,lat"
#define TYPE_FRAZIL_R "QBBB$"
#define ARGS_FRAZIL_R "sa,p,w_ih"
#define TYPE_FRAZIL_H "QBBB$"
#define ARGS_FRAZIL_H "sa_bulk,h_bulk,p"
#define TYPE_FRAZIL_HPOT "QBBB$"
#define ARGS_FRAZIL_HPOT "sa_bulk,h_pot_bulk,p"
#define TYPE_DYN_HEIGHT "QQQQB$"
#define ARGS_DYN_HEIGHT "sa,ct,p,p_ref"
#define TYPE_MONTGOMERY "QQQQB$"
#define ARGS_MONTGOMERY "sa,ct,p,p_ref"
#define ARGS_LAT_Z "lat,z"
#define ARGS_STATE "sa,t,p"
#define ARGS_TPP "t,p,p_ref"
#define ARGS_GIBBS "ns,nt,np,sa,t,p"
#define ARGS_SP "sp"
#define ARGS_SR "sr"
#define ARGS_TP "t,p"
#define ARGS_SP_SA "sp,delta_sa"
#define ARGS_SA_SP "sa,delta_sa"
#define ARGS_SA_PT "sa,pt"
#define ARGS_SA_ENT "sa,entropy"
#define ARGS_SA_CT "sa,ct"
#define ARGS_PREF "sa,t,p,p_ref"
#define ARGS_ICE "nt,np,t,p"
#define ARGS_SA_CTP "sa,ct,p"
#define ARGS_SA_HP "sa,h,p"
#define ARGS_DERIV_PT "sa,pt"
#define ARGS_DERIV_CT "sa,ct"
#define ARGS_DERIV3 "sa,t,p"
#endif
UDF(gibbs, GIBBS, GIBBS, "Specific Gibbs energy of seawater or its derivative. J/kg / ((g/kg)^ns K^nt Pa^np).")
UDF(chem_potential_water_t, CHEM_POTENTIAL_WATER_T, STATE, "Chemical potential of water in seawater. J/g.")
UDF(chem_potential_relative_t, CHEM_POTENTIAL_RELATIVE_T, STATE, "Relative chemical potential of seawater. J/g.")
UDF(dilution_coefficient_t, DILUTION_COEFFICIENT_T, STATE, "Dilution coefficient of seawater. J/g.")
UDF(rho_t, RHO_T, STATE, "In-situ density from Absolute Salinity, temperature and sea pressure. kg/m3.")
UDF(specvol_t, SPECVOL_T, STATE, "In-situ specific volume from Absolute Salinity, temperature and sea pressure. m3/kg.")
UDF(alpha_wrt_t, ALPHA_WRT_T, STATE, "Thermal expansion coefficient with respect to in-situ temperature. 1/K.")
UDF(beta_const_t, BETA_CONST_T, STATE, "Haline contraction coefficient at constant in-situ temperature. kg/g.")
UDF(kappa_t, KAPPA_T, STATE, "Isentropic compressibility from in-situ temperature. 1/Pa.")
UDF(kappa_const_t, KAPPA_CONST_T, STATE, "Isothermal compressibility from in-situ temperature. 1/Pa.")
UDF(sound_speed_t, SOUND_SPEED_T, STATE, "Sound speed from in-situ temperature. m/s.")
UDF(entropy_t, ENTROPY_T, STATE, "Specific entropy from in-situ temperature. J/(kg K).")
UDF(enthalpy_t, ENTHALPY_T, STATE, "Specific enthalpy from in-situ temperature. J/kg.")
UDF(internal_energy_t, INTERNAL_ENERGY_T, STATE, "Specific internal energy from in-situ temperature. J/kg.")
UDF(cp_t, CP_T, STATE, "Isobaric heat capacity from in-situ temperature. J/(kg K).")
UDF(gibbs_ice, GIBBS_ICE, ICE, "Specific Gibbs energy of ice Ih or its derivative. J/kg / (K^nt Pa^np).")
UDF(rho_ice, RHO_ICE, TP, "Density of ice Ih. kg/m3.")
UDF(adiabatic_lapse_rate_ice, ADIABATIC_LAPSE_RATE_ICE, TP, "Adiabatic lapse rate of ice Ih. K/Pa.")
UDF(alpha_wrt_t_ice, ALPHA_WRT_T_ICE, TP, "Thermal expansion coefficient of ice Ih. 1/K.")
UDF(chem_potential_water_ice, CHEM_POTENTIAL_WATER_ICE, TP, "Chemical potential of water in ice Ih. J/kg.")
UDF(cp_ice, CP_ICE, TP, "Isobaric heat capacity of ice Ih. J/(kg K).")
UDF(entropy_ice, ENTROPY_ICE, TP, "Specific entropy of ice Ih. J/(kg K).")
UDF(helmholtz_energy_ice, HELMHOLTZ_ENERGY_ICE, TP, "Helmholtz energy of ice Ih. J/kg.")
UDF(internal_energy_ice, INTERNAL_ENERGY_ICE, TP, "Specific internal energy of ice Ih. J/kg.")
UDF(kappa_ice, KAPPA_ICE, TP, "Isentropic compressibility of ice Ih. 1/Pa.")
UDF(kappa_t_ice, KAPPA_T_ICE, TP, "Isothermal compressibility of ice Ih. 1/Pa.")
UDF(pressure_coefficient_ice, PRESSURE_COEFFICIENT_ICE, TP, "Pressure coefficient of ice Ih. Pa/K.")
UDF(pt0_from_t_ice, PT0_FROM_T_ICE, TP, "Potential temperature of ice Ih at sea pressure 0. degrees C.")
UDF(sound_speed_ice, SOUND_SPEED_ICE, TP, "Sound speed in ice Ih. m/s.")
UDF(specvol_ice, SPECVOL_ICE, TP, "Specific volume of ice Ih. m3/kg.")
UDF(enthalpy_ice, ENTHALPY_ICE, TP, "Specific enthalpy of ice Ih. J/kg.")
UDF(pt_from_t_ice, PT_FROM_T_ICE, TPP, "Potential temperature of ice Ih at a reference sea pressure. degrees C.")
UDF(t_from_pt0_ice, T_FROM_PT0_ICE, TP, "In-situ temperature of ice Ih from potential temperature at sea pressure 0. degrees C.")
UDF(pt_from_t, PT_FROM_T, PREF, "Potential temperature at a reference sea pressure. degrees C.")
UDF(pt0_from_t, PT0_FROM_T, STATE, "Potential temperature at sea pressure 0. degrees C.")
UDF(sr_from_sp, SR_FROM_SP, SP, "Reference Salinity from Practical Salinity. g/kg.")
UDF(sp_from_sr, SP_FROM_SR, SR, "Practical Salinity from Reference Salinity. dimensionless.")
UDF(sa_from_sp, SA_FROM_SP, SP_SA, "Absolute Salinity from Practical Salinity and a salinity anomaly. g/kg.")
UDF(sp_from_sa, SP_FROM_SA, SA_SP, "Practical Salinity from Absolute Salinity and a salinity anomaly. dimensionless.")
UDF(entropy_from_pt, ENTROPY_FROM_PT, SA_PT, "Specific entropy from potential temperature. J/(kg K).")
UDF(pt_from_entropy, PT_FROM_ENTROPY, SA_ENT, "Potential temperature from specific entropy. degrees C.")
UDF(entropy_from_ct, ENTROPY_FROM_CT, SA_CT, "Specific entropy from Conservative Temperature. J/(kg K).")
UDF(ct_from_entropy, CT_FROM_ENTROPY, SA_ENT, "Conservative Temperature from specific entropy. degrees C.")
UDF(pot_enthalpy_from_pt, POT_ENTHALPY_FROM_PT, SA_PT, "Potential enthalpy from potential temperature. J/kg.")
UDF(ct_from_pt, CT_FROM_PT, SA_PT, "Conservative Temperature from potential temperature. degrees C.")
UDF(pt_from_ct, PT_FROM_CT, SA_CT, "Potential temperature from Conservative Temperature. degrees C.")
UDF(ct_from_t, CT_FROM_T, STATE, "Conservative Temperature from in-situ temperature. degrees C.")
UDF(t_from_ct, T_FROM_CT, SA_CTP, "In-situ temperature from Conservative Temperature. degrees C.")
UDF(ct_first_derivatives, CT_FIRST_DERIVATIVES, DERIV_PT, "Conservative Temperature derivatives CT_SA and CT_pt. per g/kg and per K.")
UDF(ct_first_derivatives_wrt_t, CT_FIRST_DERIVATIVES_WRT_T, DERIV3, "Conservative Temperature derivatives CT_SA, CT_t and CT_p. per g/kg, per K and per Pa.")
UDF(pt_first_derivatives, PT_FIRST_DERIVATIVES, DERIV_CT, "Potential temperature derivatives pt_SA and pt_CT. per g/kg and per K.")
UDF(ct_from_enthalpy, CT_FROM_ENTHALPY, SA_HP, "Conservative Temperature from specific enthalpy. degrees C.")
UDF(rho, RHO, SA_CTP, "In-situ density from Conservative Temperature. kg/m3.")
UDF(specvol, SPECVOL, SA_CTP, "Specific volume from Conservative Temperature. m3/kg.")
UDF(alpha, ALPHA, SA_CTP, "Thermal expansion coefficient with respect to Conservative Temperature. 1/K.")
/* The existing fixture reader has a fixed scalar catalogue. */
#ifndef XLL_BASE_REPLAY
UDF(beta, BETA, SA_CTP, "Haline contraction at fixed CT. kg/g.")
UDF(sound_speed, SOUND_SPEED, SA_CTP, "Sound speed from CT. m/s.")
UDF(sigma0, SIGMA0, SA_CT, "Potential density anomaly at 0 dbar. kg/m3.")
UDF(sigma1, SIGMA1, SA_CT, "Potential density anomaly at 1000 dbar. kg/m3.")
UDF(sigma2, SIGMA2, SA_CT, "Potential density anomaly at 2000 dbar. kg/m3.")
UDF(sigma3, SIGMA3, SA_CT, "Potential density anomaly at 3000 dbar. kg/m3.")
UDF(sigma4, SIGMA4, SA_CT, "Potential density anomaly at 4000 dbar. kg/m3.")
UDF(enthalpy, ENTHALPY, SA_CTP, "Specific enthalpy. J/kg.")
UDF(internal_energy, INTERNAL_ENERGY, SA_CTP, "Specific internal energy. J/kg.")
UDF(kappa, KAPPA, SA_CTP, "Isentropic compressibility. 1/Pa.")
UDF(alpha_on_beta, ALPHA_ON_BETA, SA_CTP, "Expansion to contraction ratio. g/(kg K).")
UDF(specvol_anom_standard, SPECVOL_ANOM_STANDARD, SA_CTP, "Standard specific volume anomaly. m3/kg.")
UDF(dynamic_enthalpy, DYNAMIC_ENTHALPY, SA_CTP, "Dynamic enthalpy. J/kg.")
UDF(sa_from_rho, SA_FROM_RHO, RHO_CTP, "Absolute Salinity from density. g/kg.")
UDF(ct_maxdensity, CT_MAXDENSITY, SA_P, "CT of maximum density. degrees C.")
UDF(t_freezing, T_FREEZING, SA_P, "Air-free freezing temperature. degrees C.")
UDF(ct_freezing, CT_FREEZING, SA_P, "Air-free freezing CT. degrees C.")
UDF(t_freezing_air, T_FREEZING_AIR, SA_P_AIR, "Air-saturated freezing temperature. degrees C.")
UDF(ct_freezing_air, CT_FREEZING_AIR, SA_P_AIR, "Air-saturated freezing CT. degrees C.")
UDF(t_freezing_dsa, T_FREEZING_DSA, SA_P, "Freezing temperature salinity derivative. K/(g/kg).")
UDF(t_freezing_dp, T_FREEZING_DP, SA_P, "Freezing temperature pressure derivative. K/Pa.")
UDF(latentheat_melting, LATENTHEAT_MELTING, SA_P, "Latent heat of melting. J/kg.")
UDF(sa_freezing_from_t, SA_FREEZING_FROM_T, TP, "Freezing Absolute Salinity from temperature. g/kg.")
UDF(melting_ice_sa_ct_ratio, MELTING_ICE_SA_CT_RATIO, SA_TIH, "Melting ice salinity to CT ratio. g/(kg K).")
UDF(melting_ice_equilibrium_sa_ct_ratio, MELTING_ICE_EQUILIBRIUM_SA_CT_RATIO, SA_P, "Equilibrium melting salinity to CT ratio. g/(kg K).")
UDF(melting_ice_into_seawater, MELTING_ICE_INTO_SEAWATER, MELT, "Final salinity and CT after ice melts. g/kg, degrees C.")
UDF(ct_freezing_first_derivatives, CT_FREEZING_FIRST_DERIVATIVES, FREEZE_DERIV, "Freezing CT salinity and pressure derivatives. K/(g/kg), K/Pa.")
UDF(sa_freezing_from_ct, SA_FREEZING_FROM_CT, CT_P, "Freezing Absolute Salinity from CT. g/kg.")
UDF(pressure_freezing_ct, PRESSURE_FREEZING_CT, SA_CT, "Freezing sea pressure from CT. dbar.")
UDF(pot_enthalpy_ice_freezing, POT_ENTHALPY_ICE_FREEZING, SA_P, "Potential enthalpy of ice at freezing. J/kg.")
UDF(n_squared, N_SQUARED, N2, "Buoyancy frequency squared. 1/s2.")
UDF(n_squared_profile, N_SQUARED_PROFILE, N2_PROFILE, "Profile buoyancy frequency and midpoint pressure. 1/s2, dbar.")
UDF(turner_angle, TURNER_ANGLE, BOTTLES, "Turner angle. degrees.")
UDF(stability_ratio, STABILITY_RATIO, BOTTLES, "Stability ratio. dimensionless.")
UDF(turner_profile, TURNER_PROFILE, TURNER_PROFILE, "Profile Turner angle, stability ratio and midpoint pressure. degrees, dimensionless, dbar.")
UDF(grav, GRAV, LAT_Z, "Gravity from latitude and height. m/s2.")
UDF(coriolis, CORIOLIS, LAT, "Coriolis parameter. 1/s.")
UDF(geostrophic_velocity, GEOSTROPHIC_VELOCITY, GEO_VEL, "Geostrophic velocity between two stations. m/s.")
UDF(frazil_ratios_adiabatic, FRAZIL_RATIOS_ADIABATIC, FRAZIL_R, "Frazil ratios of adiabatic change. (g/kg)/K, (g/kg)/Pa, K/Pa.")
UDF(frazil_properties, FRAZIL_PROPERTIES, FRAZIL_H, "Seawater and frazil ice from bulk enthalpy. g/kg, degC, mass fraction.")
UDF(frazil_properties_potential, FRAZIL_PROPERTIES_POTENTIAL, FRAZIL_HPOT, "Seawater and frazil ice from bulk potential enthalpy. g/kg, degC, mass fraction.")
UDF(geo_strf_dyn_height_trapz, GEO_STRF_DYN_HEIGHT_TRAPZ, DYN_HEIGHT, "Dynamic height anomaly of a profile. m2/s2.")
UDF(geo_strf_montgomery_trapz, GEO_STRF_MONTGOMERY_TRAPZ, MONTGOMERY, "Montgomery streamfunction of a profile. m2/s2.")
#endif
