import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/teos10.js";
import { engine, setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits } from "./lib/fixtures.ts";

const path = process.env.RICEMATH_TEOS10_WASM;
assert.ok(path, "RICEMATH_TEOS10_WASM must name the wasm module");
setEngine(await load(await readFile(path)));

function same(actual: number, expected: number, label: string): void {
  assert.equal(bits(actual), bits(expected), label);
}

function sameRow(actual: readonly number[], expected: readonly number[], label: string): void {
  assert.equal(actual.length, expected.length, label);
  for (const [index, value] of actual.entries()) {
    const want = expected[index];
    assert.ok(want !== undefined, label);
    same(value, want, `${label} ${String(index)}`);
  }
}

await test("Given two valid states, when potential functions run, then bits match the wrapper", (): void => {
  const f64 = engine().f64;
  same(functions.pt_from_t(35, 10, 1000, 0), f64.ptFromT(35, 10, 1000, 0), "pt_from_t surface");
  same(functions.pt_from_t(0, 0, 0, 1000), f64.ptFromT(0, 0, 0, 1000), "pt_from_t pure");
  same(functions.pt0_from_t(35, 10, 1000), f64.pt0FromT(35, 10, 1000), "pt0_from_t");
  same(functions.pt0_from_t(0, 0, 0), f64.pt0FromT(0, 0, 0), "pt0_from_t pure");
});

await test("Given two valid states, when salinity functions run, then bits match the wrapper", (): void => {
  const f64 = engine().f64;
  same(functions.sr_from_sp(35), f64.srFromSp(35), "sr_from_sp");
  same(functions.sr_from_sp(0), f64.srFromSp(0), "sr_from_sp zero");
  same(functions.sp_from_sr(35), f64.spFromSr(35), "sp_from_sr");
  same(functions.sp_from_sr(0), f64.spFromSr(0), "sp_from_sr zero");
  same(functions.sa_from_sp(35, 0), f64.saFromSp(35, 0), "sa_from_sp");
  same(functions.sa_from_sp(35, -0.1), f64.saFromSp(35, -0.1), "sa_from_sp anomaly");
  same(functions.sp_from_sa(35, 0), f64.spFromSa(35, 0), "sp_from_sa");
  same(functions.sp_from_sa(40, 0.5), f64.spFromSa(40, 0.5), "sp_from_sa anomaly");
});

await test("Given two valid states, when conservative functions run, then bits match the wrapper", (): void => {
  const f64 = engine().f64;
  same(
    functions.pot_enthalpy_from_pt(35, 10),
    f64.potEnthalpyFromPt(35, 10),
    "pot_enthalpy_from_pt",
  );
  same(
    functions.pot_enthalpy_from_pt(0, 0),
    f64.potEnthalpyFromPt(0, 0),
    "pot_enthalpy_from_pt pure",
  );
  same(functions.ct_from_pt(35, 10), f64.ctFromPt(35, 10), "ct_from_pt");
  same(functions.ct_from_pt(0, 0), f64.ctFromPt(0, 0), "ct_from_pt pure");
  same(functions.pt_from_ct(35, 10), f64.ptFromCt(35, 10), "pt_from_ct");
  same(functions.pt_from_ct(0, 0), f64.ptFromCt(0, 0), "pt_from_ct pure");
  same(functions.ct_from_t(35, 10, 1000), f64.ctFromT(35, 10, 1000), "ct_from_t");
  same(functions.ct_from_t(0, 0, 0), f64.ctFromT(0, 0, 0), "ct_from_t pure");
  same(functions.t_from_ct(35, 10, 1000), f64.tFromCt(35, 10, 1000), "t_from_ct");
  same(functions.t_from_ct(0, 0, 0), f64.tFromCt(0, 0, 0), "t_from_ct pure");
});

await test("Given two valid states, when entropy conversions run, then bits match the wrapper", (): void => {
  const f64 = engine().f64;
  same(functions.entropy_from_pt(35, 10), f64.entropyFromPt(35, 10), "entropy_from_pt");
  same(functions.entropy_from_pt(0, 0), f64.entropyFromPt(0, 0), "entropy_from_pt pure");
  same(functions.pt_from_entropy(35, 100), f64.ptFromEntropy(35, 100), "pt_from_entropy");
  same(functions.pt_from_entropy(0, 0), f64.ptFromEntropy(0, 0), "pt_from_entropy zero");
  same(functions.entropy_from_ct(35, 10), f64.entropyFromCt(35, 10), "entropy_from_ct");
  same(functions.entropy_from_ct(0, 0), f64.entropyFromCt(0, 0), "entropy_from_ct pure");
  same(functions.ct_from_entropy(35, 100), f64.ctFromEntropy(35, 100), "ct_from_entropy");
  same(functions.ct_from_entropy(0, 0), f64.ctFromEntropy(0, 0), "ct_from_entropy zero");
  same(
    functions.ct_from_enthalpy(35, 50000, 1000),
    f64.ctFromEnthalpy(35, 50000, 1000),
    "ct_from_enthalpy",
  );
  same(functions.ct_from_enthalpy(0, 0, 0), f64.ctFromEnthalpy(0, 0, 0), "ct_from_enthalpy pure");
});

await test("Given two valid states, when derivative rows run, then bits match the wrapper", (): void => {
  const f64 = engine().f64;
  sameRow(
    functions.ct_first_derivatives(35, 10),
    f64.ctFirstDerivatives(35, 10),
    "ct_first_derivatives",
  );
  sameRow(
    functions.ct_first_derivatives(0, 0),
    f64.ctFirstDerivatives(0, 0),
    "ct_first_derivatives pure",
  );
  sameRow(
    functions.ct_first_derivatives_wrt_t(35, 10, 1000),
    f64.ctFirstDerivativesWrtT(35, 10, 1000),
    "ct_first_derivatives_wrt_t",
  );
  sameRow(
    functions.ct_first_derivatives_wrt_t(0, 0, 0),
    f64.ctFirstDerivativesWrtT(0, 0, 0),
    "ct_first_derivatives_wrt_t pure",
  );
  sameRow(
    functions.pt_first_derivatives(35, 10),
    f64.ptFirstDerivatives(35, 10),
    "pt_first_derivatives",
  );
  sameRow(
    functions.pt_first_derivatives(0, 0),
    f64.ptFirstDerivatives(0, 0),
    "pt_first_derivatives pure",
  );
});

await test("Given two valid states, when ct property functions run, then bits match the wrapper", (): void => {
  const f64 = engine().f64;
  same(functions.rho(35, 10, 1000), f64.rho(35, 10, 1000), "rho");
  same(functions.rho(0, 0, 0), f64.rho(0, 0, 0), "rho pure");
  same(functions.specvol(35, 10, 1000), f64.specvol(35, 10, 1000), "specvol");
  same(functions.specvol(0, 0, 0), f64.specvol(0, 0, 0), "specvol pure");
  same(functions.alpha(35, 10, 1000), f64.alpha(35, 10, 1000), "alpha");
  same(functions.alpha(0, 0, 0), f64.alpha(0, 0, 0), "alpha pure");
  same(functions.beta(35, 10, 1000), f64.beta(35, 10, 1000), "beta");
  same(functions.beta(1, 0, 0), f64.beta(1, 0, 0), "beta dilute");
  same(functions.sound_speed(35, 10, 1000), f64.soundSpeed(35, 10, 1000), "sound_speed");
  same(functions.sound_speed(0, 0, 0), f64.soundSpeed(0, 0, 0), "sound_speed pure");
  same(functions.sigma0(35, 10), f64.sigma0(35, 10), "sigma0");
  same(functions.sigma0(0, 0), f64.sigma0(0, 0), "sigma0 pure");
  same(functions.sigma1(35, 10), f64.sigma1(35, 10), "sigma1");
  same(functions.sigma1(0, 0), f64.sigma1(0, 0), "sigma1 pure");
  same(functions.sigma2(35, 10), f64.sigma2(35, 10), "sigma2");
  same(functions.sigma2(0, 0), f64.sigma2(0, 0), "sigma2 pure");
  same(functions.sigma3(35, 10), f64.sigma3(35, 10), "sigma3");
  same(functions.sigma3(0, 0), f64.sigma3(0, 0), "sigma3 pure");
  same(functions.sigma4(35, 10), f64.sigma4(35, 10), "sigma4");
  same(functions.sigma4(0, 0), f64.sigma4(0, 0), "sigma4 pure");
});

await test("Given one invalid input per module, when dispatched, then Excel reports NUM", (): void => {
  assert.throws((): number => functions.pt_from_t(35, 10, 1000, -1), /#NUM!.*p_ref/);
  assert.throws((): number => functions.sa_from_sp(35, NaN), /#NUM!.*delta_sa/);
  assert.throws((): number => functions.ct_from_pt(35, NaN), /#NUM!.*pt/);
  assert.throws((): number => functions.beta(0, 10, 0), /#NUM!.*sa/);
});
