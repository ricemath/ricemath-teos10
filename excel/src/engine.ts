import { KIND, Teos10Error } from "../../wasm/js/teos10.js";
import type { Measured, Teos10 } from "../../wasm/js/teos10.js";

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

/** One cell of an uncertain row: a number, text, or an Excel error. */
export type Cell = number | string | Error;
interface UncertainOne {
  value: number | null;
  stdDev: number | null;
  warnings: string[];
  unavailable: Record<string, string>;
}
interface UncertainMany {
  value: (number | null)[];
  stdDev: (number | null)[];
  warnings: string[];
  unavailable: Record<string, string>;
}
/** A measured input; an empty standard deviation cell counts as 0. */
export function measured(value: number, stdDev: number | null | undefined): Measured {
  return { value, stdDev: stdDev ?? 0 };
}

/** Rows value, std_dev, note for each output of an uncertain call. */
export function uncertainRows(fn: () => UncertainOne | UncertainMany): Cell[][] {
  return call(() => {
    const result = fn();
    const note = result.warnings.join("; ");
    const values = Array.isArray(result.value) ? result.value : [result.value];
    const devs = Array.isArray(result.stdDev) ? result.stdDev : [result.stdDev];
    const rows = values.map((value, index): Cell[] => {
      const reason = result.unavailable[values.length === 1 ? "value" : String(index)];
      const std = devs[index];
      if (value === null || std === null || std === undefined) {
        const error = (): Error => errorFactory("#N/A", reason ?? "not available");
        return [error(), error(), reason ?? "not available"];
      }
      return [value, std, note];
    });
    if (rows.every((row) => row[0] instanceof Error)) {
      throw errorFactory("#NUM!", String(rows[0]?.[2] ?? "not available"));
    }
    return rows;
  });
}
