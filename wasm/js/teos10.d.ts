import type { ExactInput, NumberForms, Ratio } from "./number-forms.js";
export type { ExactInput, NumberForms, Ratio };

/** Status kinds shared with the WebAssembly module. */
export declare const KIND: Readonly<{ OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NO_CONVERGENCE: 3; NULL_POINTER: 4; PANIC: 5; UNKNOWN_ERROR: 6; BAD_CALL: 100 }>;
export declare class Teos10Error extends Error {
  name: string;
  code: number;
  kind: number;
  kindName: string;
  position: number;
  field: string;
  reason: string;
  constructor(code: number, kindName: string, field?: string, reason?: string);
}
export interface Profile { n2: Float64Array; pMid: Float64Array; }
export interface TurnerProfile { tu: Float64Array; rsubrho: Float64Array; pMid: Float64Array; }
/** A measured number: a value and its standard deviation, in the unit of the value. */
export interface Measured { value: number; stdDev: number; }
/** The result of a function with one output, from measured inputs. Inputs count as independent. */
export interface UncertainResult {
  value: number | null;
  stdDev: number | null;
  gradient: number[] | null;
  warnings: string[];
  unavailable: Record<string, string>;
}
/** The result of a function with several outputs: a list for each field, null for an unavailable output. */
export interface UncertainResults {
  value: Array<number | null>;
  stdDev: Array<number | null>;
  gradient: Array<number[] | null>;
  warnings: string[];
  unavailable: Record<string, string>;
}
/** The result of a bulk call: one value and one status code (0 for a good row) for each row. */
export interface BulkResult {
  values: Float64Array;
  status: Int32Array;
  /** Present when the call had an options object with `statistics`. */
  statistics?: BulkStatistics;
}
/** The row of the smallest or the largest value. */
export interface BulkExtreme { row: number; value: number }
/** The statistics of the results of a bulk call, calculated in the module. A failed row is counted and left out of the rest. */
export interface BulkSummary {
  count: number;
  failed: number;
  mean: number;
  /** The sum of the squares of the differences from the mean. */
  m2: number;
  variance: number;
  min: BulkExtreme | null;
  max: BulkExtreme | null;
}
export interface BulkStatistics extends BulkSummary {
  limits: Array<{ limit: number; below: number; atOrAbove: number }>;
  histogram: { low: number; high: number; below: number; above: number; counts: number[] } | null;
  groups: BulkSummary[];
  /** The row number of the next row of the file: use it as `firstRow` of the next chunk. */
  nextRow: number;
}
/** What to calculate; all parts are optional. */
export interface BulkStatisticsRequest {
  limits?: ArrayLike<number>;
  histogram?: { low: number; high: number; bins: number };
  /** The group number of each row of the whole file, with the number of groups in `groupCount`. */
  groups?: ArrayLike<number>;
  groupCount?: number;
  /** The row number of row 0 of this call (default 0). */
  firstRow?: number;
}
/** The options object: the last argument of the bulk call. */
export interface BulkOptions {
  statistics?: true | BulkStatisticsRequest;
  /** false: do not store the result column and the status codes (default true). */
  values?: boolean;
}
export interface Functions extends NumberForms {
  entropyIce(t: number, p: number): number;
  entropyIce(t: number | Measured, p: number | Measured): UncertainResult;
  enthalpyIce(t: number, p: number): number;
  enthalpyIce(t: number | Measured, p: number | Measured): UncertainResult;
  internalEnergyIce(t: number, p: number): number;
  internalEnergyIce(t: number | Measured, p: number | Measured): UncertainResult;
  cpIce(t: number, p: number): number;
  cpIce(t: number | Measured, p: number | Measured): UncertainResult;
  specvolIce(t: number, p: number): number;
  specvolIce(t: number | Measured, p: number | Measured): UncertainResult;
  alphaWrtTIce(t: number, p: number): number;
  alphaWrtTIce(t: number | Measured, p: number | Measured): UncertainResult;
  kappaTIce(t: number, p: number): number;
  kappaTIce(t: number | Measured, p: number | Measured): UncertainResult;
  pt0FromTIce(t: number, p: number): number;
  pt0FromTIce(t: number | Measured, p: number | Measured): UncertainResult;
  kappaIce(t: number, p: number): number;
  kappaIce(t: number | Measured, p: number | Measured): UncertainResult;
  soundSpeedIce(t: number, p: number): number;
  soundSpeedIce(t: number | Measured, p: number | Measured): UncertainResult;
  adiabaticLapseRateIce(t: number, p: number): number;
  adiabaticLapseRateIce(t: number | Measured, p: number | Measured): UncertainResult;
  pressureCoefficientIce(t: number, p: number): number;
  pressureCoefficientIce(t: number | Measured, p: number | Measured): UncertainResult;
  helmholtzEnergyIce(t: number, p: number): number;
  helmholtzEnergyIce(t: number | Measured, p: number | Measured): UncertainResult;
  chemPotentialWaterIce(t: number, p: number): number;
  chemPotentialWaterIce(t: number | Measured, p: number | Measured): UncertainResult;
  ptFromTIce(t: number, p: number, pRef: number): number;
  ptFromTIce(t: number | Measured, p: number | Measured, pRef: number | Measured): UncertainResult;
  tFromPt0Ice(pt0: number, p: number): number;
  tFromPt0Ice(pt0: number | Measured, p: number | Measured): UncertainResult;

  call(name: string, args: number[]): Float64Array;
  bulk(name: string, ...columns: ArrayLike<number>[]): BulkResult;
  bulk(name: string, ...columnsAndOptions: Array<ArrayLike<number> | BulkOptions>): BulkResult;
  mergeBulkStatistics(a: BulkStatistics, b: BulkStatistics): BulkStatistics;
  srFromSp(sp: number): number;
  srFromSp(sp: number | Measured): UncertainResult;
  spFromSr(sr: number): number;
  spFromSr(sr: number | Measured): UncertainResult;
  saFromSp(sp: number, deltaSa: number): number;
  saFromSp(sp: number | Measured, deltaSa: number | Measured): UncertainResult;
  spFromSa(sa: number, deltaSa: number): number;
  spFromSa(sa: number | Measured, deltaSa: number | Measured): UncertainResult;
  ptFromT(sa: number, t: number, p: number, pRef: number): number;
  ptFromT(sa: number | Measured, t: number | Measured, p: number | Measured, pRef: number | Measured): UncertainResult;
  pt0FromT(sa: number, t: number, p: number): number;
  pt0FromT(sa: number | Measured, t: number | Measured, p: number | Measured): UncertainResult;
  rhoT(sa: number, t: number, p: number): number;
  rhoT(sa: number | Measured, t: number | Measured, p: number | Measured): UncertainResult;
  specvolT(sa: number, t: number, p: number): number;
  specvolT(sa: number | Measured, t: number | Measured, p: number | Measured): UncertainResult;
  alphaWrtT(sa: number, t: number, p: number): number;
  alphaWrtT(sa: number | Measured, t: number | Measured, p: number | Measured): UncertainResult;
  betaConstT(sa: number, t: number, p: number): number;
  betaConstT(sa: number | Measured, t: number | Measured, p: number | Measured): UncertainResult;
  kappaT(sa: number, t: number, p: number): number;
  kappaT(sa: number | Measured, t: number | Measured, p: number | Measured): UncertainResult;
  kappaConstT(sa: number, t: number, p: number): number;
  kappaConstT(sa: number | Measured, t: number | Measured, p: number | Measured): UncertainResult;
  soundSpeedT(sa: number, t: number, p: number): number;
  soundSpeedT(sa: number | Measured, t: number | Measured, p: number | Measured): UncertainResult;
  gibbs(ns: number, nt: number, np: number, sa: number, t: number, p: number): number;
  gibbs(ns: number, nt: number, np: number, sa: number | Measured, t: number | Measured, p: number | Measured): UncertainResult;
  potEnthalpyFromPt(sa: number, pt: number): number;
  potEnthalpyFromPt(sa: number | Measured, pt: number | Measured): UncertainResult;
  ctFromPt(sa: number, pt: number): number;
  ctFromPt(sa: number | Measured, pt: number | Measured): UncertainResult;
  ptFromCt(sa: number, ct: number): number;
  ptFromCt(sa: number | Measured, ct: number | Measured): UncertainResult;
  ctFromT(sa: number, t: number, p: number): number;
  ctFromT(sa: number | Measured, t: number | Measured, p: number | Measured): UncertainResult;
  tFromCt(sa: number, ct: number, p: number): number;
  tFromCt(sa: number | Measured, ct: number | Measured, p: number | Measured): UncertainResult;
  rho(sa: number, ct: number, p: number): number;
  rho(sa: number | Measured, ct: number | Measured, p: number | Measured): UncertainResult;
  specvol(sa: number, ct: number, p: number): number;
  specvol(sa: number | Measured, ct: number | Measured, p: number | Measured): UncertainResult;
  alpha(sa: number, ct: number, p: number): number;
  alpha(sa: number | Measured, ct: number | Measured, p: number | Measured): UncertainResult;
  beta(sa: number, ct: number, p: number): number;
  beta(sa: number | Measured, ct: number | Measured, p: number | Measured): UncertainResult;
  soundSpeed(sa: number, ct: number, p: number): number;
  soundSpeed(sa: number | Measured, ct: number | Measured, p: number | Measured): UncertainResult;
  sigma0(sa: number, ct: number): number;
  sigma0(sa: number | Measured, ct: number | Measured): UncertainResult;
  sigma1(sa: number, ct: number): number;
  sigma1(sa: number | Measured, ct: number | Measured): UncertainResult;
  sigma2(sa: number, ct: number): number;
  sigma2(sa: number | Measured, ct: number | Measured): UncertainResult;
  sigma3(sa: number, ct: number): number;
  sigma3(sa: number | Measured, ct: number | Measured): UncertainResult;
  sigma4(sa: number, ct: number): number;
  sigma4(sa: number | Measured, ct: number | Measured): UncertainResult;
  entropyFromPt(sa: number, pt: number): number;
  entropyFromPt(sa: number | Measured, pt: number | Measured): UncertainResult;
  ptFromEntropy(sa: number, entropy: number): number;
  ptFromEntropy(sa: number | Measured, entropy: number | Measured): UncertainResult;
  entropyFromCt(sa: number, ct: number): number;
  entropyFromCt(sa: number | Measured, ct: number | Measured): UncertainResult;
  ctFromEntropy(sa: number, entropy: number): number;
  ctFromEntropy(sa: number | Measured, entropy: number | Measured): UncertainResult;
  ctFromEnthalpy(sa: number, h: number, p: number): number;
  ctFromEnthalpy(sa: number | Measured, h: number | Measured, p: number | Measured): UncertainResult;
  ctFirstDerivatives(sa: number, pt: number): number[];
  ctFirstDerivatives(sa: number | Measured, pt: number | Measured): UncertainResults;
  ctFirstDerivativesWrtT(sa: number, t: number, p: number): number[];
  ctFirstDerivativesWrtT(sa: number | Measured, t: number | Measured, p: number | Measured): UncertainResults;
  ptFirstDerivatives(sa: number, ct: number): number[];
  ptFirstDerivatives(sa: number | Measured, ct: number | Measured): UncertainResults;
  entropyT(sa: number, t: number, p: number): number;
  entropyT(sa: number | Measured, t: number | Measured, p: number | Measured): UncertainResult;
  enthalpyT(sa: number, t: number, p: number): number;
  enthalpyT(sa: number | Measured, t: number | Measured, p: number | Measured): UncertainResult;
  internalEnergyT(sa: number, t: number, p: number): number;
  internalEnergyT(sa: number | Measured, t: number | Measured, p: number | Measured): UncertainResult;
  cpT(sa: number, t: number, p: number): number;
  cpT(sa: number | Measured, t: number | Measured, p: number | Measured): UncertainResult;
  chemPotentialWaterT(sa: number, t: number, p: number): number;
  chemPotentialWaterT(sa: number | Measured, t: number | Measured, p: number | Measured): UncertainResult;
  chemPotentialRelativeT(sa: number, t: number, p: number): number;
  chemPotentialRelativeT(sa: number | Measured, t: number | Measured, p: number | Measured): UncertainResult;
  dilutionCoefficientT(sa: number, t: number, p: number): number;
  dilutionCoefficientT(sa: number | Measured, t: number | Measured, p: number | Measured): UncertainResult;
  tFreezing(sa: number, p: number): number;
  tFreezing(sa: number | Measured, p: number | Measured): UncertainResult;
  ctFreezing(sa: number, p: number): number;
  ctFreezing(sa: number | Measured, p: number | Measured): UncertainResult;
  rhoIce(t: number, p: number): number;
  rhoIce(t: number | Measured, p: number | Measured): UncertainResult;
  nSquared(sa1: number, ct1: number, p1: number, sa2: number, ct2: number, p2: number, grav: number): number;
  nSquared(sa1: number | Measured, ct1: number | Measured, p1: number | Measured, sa2: number | Measured, ct2: number | Measured, p2: number | Measured, grav: number | Measured): UncertainResult;
  gibbsIce(nt: number, np: number, t: number, p: number): number;
  gibbsIce(nt: number, np: number, t: number | Measured, p: number | Measured): UncertainResult;
  nSquaredProfile(sa: ArrayLike<number>, ct: ArrayLike<number>, p: ArrayLike<number>, grav: number): Profile;
  coriolis(lat: number): number;
  coriolis(lat: number | Measured): UncertainResult;
  geostrophicVelocity(strfA: number, strfB: number, distance: number, lat: number): number;
  geostrophicVelocity(strfA: number | Measured, strfB: number | Measured, distance: number | Measured, lat: number | Measured): UncertainResult;
  frazilRatiosAdiabatic(sa: number, p: number, wIh: number): number[];
  frazilRatiosAdiabatic(sa: number | Measured, p: number | Measured, wIh: number | Measured): UncertainResults;
  frazilProperties(saBulk: number, hBulk: number, p: number): number[];
  frazilProperties(saBulk: number | Measured, hBulk: number | Measured, p: number | Measured): UncertainResults;
  frazilPropertiesPotential(saBulk: number, hPotBulk: number, p: number): number[];
  frazilPropertiesPotential(saBulk: number | Measured, hPotBulk: number | Measured, p: number | Measured): UncertainResults;
  geoStrfDynHeightTrapz(sa: ArrayLike<number>, ct: ArrayLike<number>, p: ArrayLike<number>, pRef: number): Float64Array;
  geoStrfMontgomeryTrapz(sa: ArrayLike<number>, ct: ArrayLike<number>, p: ArrayLike<number>, pRef: number): Float64Array;
  alphaOnBeta(sa: number, ct: number, p: number): number;
  alphaOnBeta(sa: number | Measured, ct: number | Measured, p: number | Measured): UncertainResult;
  ctFreezingAir(sa: number, p: number, saturationFraction: number): number;
  ctFreezingAir(sa: number | Measured, p: number | Measured, saturationFraction: number | Measured): UncertainResult;
  ctMaxdensity(sa: number, p: number): number;
  ctMaxdensity(sa: number | Measured, p: number | Measured): UncertainResult;
  dynamicEnthalpy(sa: number, ct: number, p: number): number;
  dynamicEnthalpy(sa: number | Measured, ct: number | Measured, p: number | Measured): UncertainResult;
  latentheatMelting(sa: number, p: number): number;
  latentheatMelting(sa: number | Measured, p: number | Measured): UncertainResult;
  meltingIceEquilibriumSaCtRatio(sa: number, p: number): number;
  meltingIceEquilibriumSaCtRatio(sa: number | Measured, p: number | Measured): UncertainResult;
  meltingIceSaCtRatio(sa: number, ct: number, p: number, tIh: number): number;
  meltingIceSaCtRatio(sa: number | Measured, ct: number | Measured, p: number | Measured, tIh: number | Measured): UncertainResult;
  potEnthalpyIceFreezing(sa: number, p: number): number;
  potEnthalpyIceFreezing(sa: number | Measured, p: number | Measured): UncertainResult;
  pressureFreezingCt(sa: number, ct: number): number;
  pressureFreezingCt(sa: number | Measured, ct: number | Measured): UncertainResult;
  saFreezingFromCt(ct: number, p: number): number;
  saFreezingFromCt(ct: number | Measured, p: number | Measured): UncertainResult;
  saFreezingFromT(t: number, p: number): number;
  saFreezingFromT(t: number | Measured, p: number | Measured): UncertainResult;
  saFromRho(rho: number, ct: number, p: number): number;
  saFromRho(rho: number | Measured, ct: number | Measured, p: number | Measured): UncertainResult;
  specvolAnomStandard(sa: number, ct: number, p: number): number;
  specvolAnomStandard(sa: number | Measured, ct: number | Measured, p: number | Measured): UncertainResult;
  stabilityRatio(sa1: number, ct1: number, p1: number, sa2: number, ct2: number, p2: number): number;
  stabilityRatio(sa1: number | Measured, ct1: number | Measured, p1: number | Measured, sa2: number | Measured, ct2: number | Measured, p2: number | Measured): UncertainResult;
  tFreezingAir(sa: number, p: number, saturationFraction: number): number;
  tFreezingAir(sa: number | Measured, p: number | Measured, saturationFraction: number | Measured): UncertainResult;
  tFreezingDp(sa: number, p: number): number;
  tFreezingDp(sa: number | Measured, p: number | Measured): UncertainResult;
  tFreezingDsa(sa: number, p: number): number;
  tFreezingDsa(sa: number | Measured, p: number | Measured): UncertainResult;
  turnerAngle(sa1: number, ct1: number, p1: number, sa2: number, ct2: number, p2: number): number;
  turnerAngle(sa1: number | Measured, ct1: number | Measured, p1: number | Measured, sa2: number | Measured, ct2: number | Measured, p2: number | Measured): UncertainResult;
  ctFreezingFirstDerivatives(sa: number, p: number): number[];
  ctFreezingFirstDerivatives(sa: number | Measured, p: number | Measured): UncertainResults;
  meltingIceIntoSeawater(sa: number, ct: number, p: number, wIh: number, tIh: number): number[];
  meltingIceIntoSeawater(sa: number | Measured, ct: number | Measured, p: number | Measured, wIh: number | Measured, tIh: number | Measured): UncertainResults;
  turnerProfile(sa: ArrayLike<number>, ct: ArrayLike<number>, p: ArrayLike<number>): TurnerProfile;
}
export interface Teos10 {
  version: string;
  exports: WebAssembly.Exports;
  functionNames: readonly string[];
  f64: Functions;
  f32: Functions;
}
/** Load the given bytes or module; with no argument, the teos10.wasm file packaged next to teos10.js. */
export declare function load(source?: BufferSource | WebAssembly.Module): Promise<Teos10>;
