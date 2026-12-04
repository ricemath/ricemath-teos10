import type { Functions } from "../../wasm/js/teos10.js";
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

// Resolve the engine at call time and apply the shared Excel error mapping.
function bind<A extends number[]>(
  member: (api: Functions) => (...args: A) => number,
): (...args: A) => number {
  return (...args: A): number => call(() => member(engine().f64)(...args));
}

/** In-situ density of seawater.
 * @customfunction RHO_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns kg/m^3. */
export const rho_t = bind((api): Functions["rhoT"] => api.rhoT);
/** Specific volume of seawater.
 * @customfunction SPECVOL_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns m^3/kg. */
export const specvol_t = bind((api): Functions["specvolT"] => api.specvolT);
/** Thermal expansion with respect to in-situ temperature.
 * @customfunction ALPHA_WRT_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns 1/K. */
export const alpha_wrt_t = bind((api): Functions["alphaWrtT"] => api.alphaWrtT);
/** Haline contraction at constant in-situ temperature.
 * @customfunction BETA_CONST_T
 * @param sa Absolute Salinity, g/kg, finite and greater than 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns kg/g. */
export const beta_const_t = bind((api): Functions["betaConstT"] => api.betaConstT);
/** Isentropic compressibility of seawater.
 * @customfunction KAPPA_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns 1/Pa. */
export const kappa_t = bind((api): Functions["kappaT"] => api.kappaT);
/** Isothermal compressibility of seawater.
 * @customfunction KAPPA_CONST_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns 1/Pa. */
export const kappa_const_t = bind((api): Functions["kappaConstT"] => api.kappaConstT);
/** Sound speed of seawater.
 * @customfunction SOUND_SPEED_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns m/s. */
export const sound_speed_t = bind((api): Functions["soundSpeedT"] => api.soundSpeedT);
/** Specific entropy of seawater.
 * @customfunction ENTROPY_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/(kg K). */
export const entropy_t = bind((api): Functions["entropyT"] => api.entropyT);
/** Specific enthalpy of seawater.
 * @customfunction ENTHALPY_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/kg. */
export const enthalpy_t = bind((api): Functions["enthalpyT"] => api.enthalpyT);
/** Specific internal energy of seawater.
 * @customfunction INTERNAL_ENERGY_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/kg. */
export const internal_energy_t = bind((api): Functions["internalEnergyT"] => api.internalEnergyT);
/** Isobaric heat capacity of seawater.
 * @customfunction CP_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/(kg K). */
export const cp_t = bind((api): Functions["cpT"] => api.cpT);
/** Specific Gibbs energy of ice Ih or its derivative.
 * @customfunction GIBBS_ICE
 * @param nt Temperature order, integer 0 to 2; nt + np at most 2.
 * @param np Pressure order, integer 0 to 2.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/kg / (K^nt Pa^np). */
export function gibbs_ice(nt: number, np: number, t: number, p: number): number {
  return call(() =>
    engine().f64.gibbsIce(derivativeOrder("nt", nt), derivativeOrder("np", np), t, p),
  );
}
/** Density of ice Ih.
 * @customfunction RHO_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns kg/m^3. */
export const rho_ice = bind((api): Functions["rhoIce"] => api.rhoIce);
/** Specific entropy of ice Ih.
 * @customfunction ENTROPY_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/(kg K). */
export const entropy_ice = bind((api): Functions["entropyIce"] => api.entropyIce);
/** Specific enthalpy of ice Ih.
 * @customfunction ENTHALPY_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/kg. */
export const enthalpy_ice = bind((api): Functions["enthalpyIce"] => api.enthalpyIce);
/** Specific internal energy of ice Ih.
 * @customfunction INTERNAL_ENERGY_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/kg. */
export const internal_energy_ice = bind(
  (api): Functions["internalEnergyIce"] => api.internalEnergyIce,
);
/** Isobaric heat capacity of ice Ih.
 * @customfunction CP_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/(kg K). */
export const cp_ice = bind((api): Functions["cpIce"] => api.cpIce);
/** Specific volume of ice Ih.
 * @customfunction SPECVOL_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns m^3/kg. */
export const specvol_ice = bind((api): Functions["specvolIce"] => api.specvolIce);
/** Thermal expansion of ice Ih.
 * @customfunction ALPHA_WRT_T_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns 1/K. */
export const alpha_wrt_t_ice = bind((api): Functions["alphaWrtTIce"] => api.alphaWrtTIce);
/** Isothermal compressibility of ice Ih.
 * @customfunction KAPPA_T_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns 1/Pa. */
export const kappa_t_ice = bind((api): Functions["kappaTIce"] => api.kappaTIce);
/** Potential temperature of ice Ih at zero sea pressure.
 * @customfunction PT0_FROM_T_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns degrees C (ITS-90). */
export const pt0_from_t_ice = bind((api): Functions["pt0FromTIce"] => api.pt0FromTIce);
/** Isentropic compressibility of ice Ih.
 * @customfunction KAPPA_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns 1/Pa. */
export const kappa_ice = bind((api): Functions["kappaIce"] => api.kappaIce);
/** Sound speed of ice Ih.
 * @customfunction SOUND_SPEED_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns m/s. */
export const sound_speed_ice = bind((api): Functions["soundSpeedIce"] => api.soundSpeedIce);
/** Adiabatic lapse rate of ice Ih.
 * @customfunction ADIABATIC_LAPSE_RATE_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns K/Pa. */
export const adiabatic_lapse_rate_ice = bind(
  (api): Functions["adiabaticLapseRateIce"] => api.adiabaticLapseRateIce,
);
/** Pressure coefficient of ice Ih.
 * @customfunction PRESSURE_COEFFICIENT_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns Pa/K. */
export const pressure_coefficient_ice = bind(
  (api): Functions["pressureCoefficientIce"] => api.pressureCoefficientIce,
);
/** Specific Helmholtz energy of ice Ih.
 * @customfunction HELMHOLTZ_ENERGY_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/kg. */
export const helmholtz_energy_ice = bind(
  (api): Functions["helmholtzEnergyIce"] => api.helmholtzEnergyIce,
);
/** Chemical potential of water in ice Ih.
 * @customfunction CHEM_POTENTIAL_WATER_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/kg. */
export const chem_potential_water_ice = bind(
  (api): Functions["chemPotentialWaterIce"] => api.chemPotentialWaterIce,
);
/** Potential temperature of ice Ih at a reference sea pressure.
 * @customfunction PT_FROM_T_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @param p_ref Reference sea pressure, dbar, finite and at least 0.
 * @returns degrees C (ITS-90). */
export const pt_from_t_ice = bind((api): Functions["ptFromTIce"] => api.ptFromTIce);
/** In-situ ice temperature from potential temperature at zero sea pressure.
 * @customfunction T_FROM_PT0_ICE
 * @param pt0 Potential temperature at zero sea pressure, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns degrees C (ITS-90). */
export const t_from_pt0_ice = bind((api): Functions["tFromPt0Ice"] => api.tFromPt0Ice);
