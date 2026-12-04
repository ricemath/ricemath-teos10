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

await test("Given two valid states, when freezing functions run, then bits match the wrapper", (): void => {
  for (const [sa, p] of [
    [0, 0],
    [35, 1000],
  ] as const) {
    assert.equal(bits(functions.t_freezing(sa, p)), bits(engine().f64.tFreezing(sa, p)));
    assert.equal(bits(functions.ct_freezing(sa, p)), bits(engine().f64.ctFreezing(sa, p)));
  }
});

await test("Given two bottle pairs, when n_squared runs, then bits match the wrapper", (): void => {
  const pairs: [number, number, number, number, number, number, number][] = [
    [35, 10, 0, 35, 5, 1000, 9.81],
    [30, 2, 100, 31, 8, 200, 9.8],
  ];
  for (const args of pairs) {
    assert.equal(bits(functions.n_squared(...args)), bits(engine().f64.nSquared(...args)));
  }
});

await test("Given two rectangular profiles, when flattened row by row, then both output columns match", (): void => {
  for (const [sa, ct, p] of [
    [[[35, 35]], [[10, 5]], [[0, 1000]]],
    [
      [
        [30, 31],
        [32, 33],
      ],
      [
        [12, 9],
        [6, 3],
      ],
      [
        [0, 100],
        [200, 300],
      ],
    ],
  ]) {
    assert.ok(sa && ct && p);
    const expected = engine().f64.nSquaredProfile(sa.flat(), ct.flat(), p.flat(), 9.81);
    const actual = functions.n_squared_profile(sa, ct, p, 9.81);
    assert.deepEqual(
      actual.map((row) => row.map(bits)),
      Array.from(expected.n2, (value, i) => [bits(value), bits(expected.pMid[i] ?? NaN)]),
    );
  }
});

await test("Given invalid module inputs, when called, then Excel reports NUM", (): void => {
  assert.throws(() => functions.rho(-1, 10, 0), /#NUM!.*sa/);
  assert.throws(() => functions.t_freezing(-1, 0), /#NUM!.*sa/);
  assert.throws(() => functions.ct_freezing(35, -1), /#NUM!.*p/);
  assert.throws(() => functions.n_squared(35, 10, 0, 35, 5, 0, 9.81), /#NUM!.*p2/);
  assert.throws(() => functions.n_squared_profile([[35]], [[10]], [[0]], 9.81), /#NUM!.*sa/);
  assert.throws(
    () => functions.n_squared_profile([[35, 35]], [[10, 5]], [[100, 0]], 9.81),
    /#NUM!.*p2/,
  );
  assert.throws(() => functions.n_squared_profile([[35, 35]], [[10]], [[0, 100]], 9.81), /#VALUE!/);
});
