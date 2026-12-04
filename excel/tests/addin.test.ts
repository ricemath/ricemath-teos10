//! Metadata, manifest, and shared runtime checks without Excel.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

const root = new URL("../../", import.meta.url);
function sandbox(): string {
  const dir = mkdtempSync(join(tmpdir(), "teos10-addin-"));
  cpSync(new URL("excel", root), join(dir, "excel"), { recursive: true });
  return dir;
}
function run(dir: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [join(dir, "excel/tools/addin.mjs"), ...args], {
    encoding: "utf8",
  });
}
interface Metadata {
  functions: { id: string; parameters: { dimensionality: string }[] }[];
}
await test("Given JSDoc, when checked, then 89 functions and matrix parameters match", (): void => {
  const dir = sandbox();
  assert.equal(run(dir, "functions-json", "--check").status, 0);
  const data = JSON.parse(
    readFileSync(join(dir, "excel/generated/functions.json"), "utf8"),
  ) as Metadata;
  assert.equal(
    data.functions.find((f) => f.id === "N_SQUARED_PROFILE")?.parameters[0]?.dimensionality,
    "matrix",
  );
  const source = join(dir, "excel/src/functions.ts");
  writeFileSync(
    source,
    readFileSync(source, "utf8").replace(
      "@param sa Absolute Salinity,",
      "@param sa Changed Salinity,",
    ),
  );
  const result = run(dir, "functions-json", "--check");
  assert.notEqual(result.status, 0);
  assert.match(String(result.stderr), /T_FREEZING.*line/i);
  assert.equal(data.functions.length, 89);
});
await test("Given incomplete JSDoc, when generated, then the function is named", (): void => {
  for (const [before, after] of [
    ["@param sa Absolute Salinity, g/kg, finite and at least 0.", "@param sa"],
    ["In-situ freezing temperature of air-free seawater.", ""],
  ]) {
    assert.ok(before && after !== undefined);
    const dir = sandbox();
    const source = join(dir, "excel/src/functions.ts");
    writeFileSync(source, readFileSync(source, "utf8").replace(before, after));
    assert.match(String(run(dir, "functions-json").stderr), /T_FREEZING/);
  }
});
await test("Given a manifest, when checked, then namespace, resources and XML are validated", (): void => {
  const dir = sandbox();
  assert.equal(run(dir, "check-manifest").status, 0);
  const file = join(dir, "excel/manifest.xml");
  const original = readFileSync(file, "utf8");
  for (const [before, after] of [
    [
      'id="Functions.Namespace" DefaultValue="TEOS10"',
      'id="Functions.Namespace" DefaultValue="WRONG"',
    ],
    ["functions.html", "missing.html"],
    ["</OfficeApp>", "</Wrong>"],
    ["0.1.0.0", "0.2.0.0"],
    ["d831d420-f802-47bf-bded-44fa41761b91", "invalid-guid"],
  ]) {
    assert.ok(before && after !== undefined);
    writeFileSync(file, original.replace(before, after));
    assert.notEqual(run(dir, "check-manifest").status, 0);
  }
});
await test("Given Office readiness, when loaded, then the map associates exactly the metadata ids", async (): Promise<void> => {
  const calls = new Map<string, unknown>();
  let ready: (() => Promise<void>) | undefined;
  Object.assign(globalThis, {
    Office: {
      onReady: (callback: () => Promise<void>): void => {
        ready = callback;
      },
    },
    CustomFunctions: {
      associate: (id: string, fn: unknown): void => {
        calls.set(id, fn);
      },
      Error,
      ErrorCode: { invalidNumber: "#NUM!", notAvailable: "#N/A", invalidValue: "#VALUE!" },
    },
  });
  await import("../src/register.ts");
  assert.ok(ready);
  const wasm = process.env.RICEMATH_TEOS10_WASM;
  assert.ok(wasm, "RICEMATH_TEOS10_WASM must name the wasm module");
  const previous = globalThis.fetch;
  globalThis.fetch = (): Promise<Response> => Promise.resolve(new Response(readFileSync(wasm)));
  try {
    await ready();
  } finally {
    globalThis.fetch = previous;
  }
  const data = JSON.parse(
    readFileSync(new URL("excel/generated/functions.json", root), "utf8"),
  ) as Metadata;
  assert.deepEqual([...calls.keys()].sort(), data.functions.map((f) => f.id).sort());
  assert.ok([...calls.values()].every((fn) => typeof fn === "function"));
});
