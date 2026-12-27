//! The user document stays equal to the executable example and function metadata.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { test } from "node:test";
import { installEngine, replayFormula } from "./page_replay.ts";

const root = new URL("../../", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";
function document(): string {
  return readFileSync(new URL("docs/excel.md", root), "utf8");
}
function outputBlock(doc: string): { text: string; line: number } {
  const start = doc.indexOf(marker);
  assert.ok(start >= 0, "example output marker is missing");
  const match = /```text\n([\s\S]*?)```/.exec(doc.slice(start));
  assert.ok(match?.[1], "example output block is missing");
  const prefix = doc.slice(0, start + match.index) + "```text\n";
  return { text: match[1], line: prefix.split("\n").length };
}
function compareOutput(doc: string, actual: string): void {
  const expected = outputBlock(doc);
  const lines = expected.text.split("\n");
  const found = actual.split("\n");
  for (let index = 0; index < Math.max(lines.length, found.length); index++) {
    assert.equal(found[index], lines[index], `docs/excel.md line ${String(expected.line + index)}`);
  }
}
await test("Given the document, when the example runs, then every output line matches", (): void => {
  const wasm = process.env.RICEMATH_TEOS10_WASM;
  assert.ok(wasm, "RICEMATH_TEOS10_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", fileURLToPath(new URL("excel/examples/example.ts", root)), wasm],
    { encoding: "utf8", timeout: 10_000 },
  );
  assert.equal(result.status, 0, result.stderr);
  compareOutput(document(), result.stdout);
});
await test("Given changed output, when compared, then the document line is named", (): void => {
  const doc = document();
  const expected = outputBlock(doc);
  const lines = expected.text.trimEnd().split("\n");
  for (const [index, line] of lines.entries()) {
    const changed = doc.replace(expected.text, expected.text.replace(line, `${line} changed`));
    assert.throws(
      (): void => {
        compareOutput(changed, expected.text);
      },
      {
        message: new RegExp(`docs/excel\\.md line ${String(expected.line + index)}\\b`),
      },
    );
  }
  assert.throws((): void => {
    compareOutput(doc, "");
  }, /docs\/excel\.md line/);
  assert.throws((): void => {
    compareOutput(doc, `${expected.text}extra\n`);
  }, /docs\/excel\.md line/);
});
await test("Given the example source, when documented, then the TypeScript block is exact", (): void => {
  const source = readFileSync(new URL("excel/examples/example.ts", root), "utf8");
  const blocks = [...document().matchAll(/```ts\n([\s\S]*?)```/g)];
  assert.equal(blocks.length, 1);
  assert.equal(blocks[0]?.[1], source);
});
await test("Given metadata, when the document is read, then every Excel id is listed", (): void => {
  const metadata = JSON.parse(
    readFileSync(new URL("excel/generated/functions.json", root), "utf8"),
  ) as { functions: { id: string }[] };
  const doc = document();
  for (const { id } of metadata.functions) {
    if (id.endsWith("_U")) {
      assert.ok(doc.includes(`| \`TEOS10.${id}\` |`), `missing uncertain function ${id}`);
      continue;
    }
    assert.ok(doc.includes(`### \`TEOS10.${id}\`\n`), `missing function ${id}`);
    assert.ok(doc.includes(`(#teos10${id.toLowerCase()})`), `missing index link ${id}`);
  }
  for (const section of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(doc.includes(`## ${section}\n`), `missing section ${section}`);
  }
  assert.match(doc, /Do these steps by hand on your computer/);
  assert.doesNotMatch(doc, /TODO/);
});
await test("Given each function example, when replayed, then the printed result matches the page", async (): Promise<void> => {
  const wasm = process.env.RICEMATH_TEOS10_WASM;
  assert.ok(wasm, "RICEMATH_TEOS10_WASM must name the wasm module");
  await installEngine(wasm);
  const pattern = /```excel\n\s*(=TEOS10[^\n]*)\n\s*```\n\n\s*```text\n([\s\S]*?)```/g;
  const examples = [...document().matchAll(pattern)];
  const metadata = JSON.parse(
    readFileSync(new URL("excel/generated/functions.json", root), "utf8"),
  ) as { functions: { id: string }[] };
  const plainCount = metadata.functions.filter((f): boolean => !f.id.endsWith("_U")).length;
  // The uncertain section adds one plain and one _U example side by side.
  assert.equal(examples.length, plainCount + 2);
  assert.ok(
    examples.some(([formula]) => formula.includes("_U(")),
    "no _U example",
  );
  for (const [, formula, block] of examples) {
    assert.ok(formula !== undefined && block !== undefined);
    const shown = block
      .split("\n")
      .map((line): string => line.replace(/^ {2}/, ""))
      .join("\n")
      .trimEnd();
    assert.equal(replayFormula(formula), shown, formula);
  }
});
