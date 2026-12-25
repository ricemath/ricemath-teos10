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
    // tests/uncertain.rs replays uncertain_reference.tsv; it is not a plain results file.
    const notPlain = "uncertain_reference.tsv";
    for (const file of readdirSync(directory).filter(
      (name): boolean => name.endsWith(".tsv") && name !== notPlain,
    )) {
      const lines = readFileSync(new URL(file, directory), "utf8").trimEnd().split("\n");
      for (const [i, line] of lines.entries()) {
        if (line.startsWith("#") || line.startsWith("function\t") || !line) continue;
        rows.set(`${file}:${String(i + 1)}`, line.split("\t")[0] ?? "");
      }
    }
  }
  return rows;
}
export function parseResults(text: string): {
  name: string;
  location: string;
  args: number[];
  status: number;
  output: string | undefined;
}[] {
  const lines = text.trimEnd().split("\n");
  assert.equal(lines.pop(), `END ${String(lines.length)}`, "END count");
  return lines
    .filter((line): boolean => !line.startsWith("R\tf32\t"))
    .map((line) => {
      const columns = line.split("\t");
      assert.equal(columns.length, 8, "R column count");
      const [tag, precision, name = "", location = "", args = "", status = "", output] = columns;
      assert.equal(`${tag ?? ""} ${precision ?? ""}`, "R f64", "precision");
      assert.match(status, /^\d+$/);
      return {
        name,
        location,
        args: args === "-" ? [] : args.split(",").map(fromBits),
        status: Number(status),
        output: output === "-" ? undefined : output,
      };
    });
}
