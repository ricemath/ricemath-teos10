import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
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
      let columns: string[] | undefined;
      for (const [i, line] of lines.entries()) {
        if (line.startsWith("#")) continue;
        const fields = line.split("\t");
        if (!columns) columns = fields;
        else {
          assert.equal(fields.length, columns.length);
          rows.set(`${file}:${String(i + 1)}`, fields[columns.indexOf("function")] ?? "");
        }
      }
    }
  }
  return rows;
}
export function results(path: string): string[][] {
  // Keep the shared 8268-row stream compatible with the other language replays.
  const ice = execFileSync(
    fileURLToPath(new URL("../../../target/debug/examples/fixture_results", import.meta.url)),
    ["--ice"],
    { encoding: "utf8" },
  );
  return (readFileSync(path, "utf8") + ice)
    .trimEnd()
    .split("\n")
    .filter((line): boolean => line.startsWith("R\tf64\t"))
    .map((line): string[] => {
      const fields = line.split("\t");
      assert.equal(fields.length, 8);
      return fields;
    });
}
