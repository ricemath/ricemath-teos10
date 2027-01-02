import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/teos10.js";
import { engine, setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixtureRows, parseResults } from "./lib/fixtures.ts";

type Outcome = number | readonly (number | readonly number[])[];

function outcomeBits(value: Outcome): string {
  return typeof value === "number" ? bits(value) : value.flat().map(bits).join(",");
}

await test("Given absent result fields, when parsed, then dash stays absent", (): void => {
  const source = "R\tf64\trho_t\tvalues.tsv:1\t8000000000000000\t257\t-\tsa\nEND 1\n";
  assert.deepEqual(parseResults(source)[0]?.args.map(bits), ["8000000000000000"]);
  assert.equal(parseResults(source)[0]?.output, undefined);
  assert.deepEqual(parseResults(source.replace("f64", "f32")), []);
  assert.deepEqual(parseResults(source.replace("8000000000000000", "-"))[0]?.args, []);
  assert.throws((): unknown => parseResults(source.replace("f64", "f16")), /precision/);
  assert.throws((): unknown => parseResults(source.replace("8000000000000000", "bad")));

  for (const invalid of [
    source + source,
    source.replace("END 1", "END 2"),
    source.replace("END 1\n", ""),
  ])
    assert.throws((): unknown => parseResults(invalid), /END/);
});

const path = process.env.RICEMATH_TEOS10_RESULTS;
assert.ok(path, "RICEMATH_TEOS10_RESULTS must name the native results file");
const wasmPath = process.env.RICEMATH_TEOS10_WASM;
assert.ok(wasmPath, "RICEMATH_TEOS10_WASM must name the wasm module");
setEngine(await load(readFileSync(wasmPath)));
const bound: Readonly<Record<string, ((...args: number[]) => Outcome) | undefined>> = {
  ...functions,
  // Matrix results and functions without native fixture rows; geo_frazil.test.ts covers the latter.
  // CT-only properties have no native wasm entries; language_gaps.test.ts replays their oracle rows.
  internal_energy: undefined,
  kappa: undefined,
  n_squared_profile: undefined,
  turner_profile: undefined,
  coriolis: undefined,
  geostrophic_velocity: undefined,
  frazil_ratios_adiabatic: undefined,
  frazil_properties: undefined,
  frazil_properties_potential: undefined,
  geo_strf_dyn_height_trapz: undefined,
  geo_strf_montgomery_trapz: undefined,
};

function requireCustomFunctions(members: readonly string[], ids: readonly string[]): void {
  const source = readFileSync(new URL("../src/functions.ts", import.meta.url), "utf8");
  const tags = [...source.matchAll(/@customfunction\s+(\w+)/g)].map((match) => match[1]);
  for (const member of members) {
    if (
      member === "call" ||
      member === "bulk" ||
      member === "mergeBulkStatistics" ||
      /(?:F32|Ratio)$/.test(member)
    )
      continue;
    const name = member.replace(/[A-Z]/g, (letter): string => `_${letter.toLowerCase()}`);
    assert.ok(ids.includes(name), `missing custom function for ${member}`);
    assert.equal(
      tags.filter((tag) => tag === name.toUpperCase()).length,
      1,
      `expected one custom function ID for ${member}`,
    );
  }
}

await test("Given wrapper f64 members, when checked, then each has one custom function", (): void => {
  requireCustomFunctions(Object.keys(engine().f64), Object.keys(functions));
});

await test("Given a missing custom function, when checked, then failure names the member", (): void => {
  for (const member of Object.keys(engine().f64)) {
    if (
      member === "call" ||
      member === "bulk" ||
      member === "mergeBulkStatistics" ||
      /(?:F32|Ratio)$/.test(member)
    )
      continue;
    assert.throws(
      (): void => {
        requireCustomFunctions([member], []);
      },
      {
        message: `missing custom function for ${member}`,
      },
    );
  }
});

await test("Given density, energy and ice bindings, when exported, then all 29 exist", (): void => {
  for (const name of "rho_t specvol_t alpha_wrt_t beta_const_t kappa_t kappa_const_t sound_speed_t entropy_t enthalpy_t internal_energy_t cp_t gibbs_ice rho_ice entropy_ice enthalpy_ice internal_energy_ice cp_ice specvol_ice alpha_wrt_t_ice kappa_t_ice pt0_from_t_ice kappa_ice sound_speed_ice adiabatic_lapse_rate_ice pressure_coefficient_ice helmholtz_energy_ice chem_potential_water_ice pt_from_t_ice t_from_pt0_ice".split(
    / /,
  ))
    assert.equal(typeof bound[name], "function", name);
});

await test("Given native results, when replayed, then bound rows have equal bits or Excel errors", (): void => {
  const fixtures = fixtureRows();
  let replayed = 0;
  const rows = parseResults(readFileSync(path, "utf8"));
  if (!rows.some((row): boolean => row.location.startsWith("ice_props.tsv:"))) {
    const producer = new URL("../../target/debug/examples/fixture_results", import.meta.url);
    const ice = execFileSync(fileURLToPath(producer), ["--ice"], { encoding: "utf8" });
    rows.push(...parseResults(ice));
  }
  const seen = new Set<string>();
  const covered = new Set<string>();
  for (const { name, location, args, status, output } of rows) {
    assert.ok(!seen.has(location), `duplicate ${location}`);
    seen.add(location);
    assert.equal(fixtures.get(location), name, location);
    const fn = bound[name];
    assert.ok(fn, `missing custom function for ${name}`);
    covered.add(name);
    if (status === 0) assert.equal(outcomeBits(fn(...args)), output, `${name} ${location}`);
    else
      assert.throws(
        (): Outcome => fn(...args),
        new RegExp([1, 2].includes(status & 255) ? "#NUM!" : "#VALUE!"),
      );
    replayed++;
  }
  for (const name of Object.keys(bound))
    if (bound[name]) assert.ok(covered.has(name), `no replay for ${name}`);
  for (const [location, name] of fixtures) {
    if (bound[name] && !location.includes("_f32.tsv:"))
      assert.ok(seen.has(location), `missing bound fixture ${location}`);
  }
  assert.equal(rows.length, 5968, "all f64 native fixture rows");
  console.log(
    `Excel replay: ${String(replayed)} f64 rows with equal bits or mapped errors; ${String(rows.length - replayed)} unbound rows`,
  );
});

await test("Given invalid ice derivative orders, when called, then Excel reports NUM", (): void => {
  for (const order of [NaN, Infinity, -Infinity, -1, 0.5, 3, 2 ** 32]) {
    assert.throws((): number => functions.gibbs_ice(order, 0, -10, 0), /#NUM!.*nt/);
    assert.throws((): number => functions.gibbs_ice(0, order, -10, 0), /#NUM!.*np/);
  }
  assert.throws((): number => functions.gibbs_ice(2, 1, -10, 0), /#NUM!.*order/);
});
