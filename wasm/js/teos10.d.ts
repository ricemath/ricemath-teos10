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
export interface Functions {
  entropyIce(t: number, p: number): number;
  enthalpyIce(t: number, p: number): number;
  internalEnergyIce(t: number, p: number): number;
  cpIce(t: number, p: number): number;
  specvolIce(t: number, p: number): number;
  alphaWrtTIce(t: number, p: number): number;
  kappaTIce(t: number, p: number): number;
  pt0FromTIce(t: number, p: number): number;
  kappaIce(t: number, p: number): number;
  soundSpeedIce(t: number, p: number): number;
  adiabaticLapseRateIce(t: number, p: number): number;
  pressureCoefficientIce(t: number, p: number): number;
  helmholtzEnergyIce(t: number, p: number): number;
  chemPotentialWaterIce(t: number, p: number): number;
  ptFromTIce(t: number, p: number, pRef: number): number;
  tFromPt0Ice(pt0: number, p: number): number;

  call(name: string, args: number[]): Float64Array;
  srFromSp(sp: number): number;
  spFromSr(sr: number): number;
  saFromSp(sp: number, deltaSa: number): number;
  spFromSa(sa: number, deltaSa: number): number;
  ptFromT(sa: number, t: number, p: number, pRef: number): number;
  pt0FromT(sa: number, t: number, p: number): number;
  rhoT(sa: number, t: number, p: number): number;
  specvolT(sa: number, t: number, p: number): number;
  alphaWrtT(sa: number, t: number, p: number): number;
  betaConstT(sa: number, t: number, p: number): number;
  kappaT(sa: number, t: number, p: number): number;
  kappaConstT(sa: number, t: number, p: number): number;
  soundSpeedT(sa: number, t: number, p: number): number;
  gibbs(ns: number, nt: number, np: number, sa: number, t: number, p: number): number;
  potEnthalpyFromPt(sa: number, pt: number): number;
  ctFromPt(sa: number, pt: number): number;
  ptFromCt(sa: number, ct: number): number;
  ctFromT(sa: number, t: number, p: number): number;
  tFromCt(sa: number, ct: number, p: number): number;
  rho(sa: number, ct: number, p: number): number;
  specvol(sa: number, ct: number, p: number): number;
  alpha(sa: number, ct: number, p: number): number;
  beta(sa: number, ct: number, p: number): number;
  soundSpeed(sa: number, ct: number, p: number): number;
  sigma0(sa: number, ct: number): number;
  sigma1(sa: number, ct: number): number;
  sigma2(sa: number, ct: number): number;
  sigma3(sa: number, ct: number): number;
  sigma4(sa: number, ct: number): number;
  entropyFromPt(sa: number, pt: number): number;
  ptFromEntropy(sa: number, entropy: number): number;
  entropyFromCt(sa: number, ct: number): number;
  ctFromEntropy(sa: number, entropy: number): number;
  ctFromEnthalpy(sa: number, h: number, p: number): number;
  ctFirstDerivatives(sa: number, pt: number): number[];
  ctFirstDerivativesWrtT(sa: number, t: number, p: number): number[];
  ptFirstDerivatives(sa: number, ct: number): number[];
  entropyT(sa: number, t: number, p: number): number;
  enthalpyT(sa: number, t: number, p: number): number;
  internalEnergyT(sa: number, t: number, p: number): number;
  cpT(sa: number, t: number, p: number): number;
  chemPotentialWaterT(sa: number, t: number, p: number): number;
  chemPotentialRelativeT(sa: number, t: number, p: number): number;
  dilutionCoefficientT(sa: number, t: number, p: number): number;
  tFreezing(sa: number, p: number): number;
  ctFreezing(sa: number, p: number): number;
  rhoIce(t: number, p: number): number;
  nSquared(sa1: number, ct1: number, p1: number, sa2: number, ct2: number, p2: number, grav: number): number;
  gibbsIce(nt: number, np: number, t: number, p: number): number;
  nSquaredProfile(sa: ArrayLike<number>, ct: ArrayLike<number>, p: ArrayLike<number>, grav: number): Profile;
  coriolis(lat: number): number;
  geostrophicVelocity(strfA: number, strfB: number, distance: number, lat: number): number;
  frazilRatiosAdiabatic(sa: number, p: number, wIh: number): number[];
  frazilProperties(saBulk: number, hBulk: number, p: number): number[];
  frazilPropertiesPotential(saBulk: number, hPotBulk: number, p: number): number[];
  geoStrfDynHeightTrapz(sa: ArrayLike<number>, ct: ArrayLike<number>, p: ArrayLike<number>, pRef: number): Float64Array;
  geoStrfMontgomeryTrapz(sa: ArrayLike<number>, ct: ArrayLike<number>, p: ArrayLike<number>, pRef: number): Float64Array;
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
