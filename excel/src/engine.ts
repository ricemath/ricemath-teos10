import { KIND, Teos10Error } from "../../wasm/js/teos10.js";
import type { Teos10 } from "../../wasm/js/teos10.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let current: Teos10 | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

export function setEngine(value: Teos10): void {
  current = value;
}

export function engine(): Teos10 {
  if (!current) throw new Error("TEOS10 engine has not been initialized");
  return current;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof Teos10Error)) throw error;
    const code =
      error.kind === KIND.INVALID_INPUT || error.kind === KIND.NO_VALUE ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, error.message);
  }
}

/** Check a Gibbs derivative order before passing it to the wrapper. */
export function derivativeOrder(name: string, value: number): number {
  if (!Number.isInteger(value) || value < 0 || value > 2) {
    throw new Teos10Error(
      KIND.INVALID_INPUT,
      "INVALID_INPUT",
      name,
      "must be an integer from 0 to 2",
    );
  }
  return value;
}
