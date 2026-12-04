import { call, derivativeOrder, engine } from "./engine.ts";

/**
 * Specific Gibbs energy of seawater or its derivative.
 * @customfunction GIBBS
 * @param ns Salinity order, integer 0 to 2; ns + nt + np at most 2.
 * @param nt Temperature order, integer 0 to 2.
 * @param np Pressure order, integer 0 to 2.
 * @param sa Absolute Salinity, g/kg, finite and at least 0; positive when ns is positive.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/kg / ((g/kg)^ns K^nt Pa^np).
 */
export function gibbs(
  ns: number,
  nt: number,
  np: number,
  sa: number,
  t: number,
  p: number,
): number {
  return call(() =>
    engine().f64.gibbs(
      derivativeOrder("ns", ns),
      derivativeOrder("nt", nt),
      derivativeOrder("np", np),
      sa,
      t,
      p,
    ),
  );
}

/**
 * Chemical potential of water in seawater.
 * @customfunction CHEM_POTENTIAL_WATER_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns Chemical potential, J/g.
 */
export function chem_potential_water_t(sa: number, t: number, p: number): number {
  return call(() => engine().f64.chemPotentialWaterT(sa, t, p));
}

/**
 * Relative chemical potential of seawater.
 * @customfunction CHEM_POTENTIAL_RELATIVE_T
 * @param sa Absolute Salinity, g/kg, finite and greater than 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns Relative chemical potential, J/g.
 */
export function chem_potential_relative_t(sa: number, t: number, p: number): number {
  return call(() => engine().f64.chemPotentialRelativeT(sa, t, p));
}

/**
 * Dilution coefficient of seawater.
 * @customfunction DILUTION_COEFFICIENT_T
 * @param sa Absolute Salinity, g/kg, finite and greater than 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns Dilution coefficient, J/g.
 */
export function dilution_coefficient_t(sa: number, t: number, p: number): number {
  return call(() => engine().f64.dilutionCoefficientT(sa, t, p));
}

/** In-situ density of seawater.
 * @customfunction RHO_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns kg/m^3.
 */
export function rho_t(sa: number, t: number, p: number): number {
  return call(() => engine().f64.rhoT(sa, t, p));
}

/** Specific volume of seawater.
 * @customfunction SPECVOL_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns m^3/kg.
 */
export function specvol_t(sa: number, t: number, p: number): number {
  return call(() => engine().f64.specvolT(sa, t, p));
}

/** Thermal expansion with respect to in-situ temperature.
 * @customfunction ALPHA_WRT_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns 1/K.
 */
export function alpha_wrt_t(sa: number, t: number, p: number): number {
  return call(() => engine().f64.alphaWrtT(sa, t, p));
}

/** Haline contraction at constant in-situ temperature.
 * @customfunction BETA_CONST_T
 * @param sa Absolute Salinity, g/kg, finite and greater than 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns kg/g.
 */
export function beta_const_t(sa: number, t: number, p: number): number {
  return call(() => engine().f64.betaConstT(sa, t, p));
}

/** Isentropic compressibility of seawater.
 * @customfunction KAPPA_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns 1/Pa.
 */
export function kappa_t(sa: number, t: number, p: number): number {
  return call(() => engine().f64.kappaT(sa, t, p));
}

/** Isothermal compressibility of seawater.
 * @customfunction KAPPA_CONST_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns 1/Pa.
 */
export function kappa_const_t(sa: number, t: number, p: number): number {
  return call(() => engine().f64.kappaConstT(sa, t, p));
}

/** Sound speed of seawater.
 * @customfunction SOUND_SPEED_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns m/s.
 */
export function sound_speed_t(sa: number, t: number, p: number): number {
  return call(() => engine().f64.soundSpeedT(sa, t, p));
}

/** Specific entropy of seawater.
 * @customfunction ENTROPY_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/(kg K).
 */
export function entropy_t(sa: number, t: number, p: number): number {
  return call(() => engine().f64.entropyT(sa, t, p));
}

/** Specific enthalpy of seawater.
 * @customfunction ENTHALPY_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/kg.
 */
export function enthalpy_t(sa: number, t: number, p: number): number {
  return call(() => engine().f64.enthalpyT(sa, t, p));
}

/** Specific internal energy of seawater.
 * @customfunction INTERNAL_ENERGY_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/kg.
 */
export function internal_energy_t(sa: number, t: number, p: number): number {
  return call(() => engine().f64.internalEnergyT(sa, t, p));
}

/** Isobaric heat capacity of seawater.
 * @customfunction CP_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/(kg K).
 */
export function cp_t(sa: number, t: number, p: number): number {
  return call(() => engine().f64.cpT(sa, t, p));
}

/** Specific Gibbs energy of ice Ih or its derivative.
 * @customfunction GIBBS_ICE
 * @param nt Temperature order, integer 0 to 2; nt + np at most 2.
 * @param np Pressure order, integer 0 to 2.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/kg / (K^nt Pa^np).
 */
export function gibbs_ice(nt: number, np: number, t: number, p: number): number {
  return call(() =>
    engine().f64.gibbsIce(derivativeOrder("nt", nt), derivativeOrder("np", np), t, p),
  );
}

/** Density of ice Ih.
 * @customfunction RHO_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns kg/m^3.
 */
export function rho_ice(t: number, p: number): number {
  return call(() => engine().f64.rhoIce(t, p));
}

/** Specific entropy of ice Ih.
 * @customfunction ENTROPY_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/(kg K).
 */
export function entropy_ice(t: number, p: number): number {
  return call(() => engine().f64.entropyIce(t, p));
}

/** Specific enthalpy of ice Ih.
 * @customfunction ENTHALPY_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/kg.
 */
export function enthalpy_ice(t: number, p: number): number {
  return call(() => engine().f64.enthalpyIce(t, p));
}

/** Specific internal energy of ice Ih.
 * @customfunction INTERNAL_ENERGY_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/kg.
 */
export function internal_energy_ice(t: number, p: number): number {
  return call(() => engine().f64.internalEnergyIce(t, p));
}

/** Isobaric heat capacity of ice Ih.
 * @customfunction CP_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/(kg K).
 */
export function cp_ice(t: number, p: number): number {
  return call(() => engine().f64.cpIce(t, p));
}

/** Specific volume of ice Ih.
 * @customfunction SPECVOL_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns m^3/kg.
 */
export function specvol_ice(t: number, p: number): number {
  return call(() => engine().f64.specvolIce(t, p));
}

/** Thermal expansion of ice Ih.
 * @customfunction ALPHA_WRT_T_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns 1/K.
 */
export function alpha_wrt_t_ice(t: number, p: number): number {
  return call(() => engine().f64.alphaWrtTIce(t, p));
}

/** Isothermal compressibility of ice Ih.
 * @customfunction KAPPA_T_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns 1/Pa.
 */
export function kappa_t_ice(t: number, p: number): number {
  return call(() => engine().f64.kappaTIce(t, p));
}

/** Potential temperature of ice Ih at zero sea pressure.
 * @customfunction PT0_FROM_T_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns degrees C (ITS-90).
 */
export function pt0_from_t_ice(t: number, p: number): number {
  return call(() => engine().f64.pt0FromTIce(t, p));
}

/** Isentropic compressibility of ice Ih.
 * @customfunction KAPPA_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns 1/Pa.
 */
export function kappa_ice(t: number, p: number): number {
  return call(() => engine().f64.kappaIce(t, p));
}

/** Sound speed of ice Ih.
 * @customfunction SOUND_SPEED_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns m/s.
 */
export function sound_speed_ice(t: number, p: number): number {
  return call(() => engine().f64.soundSpeedIce(t, p));
}

/** Adiabatic lapse rate of ice Ih.
 * @customfunction ADIABATIC_LAPSE_RATE_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns K/Pa.
 */
export function adiabatic_lapse_rate_ice(t: number, p: number): number {
  return call(() => engine().f64.adiabaticLapseRateIce(t, p));
}

/** Pressure coefficient of ice Ih.
 * @customfunction PRESSURE_COEFFICIENT_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns Pa/K.
 */
export function pressure_coefficient_ice(t: number, p: number): number {
  return call(() => engine().f64.pressureCoefficientIce(t, p));
}

/** Specific Helmholtz energy of ice Ih.
 * @customfunction HELMHOLTZ_ENERGY_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/kg.
 */
export function helmholtz_energy_ice(t: number, p: number): number {
  return call(() => engine().f64.helmholtzEnergyIce(t, p));
}

/** Chemical potential of water in ice Ih.
 * @customfunction CHEM_POTENTIAL_WATER_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/kg.
 */
export function chem_potential_water_ice(t: number, p: number): number {
  return call(() => engine().f64.chemPotentialWaterIce(t, p));
}

/** Potential temperature of ice Ih at a reference sea pressure.
 * @customfunction PT_FROM_T_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @param p_ref Reference sea pressure, dbar, finite and at least 0.
 * @returns degrees C (ITS-90).
 */
export function pt_from_t_ice(t: number, p: number, p_ref: number): number {
  return call(() => engine().f64.ptFromTIce(t, p, p_ref));
}

/** In-situ ice temperature from potential temperature at zero sea pressure.
 * @customfunction T_FROM_PT0_ICE
 * @param pt0 Potential temperature at zero sea pressure, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns degrees C (ITS-90).
 */
export function t_from_pt0_ice(pt0: number, p: number): number {
  return call(() => engine().f64.tFromPt0Ice(pt0, p));
}
