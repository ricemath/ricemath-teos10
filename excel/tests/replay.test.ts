import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/teos10.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixtureRows, parseResults, results } from "./lib/fixtures.ts";

await test("Given absent result fields, when parsed, then dash stays absent", (): void => {
  const source = "R\tf64\trho_t\tvalues.tsv:1\t8000000000000000\t257\t-\tsa\nEND 1\n";
  const [row] = parseResults(source);
  assert.ok(row);
  assert.deepEqual(row.args.map(bits), ["8000000000000000"]);
  assert.equal(row.output, undefined);
  assert.equal(row.field, "sa");
  assert.deepEqual(parseResults(source.replace("f64", "f32")), []);
  assert.deepEqual(parseResults(source.replace("8000000000000000", "-"))[0]?.args, []);
  assert.throws((): unknown => parseResults(source + source), /duplicate END|row after END/);
  assert.throws((): unknown => parseResults(source.replace("f64", "f16")), /precision/);
  assert.throws((): unknown => parseResults(source.replace("8000000000000000", "bad")));

  assert.throws((): unknown => parseResults(source.replace("END 1", "END 2")), /count/);
  assert.throws((): unknown => parseResults(source.replace("END 1\n", "")), /END/);
});

const path = process.env.RICEMATH_TEOS10_RESULTS;
assert.ok(path, "RICEMATH_TEOS10_RESULTS must name the native results file");
const wasmPath = process.env.RICEMATH_TEOS10_WASM;
assert.ok(wasmPath, "RICEMATH_TEOS10_WASM must name the wasm module");
setEngine(await load(readFileSync(wasmPath)));
const bound: Readonly<Record<string, ((...args: number[]) => number) | undefined>> = functions;

await test("Given density, energy and ice bindings, when exported, then all 29 exist", (): void => {
  for (const name of "rho_t specvol_t alpha_wrt_t beta_const_t kappa_t kappa_const_t sound_speed_t entropy_t enthalpy_t internal_energy_t cp_t gibbs_ice rho_ice entropy_ice enthalpy_ice internal_energy_ice cp_ice specvol_ice alpha_wrt_t_ice kappa_t_ice pt0_from_t_ice kappa_ice sound_speed_ice adiabatic_lapse_rate_ice pressure_coefficient_ice helmholtz_energy_ice chem_potential_water_ice pt_from_t_ice t_from_pt0_ice".split(
    " ",
  ))
    assert.equal(typeof bound[name], "function", name);
});

await test("Given native results, when replayed, then bound rows have equal bits or Excel errors", (): void => {
  const fixtures = fixtureRows();
  let replayed = 0;
  let unbound = 0;
  const rows = results(path);
  // Preserve the shared results file used by the other language bindings.
  if (!rows.some((row): boolean => row.location.startsWith("ice_props.tsv:"))) {
    rows.push(
      ...parseResults(
        execFileSync(
          fileURLToPath(new URL("../../target/debug/examples/fixture_results", import.meta.url)),
          ["--ice"],
          { encoding: "utf8" },
        ),
      ),
    );
  }
  const seen = new Set<string>();
  const covered = new Set<string>();
  for (const { name, location, args, status, output } of rows) {
    assert.ok(!seen.has(location), `duplicate ${location}`);
    seen.add(location);
    assert.equal(fixtures.get(location), name, location);
    const fn = bound[name];
    if (!fn) unbound++;
    else {
      covered.add(name);
      if (status === 0) {
        assert.equal(bits(fn(...args)), output, `${name} ${location}`);
      } else {
        const code = [1, 2].includes(status & 255) ? "#NUM!" : "#VALUE!";
        assert.throws((): number => fn(...args), {
          message: new RegExp(code),
        });
      }
      replayed++;
    }
  }
  for (const name of Object.keys(bound)) assert.ok(covered.has(name), `no replay for ${name}`);
  for (const [location, name] of fixtures) {
    if (bound[name] && !location.includes("_f32.tsv:"))
      assert.ok(seen.has(location), `missing bound fixture ${location}`);
  }
  assert.equal(replayed + unbound, 4625, "all f64 native fixture rows");
  console.log(
    `Excel replay: ${String(replayed)} f64 rows with equal bits or mapped errors; ${String(unbound)} unbound rows`,
  );
});

await test("Given invalid ice derivative orders, when called, then Excel reports NUM", (): void => {
  for (const order of [NaN, Infinity, -Infinity, -1, 0.5, 3, 2 ** 32]) {
    assert.throws((): number => functions.gibbs_ice(order, 0, -10, 0), /#NUM!.*nt/);
    assert.throws((): number => functions.gibbs_ice(0, order, -10, 0), /#NUM!.*np/);
  }
  assert.throws((): number => functions.gibbs_ice(2, 1, -10, 0), /#NUM!.*order/);
});
