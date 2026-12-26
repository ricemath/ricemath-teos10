//! Uncertain (_U) forms of the add-in: the reference table, plain calls, empty and bad deviations.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/teos10.js";
import { setEngine } from "../src/engine.ts";
import * as plain from "../src/functions.ts";
import * as uncertain from "../src/functions_u.ts";

const path = process.env.RICEMATH_TEOS10_WASM;
assert.ok(path, "RICEMATH_TEOS10_WASM must name the wasm module");
setEngine(await load(await readFile(path)));

type Row = (number | string | Error)[];
type Plain = Record<string, (...args: number[]) => number>;
type Fn = Record<string, (...args: number[]) => Row[]>;
const plainFns = plain as unknown as Plain;
const uncertainFns = uncertain as unknown as Fn;
const table = new URL("../../tests/data/uncertain_reference.tsv", import.meta.url);
const lines = (await readFile(table, "utf8")).split("\n").filter((l) => l && !l.startsWith("#"));

await test("Given the reference table, when the _U functions run, then value and std_dev agree", (): void => {
  let count = 0;
  for (const line of lines.slice(1)) {
    const cells = line.split("\t");
    const name = (cells[0] ?? "").replace(/^sw:/, "");
    const fn = uncertainFns[`${name}_u`];
    if (!fn) continue;
    const x = cells.slice(1).map(Number);
    const sw = (cells[0] ?? "").startsWith("sw:") || name === "pt_from_t_ice";
    const n = sw ? 3 : 2;
    const inputs = x.slice(0, n);
    const value = x[3] ?? NaN;
    const grad = x.slice(4, 4 + n);
    const devs = inputs.map((v) => 0.001 * Math.abs(v) + 0.001);
    const args = inputs.flatMap((v, i): number[] => [v, devs[i] ?? 0]);
    const row = fn(...args)[0] as Row;
    const want = Math.sqrt(grad.reduce((sum, g, i) => sum + (g * (devs[i] ?? 0)) ** 2, 0));
    assert.ok(Math.abs((row[0] as number) - value) <= 1e-9 * Math.abs(value), `${name} value`);
    assert.ok(Math.abs((row[1] as number) - want) <= 1e-8 * want + 1e-300, `${name} std_dev`);
    assert.equal(typeof row[2], "string");
    count += 1;
  }
  assert.ok(count >= 40, `only ${String(count)} reference rows replayed`);
});

await test("Given a plain call, when a _U call has std_dev 0, then the value bits are equal", (): void => {
  const row = uncertain.rho_t_u(35, 0, 10, 0, 1000, 0)[0] as Row;
  assert.equal(row[0], plain.rho_t(35, 10, 1000));
  assert.equal(row[1], 0);
  assert.equal(row[2], "");
});

await test("Given empty deviation cells, when called, then they count as 0", (): void => {
  const empty = uncertainFns["rho_t_u"] as (...args: unknown[]) => Row[];
  const row = empty(35, null, 10, undefined, 1000, null)[0] as Row;
  assert.equal(row[1], 0);
});

await test("Given a bad deviation, when called, then the error names std_dev", (): void => {
  for (const bad of [-1, Number.NaN, Number.POSITIVE_INFINITY]) {
    assert.throws(() => uncertain.rho_t_u(35, bad, 10, 0, 1000, 0), /std_?dev/i);
  }
});

await test("Given a function with several outputs, when called, then it gives one row each", (): void => {
  const rows = uncertain.ct_freezing_first_derivatives_u(35, 0.01, 1000, 1);
  assert.equal(rows.length, 2);
});
