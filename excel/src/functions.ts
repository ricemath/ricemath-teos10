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
