import type { Functions, NumberForms } from "../../wasm/js/teos10.js";
import { call, derivativeOrder, engine } from "./engine.ts";

/** In-situ freezing temperature of air-free seawater. @customfunction T_FREEZING
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns degrees C (ITS-90). */
export function t_freezing(sa: number, p: number): number {
  return call(() => engine().f64.tFreezing(sa, p));
}

/** Conservative Temperature at freezing of air-free seawater. @customfunction CT_FREEZING
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns degrees C. */
export function ct_freezing(sa: number, p: number): number {
  return call(() => engine().f64.ctFreezing(sa, p));
}

/** Buoyancy frequency squared of two bottles. @customfunction N_SQUARED
 * @param sa1 First Absolute Salinity, g/kg, finite and greater than 0.
 * @param ct1 First Conservative Temperature, degrees C, finite.
 * @param p1 First sea pressure, dbar, finite and at least 0.
 * @param sa2 Second Absolute Salinity, g/kg, finite and greater than 0.
 * @param ct2 Second Conservative Temperature, degrees C, finite.
 * @param p2 Second sea pressure, dbar, finite and greater than p1.
 * @param grav Gravity, m/s^2, finite and greater than 0.
 * @returns 1/s^2. */
export function n_squared(
  sa1: number,
  ct1: number,
  p1: number,
  sa2: number,
  ct2: number,
  p2: number,
  grav: number,
): number {
  return call(() => engine().f64.nSquared(sa1, ct1, p1, sa2, ct2, p2, grav));
}

/** Buoyancy frequency squared for neighbouring profile bottles. @customfunction N_SQUARED_PROFILE
 * @param sa Absolute Salinity range, g/kg, finite and greater than 0; at least two bottles.
 * @param ct Conservative Temperature range, degrees C, finite; same length as sa.
 * @param p Sea pressure range, dbar, finite, nonnegative and strictly increasing; same length as sa.
 * @param grav Gravity, m/s^2, finite and greater than 0.
 * @returns Rows in bottle order with fields n2 (1/s^2), p_mid (dbar); ranges read row by row. */
export function n_squared_profile(
  sa: number[][],
  ct: number[][],
  p: number[][],
  grav: number,
): number[][] {
  return call(() => {
    const result = engine().f64.nSquaredProfile(sa.flat(), ct.flat(), p.flat(), grav);
    return Array.from(result.n2, (value, index): number[] => [value, result.pMid[index] ?? NaN]);
  });
}

/** Specific Gibbs energy of seawater or its derivative. @customfunction GIBBS
 * @param ns Salinity order, integer 0 to 2; ns + nt + np at most 2.
 * @param nt Temperature order, integer 0 to 2.
 * @param np Pressure order, integer 0 to 2.
 * @param sa Absolute Salinity, g/kg, finite and at least 0; positive when ns is positive.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/kg / ((g/kg)^ns K^nt Pa^np). */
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

/** Chemical potential of water in seawater. @customfunction CHEM_POTENTIAL_WATER_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns Chemical potential, J/g. */
export const chem_potential_water_t = bind("chemPotentialWaterT");

/** Relative chemical potential of seawater. @customfunction CHEM_POTENTIAL_RELATIVE_T
 * @param sa Absolute Salinity, g/kg, finite and greater than 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns Relative chemical potential, J/g. */
export const chem_potential_relative_t = bind("chemPotentialRelativeT");

/** Dilution coefficient of seawater. @customfunction DILUTION_COEFFICIENT_T
 * @param sa Absolute Salinity, g/kg, finite and greater than 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns Dilution coefficient, J/g. */
export const dilution_coefficient_t = bind("dilutionCoefficientT");

function bind<
  K extends keyof Omit<
    Functions,
    | "call"
    | "bulk"
    | "mergeBulkStatistics"
    | "nSquaredProfile"
    | "ctFirstDerivatives"
    | "ctFirstDerivativesWrtT"
    | "ptFirstDerivatives"
    | "frazilRatiosAdiabatic"
    | "frazilProperties"
    | "frazilPropertiesPotential"
    | "geoStrfDynHeightTrapz"
    | "geoStrfMontgomeryTrapz"
    | "ctFreezingFirstDerivatives"
    | "meltingIceIntoSeawater"
    | "turnerProfile"
    | keyof NumberForms
  >,
>(name: K): Functions[K] {
  const dispatch = (...args: number[]): number =>
    call(() => {
      const functions: Record<K, (...values: number[]) => number> = engine().f64;
      return functions[name](...args);
    });
  return dispatch as unknown as Functions[K];
}

/** In-situ density of seawater. @customfunction RHO_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns kg/m^3. */
export const rho_t = bind("rhoT");
/** Specific volume of seawater. @customfunction SPECVOL_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns m^3/kg. */
export const specvol_t = bind("specvolT");
/** Thermal expansion with respect to in-situ temperature. @customfunction ALPHA_WRT_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns 1/K. */
export const alpha_wrt_t = bind("alphaWrtT");
/** Haline contraction at constant in-situ temperature. @customfunction BETA_CONST_T
 * @param sa Absolute Salinity, g/kg, finite and greater than 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns kg/g. */
export const beta_const_t = bind("betaConstT");
/** Isentropic compressibility of seawater. @customfunction KAPPA_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns 1/Pa. */
export const kappa_t = bind("kappaT");
/** Isothermal compressibility of seawater. @customfunction KAPPA_CONST_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns 1/Pa. */
export const kappa_const_t = bind("kappaConstT");
/** Sound speed of seawater. @customfunction SOUND_SPEED_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns m/s. */
export const sound_speed_t = bind("soundSpeedT");
/** Specific entropy of seawater. @customfunction ENTROPY_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/(kg K). */
export const entropy_t = bind("entropyT");
/** Specific enthalpy of seawater. @customfunction ENTHALPY_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/kg. */
export const enthalpy_t = bind("enthalpyT");
/** Specific internal energy of seawater. @customfunction INTERNAL_ENERGY_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/kg. */
export const internal_energy_t = bind("internalEnergyT");
/** Isobaric heat capacity of seawater. @customfunction CP_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/(kg K). */
export const cp_t = bind("cpT");
/** Specific Gibbs energy of ice Ih or its derivative. @customfunction GIBBS_ICE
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
/** Density of ice Ih. @customfunction RHO_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns kg/m^3. */
export const rho_ice = bind("rhoIce");
/** Specific entropy of ice Ih. @customfunction ENTROPY_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/(kg K). */
export const entropy_ice = bind("entropyIce");
/** Specific enthalpy of ice Ih. @customfunction ENTHALPY_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/kg. */
export const enthalpy_ice = bind("enthalpyIce");
/** Specific internal energy of ice Ih. @customfunction INTERNAL_ENERGY_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/kg. */
export const internal_energy_ice = bind("internalEnergyIce");
/** Isobaric heat capacity of ice Ih. @customfunction CP_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/(kg K). */
export const cp_ice = bind("cpIce");
/** Specific volume of ice Ih. @customfunction SPECVOL_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns m^3/kg. */
export const specvol_ice = bind("specvolIce");
/** Thermal expansion of ice Ih. @customfunction ALPHA_WRT_T_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns 1/K. */
export const alpha_wrt_t_ice = bind("alphaWrtTIce");
/** Isothermal compressibility of ice Ih. @customfunction KAPPA_T_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns 1/Pa. */
export const kappa_t_ice = bind("kappaTIce");
/** Potential temperature of ice Ih at zero sea pressure. @customfunction PT0_FROM_T_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns degrees C (ITS-90). */
export const pt0_from_t_ice = bind("pt0FromTIce");
/** Isentropic compressibility of ice Ih. @customfunction KAPPA_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns 1/Pa. */
export const kappa_ice = bind("kappaIce");
/** Sound speed of ice Ih. @customfunction SOUND_SPEED_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns m/s. */
export const sound_speed_ice = bind("soundSpeedIce");
/** Adiabatic lapse rate of ice Ih. @customfunction ADIABATIC_LAPSE_RATE_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns K/Pa. */
export const adiabatic_lapse_rate_ice = bind("adiabaticLapseRateIce");
/** Pressure coefficient of ice Ih. @customfunction PRESSURE_COEFFICIENT_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns Pa/K. */
export const pressure_coefficient_ice = bind("pressureCoefficientIce");
/** Specific Helmholtz energy of ice Ih. @customfunction HELMHOLTZ_ENERGY_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/kg. */
export const helmholtz_energy_ice = bind("helmholtzEnergyIce");
/** Chemical potential of water in ice Ih. @customfunction CHEM_POTENTIAL_WATER_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/kg. */
export const chem_potential_water_ice = bind("chemPotentialWaterIce");
/** Potential temperature of ice Ih at a reference sea pressure. @customfunction PT_FROM_T_ICE
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @param p_ref Reference sea pressure, dbar, finite and at least 0.
 * @returns degrees C (ITS-90). */
export const pt_from_t_ice = bind("ptFromTIce");
/** In-situ ice temperature from potential temperature at zero sea pressure. @customfunction T_FROM_PT0_ICE
 * @param pt0 Potential temperature at zero sea pressure, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns degrees C (ITS-90). */
export const t_from_pt0_ice = bind("tFromPt0Ice");

/** Potential temperature at a reference sea pressure. @customfunction PT_FROM_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @param p_ref Reference sea pressure, dbar, finite and at least 0.
 * @returns degrees C (ITS-90). */
export const pt_from_t = bind("ptFromT");
/** Potential temperature at zero sea pressure. @customfunction PT0_FROM_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns degrees C (ITS-90). */
export const pt0_from_t = bind("pt0FromT");
/** Reference Salinity from Practical Salinity. @customfunction SR_FROM_SP
 * @param sp Practical Salinity, dimensionless, finite and at least 0.
 * @returns g/kg. */
export const sr_from_sp = bind("srFromSp");
/** Practical Salinity from Reference Salinity. @customfunction SP_FROM_SR
 * @param sr Reference Salinity, g/kg, finite and at least 0.
 * @returns dimensionless. */
export const sp_from_sr = bind("spFromSr");
/** Absolute Salinity from Practical Salinity and an anomaly. @customfunction SA_FROM_SP
 * @param sp Practical Salinity, dimensionless, finite and at least 0.
 * @param delta_sa Absolute Salinity Anomaly, g/kg, finite.
 * @returns g/kg. */
export const sa_from_sp = bind("saFromSp");
/** Practical Salinity from Absolute Salinity and an anomaly. @customfunction SP_FROM_SA
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param delta_sa Absolute Salinity Anomaly, g/kg, finite.
 * @returns dimensionless. */
export const sp_from_sa = bind("spFromSa");
/** Potential enthalpy at sea pressure zero. @customfunction POT_ENTHALPY_FROM_PT
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param pt Potential temperature at sea pressure zero, degrees C (ITS-90), finite.
 * @returns J/kg. */
export const pot_enthalpy_from_pt = bind("potEnthalpyFromPt");
/** Conservative Temperature from potential temperature. @customfunction CT_FROM_PT
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param pt Potential temperature at sea pressure zero, degrees C (ITS-90), finite.
 * @returns degrees C. */
export const ct_from_pt = bind("ctFromPt");
/** Potential temperature from Conservative Temperature at 0 dbar. @customfunction PT_FROM_CT
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param ct Conservative Temperature, degrees C, finite.
 * @returns degrees C (ITS-90). */
export const pt_from_ct = bind("ptFromCt");
/** Conservative Temperature from in-situ temperature. @customfunction CT_FROM_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns degrees C. */
export const ct_from_t = bind("ctFromT");
/** In-situ temperature from Conservative Temperature. @customfunction T_FROM_CT
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param ct Conservative Temperature, degrees C, finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns degrees C (ITS-90). */
export const t_from_ct = bind("tFromCt");
/** In-situ density from Conservative Temperature. @customfunction RHO
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param ct Conservative Temperature, degrees C, finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns kg/m^3. */
export const rho = bind("rho");
/** Specific volume from Conservative Temperature. @customfunction SPECVOL
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param ct Conservative Temperature, degrees C, finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns m^3/kg. */
export const specvol = bind("specvol");
/** Thermal expansion with respect to Conservative Temperature. @customfunction ALPHA
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param ct Conservative Temperature, degrees C, finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns 1/K. */
export const alpha = bind("alpha");
/** Haline contraction at constant Conservative Temperature. @customfunction BETA
 * @param sa Absolute Salinity, g/kg, finite and greater than 0.
 * @param ct Conservative Temperature, degrees C, finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns kg/g. */
export const beta = bind("beta");
/** Sound speed from Conservative Temperature. @customfunction SOUND_SPEED
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param ct Conservative Temperature, degrees C, finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns m/s. */
export const sound_speed = bind("soundSpeed");
/** Potential density anomaly at sea pressure zero. @customfunction SIGMA0
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param ct Conservative Temperature, degrees C, finite.
 * @returns kg/m^3. */
export const sigma0 = bind("sigma0");
/** Specific entropy from potential temperature. @customfunction ENTROPY_FROM_PT
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param pt Potential temperature at sea pressure zero, degrees C (ITS-90), finite.
 * @returns J/(kg K). */
export const entropy_from_pt = bind("entropyFromPt");
/** Potential temperature at sea pressure zero from specific entropy. @customfunction PT_FROM_ENTROPY
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param entropy Specific entropy, J/(kg K), finite.
 * @returns degrees C (ITS-90). */
export const pt_from_entropy = bind("ptFromEntropy");
/** Specific entropy from Conservative Temperature. @customfunction ENTROPY_FROM_CT
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param ct Conservative Temperature, degrees C, finite.
 * @returns J/(kg K). */
export const entropy_from_ct = bind("entropyFromCt");
/** Conservative Temperature from specific entropy. @customfunction CT_FROM_ENTROPY
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param entropy Specific entropy, J/(kg K), finite.
 * @returns degrees C. */
export const ct_from_entropy = bind("ctFromEntropy");
/** Conservative Temperature from specific enthalpy. @customfunction CT_FROM_ENTHALPY
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param h Specific enthalpy, J/kg, finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns degrees C. */
export const ct_from_enthalpy = bind("ctFromEnthalpy");
/** First CT derivatives at zero sea pressure. @customfunction CT_FIRST_DERIVATIVES
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param pt Potential temperature at sea pressure zero, degrees C (ITS-90), finite.
 * @returns One row: CT_SA in K/(g/kg), CT_pt in K/K. */
export function ct_first_derivatives(sa: number, pt: number): number[] {
  return call(() => engine().f64.ctFirstDerivatives(sa, pt));
}
/** First CT derivatives from in-situ temperature. @customfunction CT_FIRST_DERIVATIVES_WRT_T
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns One row: CT_SA per g/kg, CT_t per K, CT_p per Pa. */
export function ct_first_derivatives_wrt_t(sa: number, t: number, p: number): number[] {
  return call(() => engine().f64.ctFirstDerivativesWrtT(sa, t, p));
}
/** First potential-temperature derivatives. @customfunction PT_FIRST_DERIVATIVES
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param ct Conservative Temperature, degrees C, finite.
 * @returns One row: pt_SA in K/(g/kg), pt_CT in K/K. */
export function pt_first_derivatives(sa: number, ct: number): number[] {
  return call(() => engine().f64.ptFirstDerivatives(sa, ct));
}
/** Potential density anomaly at 1000 dbar. @customfunction SIGMA1
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param ct Conservative Temperature, degrees C, finite.
 * @returns kg/m^3. */
export const sigma1 = bind("sigma1");
/** Potential density anomaly at 2000 dbar. @customfunction SIGMA2
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param ct Conservative Temperature, degrees C, finite.
 * @returns kg/m^3. */
export const sigma2 = bind("sigma2");
/** Potential density anomaly at 3000 dbar. @customfunction SIGMA3
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param ct Conservative Temperature, degrees C, finite.
 * @returns kg/m^3. */
export const sigma3 = bind("sigma3");
/** Potential density anomaly at 4000 dbar. @customfunction SIGMA4
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param ct Conservative Temperature, degrees C, finite.
 * @returns kg/m^3. */
export const sigma4 = bind("sigma4");
/** Coriolis parameter. @customfunction CORIOLIS
 * @param lat Latitude, degrees north, finite, -90 to 90.
 * @returns 1/s. */
export const coriolis = bind("coriolis");
/** Geostrophic velocity between two stations. @customfunction GEOSTROPHIC_VELOCITY
 * @param strf_a Streamfunction at the first station, m^2/s^2, finite.
 * @param strf_b Streamfunction at the second station, m^2/s^2, finite.
 * @param distance Distance between the stations, m, finite and greater than 0.
 * @param lat Latitude, degrees north, finite, -90 to 90 and not 0.
 * @returns m/s. */
export const geostrophic_velocity = bind("geostrophicVelocity");
/** Ratios of adiabatic change of seawater with frazil ice. @customfunction FRAZIL_RATIOS_ADIABATIC
 * @param sa Absolute Salinity of the seawater, g/kg, finite and at least 0.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @param w_ih Mass fraction of ice, unitless.
 * @returns One row: dSA/dCT in (g/kg)/K, dSA/dP in (g/kg)/Pa, dCT/dP in K/Pa. */
export function frazil_ratios_adiabatic(sa: number, p: number, w_ih: number): number[][] {
  return call(() => [engine().f64.frazilRatiosAdiabatic(sa, p, w_ih)]);
}
/** Seawater and frazil ice from the bulk enthalpy. @customfunction FRAZIL_PROPERTIES
 * @param sa_bulk Absolute Salinity of the mixture, g/kg, finite and at least 0.
 * @param h_bulk Specific enthalpy of the mixture, J/kg, finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns One row: SA in g/kg, CT in degrees C, ice mass fraction. */
export function frazil_properties(sa_bulk: number, h_bulk: number, p: number): number[][] {
  return call(() => [engine().f64.frazilProperties(sa_bulk, h_bulk, p)]);
}
/** Seawater and frazil ice from the bulk potential enthalpy. @customfunction FRAZIL_PROPERTIES_POTENTIAL
 * @param sa_bulk Absolute Salinity of the mixture, g/kg, finite and at least 0.
 * @param h_pot_bulk Potential enthalpy of the mixture, J/kg, finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns One row: SA in g/kg, CT in degrees C, ice mass fraction. */
export function frazil_properties_potential(
  sa_bulk: number,
  h_pot_bulk: number,
  p: number,
): number[][] {
  return call(() => [engine().f64.frazilPropertiesPotential(sa_bulk, h_pot_bulk, p)]);
}
function column(values: Float64Array): number[][] {
  return Array.from(values, (value): number[] => [value]);
}
/** Dynamic height anomaly of a profile. @customfunction GEO_STRF_DYN_HEIGHT_TRAPZ
 * @param sa Absolute Salinity range, g/kg, finite and at least 0; at least two bottles.
 * @param ct Conservative Temperature range, degrees C, finite; same length as sa.
 * @param p Sea pressure range, dbar, finite, nonnegative and strictly increasing; same length as sa.
 * @param p_ref Reference sea pressure, dbar, finite and within the pressure range.
 * @returns One column in bottle order, m^2/s^2; ranges read row by row. */
export function geo_strf_dyn_height_trapz(
  sa: number[][],
  ct: number[][],
  p: number[][],
  p_ref: number,
): number[][] {
  return call(() =>
    column(engine().f64.geoStrfDynHeightTrapz(sa.flat(), ct.flat(), p.flat(), p_ref)),
  );
}
/** Montgomery streamfunction of a profile. @customfunction GEO_STRF_MONTGOMERY_TRAPZ
 * @param sa Absolute Salinity range, g/kg, finite and at least 0; at least two bottles.
 * @param ct Conservative Temperature range, degrees C, finite; same length as sa.
 * @param p Sea pressure range, dbar, finite, nonnegative and strictly increasing; same length as sa.
 * @param p_ref Reference sea pressure, dbar, finite and within the pressure range.
 * @returns One column in bottle order, m^2/s^2; ranges read row by row. */
export function geo_strf_montgomery_trapz(
  sa: number[][],
  ct: number[][],
  p: number[][],
  p_ref: number,
): number[][] {
  return call(() =>
    column(engine().f64.geoStrfMontgomeryTrapz(sa.flat(), ct.flat(), p.flat(), p_ref)),
  );
}
/** Ratio of thermal expansion to saline contraction. @customfunction ALPHA_ON_BETA
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param ct Conservative Temperature, degrees C, finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns alpha/beta in (g/kg)/K. */
export const alpha_on_beta = bind("alphaOnBeta");
/** Conservative Temperature at freezing of air-saturated seawater. @customfunction CT_FREEZING_AIR
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @param saturation_fraction Air saturation fraction, unitless, 0 to 1.
 * @returns Degrees C. */
export const ct_freezing_air = bind("ctFreezingAir");
/** Conservative Temperature of maximum density. @customfunction CT_MAXDENSITY
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns Degrees C. */
export const ct_maxdensity = bind("ctMaxdensity");
/** Dynamic enthalpy of seawater. @customfunction DYNAMIC_ENTHALPY
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param ct Conservative Temperature, degrees C, finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/kg. */
export const dynamic_enthalpy = bind("dynamicEnthalpy");
/** Latent heat of melting of ice into seawater. @customfunction LATENTHEAT_MELTING
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/kg. */
export const latentheat_melting = bind("latentheatMelting");
/** SA to CT ratio at equilibrium of melting ice. @customfunction MELTING_ICE_EQUILIBRIUM_SA_CT_RATIO
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns (g/kg)/K. */
export const melting_ice_equilibrium_sa_ct_ratio = bind("meltingIceEquilibriumSaCtRatio");
/** SA to CT ratio of seawater after melting ice. @customfunction MELTING_ICE_SA_CT_RATIO
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param ct Conservative Temperature, degrees C, finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @param t_ih Temperature of the ice, degrees C, finite.
 * @returns (g/kg)/K. */
export const melting_ice_sa_ct_ratio = bind("meltingIceSaCtRatio");
/** Potential enthalpy of ice at freezing. @customfunction POT_ENTHALPY_ICE_FREEZING
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/kg. */
export const pot_enthalpy_ice_freezing = bind("potEnthalpyIceFreezing");
/** Sea pressure at which seawater freezes. @customfunction PRESSURE_FREEZING_CT
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param ct Conservative Temperature, degrees C, finite.
 * @returns dbar. */
export const pressure_freezing_ct = bind("pressureFreezingCt");
/** Absolute Salinity at freezing from CT. @customfunction SA_FREEZING_FROM_CT
 * @param ct Conservative Temperature, degrees C, finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns g/kg. */
export const sa_freezing_from_ct = bind("saFreezingFromCt");
/** Absolute Salinity at freezing from in-situ temperature. @customfunction SA_FREEZING_FROM_T
 * @param t In-situ temperature, degrees C (ITS-90), finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns g/kg. */
export const sa_freezing_from_t = bind("saFreezingFromT");
/** Absolute Salinity from in-situ density. @customfunction SA_FROM_RHO
 * @param rho In-situ density, kg/m^3, finite.
 * @param ct Conservative Temperature, degrees C, finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns g/kg. */
export const sa_from_rho = bind("saFromRho");
/** Specific volume anomaly from standard ocean. @customfunction SPECVOL_ANOM_STANDARD
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param ct Conservative Temperature, degrees C, finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns m^3/kg. */
export const specvol_anom_standard = bind("specvolAnomStandard");
/** Stability ratio of two bottles. @customfunction STABILITY_RATIO
 * @param sa1 Absolute Salinity, g/kg, finite and at least 0.
 * @param ct1 Conservative Temperature, degrees C, finite.
 * @param p1 Sea pressure, dbar, finite and at least 0.
 * @param sa2 Absolute Salinity, g/kg, finite and at least 0.
 * @param ct2 Conservative Temperature, degrees C, finite.
 * @param p2 Sea pressure, dbar, finite and at least 0.
 * @returns Unitless. */
export const stability_ratio = bind("stabilityRatio");
/** In-situ freezing temperature of air-saturated seawater. @customfunction T_FREEZING_AIR
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @param saturation_fraction Air saturation fraction, unitless, 0 to 1.
 * @returns Degrees C. */
export const t_freezing_air = bind("tFreezingAir");
/** Derivative of freezing temperature with pressure. @customfunction T_FREEZING_DP
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns K/dbar. */
export const t_freezing_dp = bind("tFreezingDp");
/** Derivative of freezing temperature with salinity. @customfunction T_FREEZING_DSA
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns K/(g/kg). */
export const t_freezing_dsa = bind("tFreezingDsa");
/** Turner angle of two bottles. @customfunction TURNER_ANGLE
 * @param sa1 Absolute Salinity, g/kg, finite and at least 0.
 * @param ct1 Conservative Temperature, degrees C, finite.
 * @param p1 Sea pressure, dbar, finite and at least 0.
 * @param sa2 Absolute Salinity, g/kg, finite and at least 0.
 * @param ct2 Conservative Temperature, degrees C, finite.
 * @param p2 Sea pressure, dbar, finite and at least 0.
 * @returns Degrees. */
export const turner_angle = bind("turnerAngle");
/** First derivatives of freezing CT. @customfunction CT_FREEZING_FIRST_DERIVATIVES
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns One row: dCT/dSA in K/(g/kg), dCT/dP in K/Pa. */
export function ct_freezing_first_derivatives(sa: number, p: number): number[][] {
  return call(() => [engine().f64.ctFreezingFirstDerivatives(sa, p)]);
}
/** Seawater after melting ice into it. @customfunction MELTING_ICE_INTO_SEAWATER
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param ct Conservative Temperature, degrees C, finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @param w_ih Mass fraction of ice, unitless.
 * @param t_ih Temperature of the ice, degrees C, finite.
 * @returns One row: SA in g/kg, CT in degrees C. */
export function melting_ice_into_seawater(
  sa: number,
  ct: number,
  p: number,
  w_ih: number,
  t_ih: number,
): number[][] {
  return call(() => [engine().f64.meltingIceIntoSeawater(sa, ct, p, w_ih, t_ih)]);
}
/** Turner angle and density ratio of a profile. @customfunction TURNER_PROFILE
 * @param sa Absolute Salinity range, g/kg.
 * @param ct Conservative Temperature range, degrees C.
 * @param p Sea pressure range, dbar.
 * @returns Three columns: Tu in degrees, Rsubrho unitless, p_mid in dbar; ranges read row by row. */
export function turner_profile(sa: number[][], ct: number[][], p: number[][]): number[][] {
  return call(() => {
    const result = engine().f64.turnerProfile(sa.flat(), ct.flat(), p.flat());
    return Array.from(result.tu, (value, index): number[] => [
      value,
      result.rsubrho[index] ?? NaN,
      result.pMid[index] ?? NaN,
    ]);
  });
}

/** Specific internal energy from Conservative Temperature. @customfunction INTERNAL_ENERGY
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param ct Conservative Temperature, degrees C, finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns J/kg. */
export function internal_energy(sa: number, ct: number, p: number): number {
  return call(() => {
    const f64 = engine().f64;
    return f64.internalEnergyT(sa, f64.tFromCt(sa, ct, p), p);
  });
}

/** Isentropic compressibility from Conservative Temperature. @customfunction KAPPA
 * @param sa Absolute Salinity, g/kg, finite and at least 0.
 * @param ct Conservative Temperature, degrees C, finite.
 * @param p Sea pressure, dbar, finite and at least 0.
 * @returns 1/Pa. */
export function kappa(sa: number, ct: number, p: number): number {
  return call(() => {
    const f64 = engine().f64;
    return f64.kappaT(sa, f64.tFromCt(sa, ct, p), p);
  });
}
