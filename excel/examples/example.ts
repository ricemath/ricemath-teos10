//! Print worksheet formulas through the same double-precision functions as Excel.
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/teos10.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const modulePath = process.argv[2];
if (!modulePath) throw new Error("usage: example.ts <module.wasm>");
setEngine(await load(readFileSync(modulePath)));

function cell(formula: string, calculate: () => number | number[][]): void {
  let value: string;
  try {
    const result = calculate();
    if (typeof result !== "number") throw new Error("expected a scalar cell");
    value = result.toPrecision(12);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
    value = error.message;
  }
  console.log(`${formula.padEnd(51)} | ${value}`);
}

console.log(`${"Formula".padEnd(51)} | Cell value (hover message for errors)`);
cell("=TEOS10.SA_FROM_SP(35,0)", (): number => functions.sa_from_sp(35, 0));
cell("=TEOS10.RHO_T(35,10,1000)", (): number => functions.rho_t(35, 10, 1000));
cell("=TEOS10.CT_FROM_T(35,10,1000)", (): number => functions.ct_from_t(35, 10, 1000));
cell("=TEOS10.T_FREEZING(35,1000)", (): number => functions.t_freezing(35, 1000));
cell("=TEOS10.RHO_ICE(-10,1000)", (): number => functions.rho_ice(-10, 1000));
cell("=TEOS10.RHO_T(-1,10,1000)", (): number => functions.rho_t(-1, 10, 1000));
cell("=TEOS10.N_SQUARED_PROFILE({35},{10;9},{0;500},9.81)", (): number[][] =>
  functions.n_squared_profile([[35]], [[10], [9]], [[0], [500]], 9.81),
);
