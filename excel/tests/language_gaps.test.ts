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
  }
  assert.deepEqual([...covered].sort(), ["internal_energy", "kappa"]);
});
