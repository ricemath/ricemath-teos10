//! Geostrophy and frazil custom functions agree with tests/data/geo_frazil.tsv.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import * as functions from "../src/functions.ts";
import { installEngine } from "./page_replay.ts";

const wasm = process.env.RICEMATH_TEOS10_WASM;
assert.ok(wasm, "RICEMATH_TEOS10_WASM must name the wasm module");
await installEngine(wasm);
const table = readFileSync(new URL("../../tests/data/geo_frazil.tsv", import.meta.url), "utf8");

function reference(name: string): number[][] {
  const rows = table
    .split("\n")
    .map((line): string[] => line.split("\t"))
    .filter((fields): boolean => fields[0] === name)
    .map((fields): number[] => fields.slice(1).map(Number));
  assert.ok(rows.length > 0, name);
  return rows;
}
function near(got: number | undefined, want: number | undefined, bound: number): void {
  assert.ok(got !== undefined && want !== undefined);
  assert.ok(
    Math.abs(got - want) <= bound * Math.max(Math.abs(want), 1e-12),
    `${String(got)} differs from ${String(want)}`,
  );
}

await test("Given the reference profile, then both streamfunctions give one column", (): void => {
  const rows = reference("geo_strf_dyn_height_trapz");
  const [sa, ct, p] = [0, 1, 2].map((i): number[][] => rows.map((row) => [row[i] ?? NaN]));
  assert.ok(sa && ct && p);
  const height = functions.geo_strf_dyn_height_trapz(sa, ct, p, 1000);
  const montgomery = functions.geo_strf_montgomery_trapz(sa, ct, p, 1000);
  assert.equal(height.length, rows.length);
  rows.forEach((row, i): void => {
    near(height[i]?.[0], row[3], 1e-10);
    near(montgomery[i]?.[0], row[4], 1e-10);
  });
});

await test("Given reference states, then frazil and coriolis results agree", (): void => {
  for (const name of [
    "frazil_properties",
    "frazil_properties_potential",
    "frazil_ratios_adiabatic",
  ] as const) {
    for (const [a = NaN, b = NaN, c = NaN, ...want] of reference(name)) {
      const got = functions[name](a, b, c);
      assert.equal(got.length, 1);
      want.forEach((value, i): void => {
        near(got[0]?.[i], value, 1e-9);
      });
    }
  }
  for (const [lat = NaN, want] of reference("coriolis"))
    near(functions.coriolis(lat), want, 1e-14);
  const f = functions.coriolis(45);
  near(functions.geostrophic_velocity(1, 3, 1000, 45), 2 / (f * 1000), 1e-12);
});

await test("Given invalid inputs, then Excel reports an error", (): void => {
  assert.throws((): unknown => functions.coriolis(91), /#NUM!/);
  assert.throws((): unknown => functions.frazil_properties(-1, 0, 0), /#NUM!/);
  assert.throws(
    (): unknown => functions.geo_strf_dyn_height_trapz([[35]], [[10]], [[0]], 0),
    /#(NUM|VALUE)!/,
  );
});
