import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";

const view = new DataView(new ArrayBuffer(8));
export function fromBits(hex: string): number {
  assert.match(hex, /^[0-9a-f]{16}$/);
  view.setBigUint64(0, BigInt(`0x${hex}`), true);
  return view.getFloat64(0, true);
}
export function bits(value: number): string {
  view.setFloat64(0, value, true);
  return view.getBigUint64(0, true).toString(16).padStart(16, "0");
}
export function fixtureRows(): Map<string, string> {
  const rows = new Map<string, string>();
  for (const folder of ["fixtures", "data"]) {
    const directory = new URL(`../../../tests/${folder}/`, import.meta.url);
    for (const file of readdirSync(directory).filter((name): boolean => name.endsWith(".tsv"))) {
      const lines = readFileSync(new URL(file, directory), "utf8").trimEnd().split("\n");
      for (const [i, line] of lines.entries()) {
        if (line.startsWith("#") || line.startsWith("function\t") || !line) continue;
        const [name = ""] = line.split("\t");
        rows.set(`${file}:${String(i + 1)}`, name);
      }
    }
  }
  return rows;
}
export interface ResultRow {
  name: string;
  location: string;
  args: number[];
  status: number;
  output: string | undefined;
  field: string;
}
export function parseResults(text: string): ResultRow[] {
  const rows: ResultRow[] = [];
  const seen = new Set<string>();
  let count = 0;
  let end: number | undefined;
  for (const line of text.trimEnd().split("\n")) {
    if (line.startsWith("END ")) {
      assert.equal(end, undefined, "duplicate END");
      assert.match(line, /^END \d+$/);
      end = Number(line.slice(4));
      continue;
    }
    assert.equal(end, undefined, "row after END");
    const columns = line.split("\t");
    assert.equal(columns.length, 8, "R column count");
    const [tag, precision, name = "", location = "", args = "", status = "", output, field = ""] =
      columns;
    assert.equal(tag, "R");
    assert.ok(precision === "f64" || precision === "f32", "precision");
    assert.ok(!seen.has(`${precision}:${location}`), "duplicate row");
    seen.add(`${precision}:${location}`);
    assert.match(status, /^\d+$/);
    count++;
    if (precision === "f64")
      rows.push({
        name,
        location,
        args: args === "-" ? [] : args.split(",").map(fromBits),
        status: Number(status),
        output: output === "-" ? undefined : output,
        field: field === "-" ? "" : field,
      });
  }
  assert.notEqual(end, undefined, "missing END");
  assert.equal(count, end, "R count must equal END");
  return rows;
}
export function results(path: string): ResultRow[] {
  return parseResults(readFileSync(path, "utf8"));
}
