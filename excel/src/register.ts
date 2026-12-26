import { load } from "../../wasm/js/teos10.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
import * as uncertainFunctions from "./functions_u.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

const functionMap = Object.fromEntries(
  Object.entries({ ...functions, ...uncertainFunctions }).map(([name, fn]) => [
    name.toUpperCase(),
    fn,
  ]),
);
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("ricemath_teos10_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`TEOS10 module fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message): Error => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(functionMap)) CustomFunctions.associate(id, fn);
});
