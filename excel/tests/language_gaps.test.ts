//! CT properties replay independently generated reference rows through Excel.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/teos10.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const path = process.env.RICEMATH_TEOS10_WASM;
assert.ok(path, "RICEMATH_TEOS10_WASM must name the wasm module");
setEngine(await load(readFileSync(path)));

await test("Given CT property reference rows, when Excel evaluates them, then values and errors match", (): void => {
  const source = readFileSync(new URL("../../tests/data/ct_props2.tsv", import.meta.url), "utf8");
  const covered = new Set<string>();
  for (const line of source.split("\n")) {
    const cells = line.split("\t");
    const name = cells[0];
    if (name !== "internal_energy" && name !== "kappa") continue;
    const fn = functions[name];
    assert.equal(typeof fn, "function", name);
    covered.add(name);
    const sa = Number(cells[2]);
    const ct = Number(cells[3]);
    const pressure = Number(cells[4]);
    if (cells[5] !== "-") {
      assert.throws(() => fn(sa, ct, pressure), /#NUM!/);
      continue;
    }
    const actual = fn(sa, ct, pressure);
    const oracle = Number(cells[6]);
    const bound = Number(cells[9]) * Number.EPSILON * Number(cells[8]);
    assert.ok(Math.abs(actual - oracle) <= bound, `${name}: ${line}`);
    if (cells[10] !== "-") {
      const external = Number(cells[10]);
      assert.ok(Math.abs(actual - external) <= bound + Math.abs(external - oracle), name);
    }
  }
  assert.deepEqual([...covered].sort(), ["internal_energy", "kappa"]);
});

await test("Given invalid CT inputs, when either property runs, then Excel names the first bad input", (): void => {
  for (const fn of [functions.internal_energy, functions.kappa]) {
    assert.throws(() => fn(-1, NaN, -1), /#NUM!.*sa/);
    assert.throws(() => fn(35, NaN, -1), /#NUM!.*ct/);
    assert.throws(() => fn(35, 10, -1), /#NUM!.*p/);
  }
});

await test("Given the thirteen C functions, when coverage is checked, then each is implemented or has a technical exclusion", (): void => {
  const names = [
    "call_stats",
    "function_id",
    "input_count",
    "internal_energy",
    "internal_energy_propagate",
    "internal_energy_u",
    "kappa",
    "kappa_propagate",
    "kappa_u",
    "output_count",
    "stats_merge",
    "stats_size",
    "summary_merge",
  ];
  const coverage = readFileSync(
    new URL("../../docs/language-coverage.md", import.meta.url),
    "utf8",
  );
  const gaps = readFileSync(new URL("../../tools/language_gaps/excel.txt", import.meta.url), "utf8")
    .split("\n")
    .filter((line) => !line.startsWith("#"))
    .join(" ")
    .split(/\s+/);
  for (const name of names) {
    assert.ok(!gaps.includes(name), `Excel still lacks ${name}`);
    if (name === "internal_energy" || name === "kappa") continue;
    const row = coverage.split("\n").find((line) => line.startsWith(`| excel | ${name} |`));
    assert.ok(row, `no technical exclusion for ${name}`);
    assert.doesNotMatch(row, /later|not yet|to do/i);
  }
});
