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
#define ARGS_STATE "sa,t,p"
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
