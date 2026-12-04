import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { KIND, load, Teos10Error } from "../../wasm/js/teos10.js";
import type { ExcelErrorCode } from "../src/engine.ts";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

await test("Given no engine, when accessed, then initialization fails", (): void => {
  assert.throws(engine, /engine/i);
  assert.throws((): number => functions.gibbs(0, 0, 0, 35, 10, 0), /engine/i);
});

const path = process.env.RICEMATH_TEOS10_WASM;
assert.ok(path, "RICEMATH_TEOS10_WASM must name the wasm module");
const wasm = await load(await readFile(path));
setEngine(wasm);

await test("Given wasm, when Excel dispatches, then all four results have equal bits", (): void => {
  assert.equal(engine(), wasm);
  for (const sa of [0, 1e-6, 35, 120]) {
    for (const [t, p] of [
      [0, 0],
      [10, 1000],
      [25, 10000],
    ] as const) {
      assert.equal(functions.gibbs(0, 0, 0, sa, t, p), wasm.f64.gibbs(0, 0, 0, sa, t, p));
      assert.equal(
        functions.chem_potential_water_t(sa, t, p),
        wasm.f64.chemPotentialWaterT(sa, t, p),
      );
      if (sa > 0) {
        assert.equal(
          functions.chem_potential_relative_t(sa, t, p),
          wasm.f64.chemPotentialRelativeT(sa, t, p),
        );
        assert.equal(
          functions.dilution_coefficient_t(sa, t, p),
          wasm.f64.dilutionCoefficientT(sa, t, p),
        );
      }
    }
  }
  for (const [ns, nt, np] of [
    [1, 0, 0],
    [0, 1, 0],
    [0, 0, 1],
    [2, 0, 0],
    [1, 1, 0],
    [1, 0, 1],
    [0, 1, 1],
    [0, 2, 0],
    [0, 0, 2],
  ] as const) {
    assert.equal(
      functions.gibbs(ns, nt, np, 35, 10, 1000),
      wasm.f64.gibbs(ns, nt, np, 35, 10, 1000),
    );
  }
});

await test("Given invalid inputs, when dispatched, then NUM names the input", (): void => {
  assert.throws((): number => functions.chem_potential_water_t(-1, 10, 0), /#NUM!.*sa/);
  assert.throws((): number => functions.chem_potential_relative_t(0, 10, 0), /#NUM!.*sa/);
  assert.throws((): number => functions.dilution_coefficient_t(0, 10, 0), /#NUM!.*sa/);
  assert.throws((): number => functions.chem_potential_water_t(35, NaN, 0), /#NUM!.*t/);
  assert.throws((): number => functions.chem_potential_water_t(35, 10, -1), /#NUM!.*p/);
  assert.throws((): number => functions.gibbs(1, 1, 1, 35, 10, 0), /#NUM!.*order/);
  for (const order of [NaN, Infinity, -Infinity, -1, 0.5, 3, 2 ** 32]) {
    assert.throws((): number => functions.gibbs(order, 0, 0, 35, 10, 0), /#NUM!.*ns/);
    assert.throws((): number => functions.gibbs(0, order, 0, 35, 10, 0), /#NUM!.*nt/);
    assert.throws((): number => functions.gibbs(0, 0, order, 35, 10, 0), /#NUM!.*np/);
  }
});

await test("Given wrapper faults, when mapped, then codes and factory are preserved", (): void => {
  for (const [kind, code] of [
    [KIND.INVALID_INPUT, "#NUM!"],
    [KIND.NO_VALUE, "#NUM!"],
    [KIND.NO_CONVERGENCE, "#VALUE!"],
    [KIND.BAD_CALL, "#VALUE!"],
    [KIND.NULL_POINTER, "#VALUE!"],
    [KIND.PANIC, "#VALUE!"],
    [KIND.UNKNOWN_ERROR, "#VALUE!"],
  ] as const) {
    const fault = new Teos10Error(kind | (2 << 8), "test", "sa", "test reason");
    const mapped = new Error("custom Excel error");
    setErrorFactory((actual: ExcelErrorCode, message: string): Error => {
      assert.equal(actual, code);
      assert.equal(message, fault.message);
      return mapped;
    });
    assert.throws(
      (): never =>
        call((): never => {
          throw fault;
        }),
      (error: unknown): boolean => error === mapped,
    );
  }
  setErrorFactory(
    (code: ExcelErrorCode, message: string): Error => new Error(`${code}: ${message}`),
  );
  for (const other of [new Error("unrelated"), new TypeError("type"), "fault", null]) {
    assert.throws(
      (): never =>
        call((): never => {
          // eslint-disable-next-line @typescript-eslint/only-throw-error -- Verify passthrough of non-Error exceptions.
          throw other;
        }),
      (error: unknown): boolean => error === other,
    );
  }
});

await test("Given a successful call, when mapped, then its result is unchanged", (): void => {
  const result = { value: 1 };
  assert.equal(
    call((): typeof result => result),
    result,
  );
  assert.equal(
    call((): boolean => false),
    false,
  );
});
