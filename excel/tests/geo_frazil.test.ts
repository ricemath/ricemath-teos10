//! Geostrophy and frazil custom functions agree with tests/data/geo_frazil.tsv.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import * as functions from "../src/functions.ts";
import { installEngine } from "./page_replay.ts";

await installEngine(process.env.RICEMATH_TEOS10_WASM ?? "");
const table = readFileSync(new URL("../../tests/data/geo_frazil.tsv", import.meta.url), "utf8");
function reference(name: string): number[][] {
  const lines = table.split("\n").filter((line): boolean => line.startsWith(`${name}\t`));
  assert.ok(lines.length > 0, name);
  return lines.map((line): number[] => line.split("\t").slice(1).map(Number));
}
function near(got: number | undefined, want = NaN, bound = 1e-9): void {
  const ok = Math.abs((got ?? NaN) - want) <= bound * Math.max(Math.abs(want), 1e-12);
  assert.ok(ok, `${String(got)} differs from ${String(want)}`);
}

await test("Given reference states, then every geostrophy and frazil result agrees", (): void => {
  const rows = reference("geo_strf_dyn_height_trapz");
  const [sa = [], ct = [], p = []] = [0, 1, 2].map((i) => rows.map((row) => [row[i] ?? NaN]));
  const height = functions.geo_strf_dyn_height_trapz(sa, ct, p, 1000);
  const montgomery = functions.geo_strf_montgomery_trapz(sa, ct, p, 1000);
  assert.equal(height.length, rows.length);
  rows.forEach((row, i): void => {
    near(height[i]?.[0], row[3], 1e-10);
    near(montgomery[i]?.[0], row[4], 1e-10);
  });
  const names = ["frazil_properties", "frazil_properties_potential", "frazil_ratios_adiabatic"];
  for (const name of names as (keyof typeof functions & `frazil_${string}`)[]) {
    for (const [a = NaN, b = NaN, c = NaN, ...want] of reference(name)) {
      const got = functions[name](a, b, c);
      assert.equal(got.length, 1);
      want.forEach((value, i): void => {
        near(got[0]?.[i], value);
      });
    }
  }
  for (const [lat = NaN, want] of reference("coriolis")) near(functions.coriolis(lat), want, 1e-14);
  const velocity = functions.geostrophic_velocity(1, 3, 1000, 45);
  near(velocity * functions.coriolis(45) * 1000, 2, 1e-12);
});

await test("Given invalid inputs, then Excel reports an error", (): void => {
  assert.throws((): unknown => functions.coriolis(91), /#NUM!/);
  assert.throws((): unknown => functions.frazil_properties(-1, 0, 0), /#NUM!/);
  const short = (): unknown => functions.geo_strf_dyn_height_trapz([[35]], [[10]], [[0]], 0);
  assert.throws(short, /#(NUM|VALUE)!/);
});
