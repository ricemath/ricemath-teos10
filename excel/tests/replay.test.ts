import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/teos10.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixtureRows, fromBits, results } from "./lib/fixtures.ts";

const path = process.env.RICEMATH_TEOS10_RESULTS;
assert.ok(path, "RICEMATH_TEOS10_RESULTS must name the native results file");
const wasmPath = process.env.RICEMATH_TEOS10_WASM;
assert.ok(wasmPath, "RICEMATH_TEOS10_WASM must name the wasm module");
setEngine(await load(readFileSync(wasmPath)));
const bound: Readonly<Record<string, ((...args: number[]) => number) | undefined>> = functions;

await test("Given density, energy and ice bindings, when exported, then all 29 exist", (): void => {
  const names =
    "rho_t specvol_t alpha_wrt_t beta_const_t kappa_t kappa_const_t sound_speed_t entropy_t enthalpy_t internal_energy_t cp_t gibbs_ice rho_ice entropy_ice enthalpy_ice internal_energy_ice cp_ice specvol_ice alpha_wrt_t_ice kappa_t_ice pt0_from_t_ice kappa_ice sound_speed_ice adiabatic_lapse_rate_ice pressure_coefficient_ice helmholtz_energy_ice chem_potential_water_ice pt_from_t_ice t_from_pt0_ice".split(
      " ",
    );
  for (const name of names) assert.equal(typeof bound[name], "function", name);
});

await test("Given native results, when replayed, then bound rows have equal bits or Excel errors", (): void => {
  const fixtures = fixtureRows();
  const seen = new Set<string>();
  const covered = new Set<string>();
  let replayed = 0;
  let unbound = 0;
  const rows = results(path);
  assert.equal(rows.length, 4625, "all f64 native fixture rows");
  for (const row of rows) {
    const [, , name = "", location = "", encoded = "", status = "", output = "", field = ""] = row;
    assert.ok(!seen.has(location), `duplicate ${location}`);
    seen.add(location);
    assert.equal(fixtures.get(location)?.function, name, location);
    const fn = bound[name];
    if (!fn) {
      unbound++;
      continue;
    }
    const args = encoded === "-" ? [] : encoded.split(",").map(fromBits);
    if (Number(status) === 0) {
      assert.notEqual(output, "-");
      assert.equal(bits(fn(...args)), output, `${name} ${location}`);
    } else {
      assert.equal(output, "-");
      const code = [1, 2].includes(Number(status) & 255) ? "#NUM!" : "#VALUE!";
      assert.throws(
        (): number => fn(...args),
        (error: unknown): boolean =>
          error instanceof Error &&
          error.message.startsWith(code) &&
          (field === "-" || error.message.includes(field)),
        location,
      );
    }
    replayed++;
    covered.add(name);
  }
  for (const name of Object.keys(functions)) assert.ok(covered.has(name), `no replay for ${name}`);
  assert.ok(replayed > 0);
  console.log(
    `Excel replay: ${String(replayed)} f64 rows with equal bits or mapped errors; ${String(unbound)} unbound rows`,
  );
});

await test("Given invalid ice derivative orders, when called, then Excel reports NUM", (): void => {
  const fn = bound.gibbs_ice;
  assert.ok(fn);
  for (const order of [NaN, Infinity, -Infinity, -1, 0.5, 3, 2 ** 32]) {
    assert.throws((): number => fn(order, 0, -10, 0), /#NUM!.*nt/);
    assert.throws((): number => fn(0, order, -10, 0), /#NUM!.*np/);
  }
  assert.throws((): number => fn(2, 1, -10, 0), /#NUM!.*order/);
});
