//! Replay a worksheet formula of the user page through the same functions as Excel.
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/teos10.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import * as uncertain from "../src/functions_u.ts";

type Argument = number | number[][];
type Result = number | number[] | number[][] | (number | string | Error)[][];
type Callable = (...args: Argument[]) => Result;

/** Load the module once and install it as the engine. */
export async function installEngine(modulePath: string): Promise<void> {
  setEngine(await load(readFileSync(modulePath)));
}

function splitTop(text: string): string[] {
  const parts: string[] = [];
  let depth = 0;
  let start = 0;
  for (let index = 0; index < text.length; index += 1) {
    const char = text.charAt(index);
    if (char === "{") depth += 1;
    if (char === "}") depth -= 1;
    if (char === "," && depth === 0) {
      parts.push(text.slice(start, index));
      start = index + 1;
    }
  }
  parts.push(text.slice(start));
  return parts.map((part): string => part.trim());
}

function parseArgument(text: string): Argument {
  if (!text.startsWith("{")) return Number(text);
  return text
    .slice(1, -1)
    .split(";")
    .map((row): number[] => row.split(",").map((cell): number => Number(cell.trim())));
}

function cell(value: number | string | Error): string {
  if (typeof value === "number") return value.toPrecision(12);
  return value instanceof Error ? "#N/A" : value;
}

function format(result: Result): string {
  if (typeof result === "number") return result.toPrecision(12);
  if (
    Array.isArray(result[0]) &&
    result.some((row) => Array.isArray(row) && row.some((c) => typeof c !== "number"))
  ) {
    return (result as (number | string | Error)[][])
      .map((row) => row.map(cell).join(" ").trimEnd())
      .join("\n");
  }
  result = result as number[] | number[][];
  const rows: (number | number[])[] = result;
  if (rows.every((row): boolean => typeof row === "number")) {
    return rows.map((cell): string => (cell as number).toPrecision(12)).join(" ");
  }
  return rows
    .map((row): string =>
      typeof row === "number"
        ? row.toPrecision(12)
        : row.map((cell): string => cell.toPrecision(12)).join(" "),
    )
    .join("\n");
}

/** Run a formula such as `=TEOS10.RHO_T(35,10,1000)`; return the cell text or the hover message. */
export function replayFormula(formula: string): string {
  const match = /^=TEOS10\.(\w+)\((.*)\)$/.exec(formula.trim());
  if (!match?.[1] || match[2] === undefined) throw new Error(`not a TEOS10 formula: ${formula}`);
  const table = { ...functions, ...uncertain } as unknown as Record<string, Callable | undefined>;
  const target = table[match[1].toLowerCase()];
  if (!target) throw new Error(`unknown function in ${formula}`);
  try {
    return format(target(...splitTop(match[2]).map(parseArgument)));
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
    return error.message;
  }
}
