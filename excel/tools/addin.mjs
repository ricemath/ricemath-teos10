// Dependency-free metadata and sideload build tools.
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const read = (path) => readFileSync(resolve(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
function metadata() {
  const functions = [];
  for (const file of readdirSync(resolve(root, "excel/src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    for (const match of read(`excel/src/${file}`).matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export (?:function|const) (\w+)([\s\S]*?)(?=\{|;)/g,
    )) {
      const [, raw, symbol, signature] = match;
      if (!raw.includes("@customfunction")) continue;
      const doc = raw.replace(/^\s*\* ?/gm, "").trim();
      const id = /@customfunction\s+(\w+)/.exec(doc)?.[1];
      if (!id || id !== symbol.toUpperCase()) fail(`${symbol}: invalid custom function id`);
      const description = doc.split("@customfunction")[0].trim();
      if (!description) fail(`${id}: missing description`);
      const parameters = [...doc.matchAll(/@param\s+(\w+)([^@]*)/g)].map(([, name, text]) => {
        if (!text.trim()) fail(`${id}: @param ${name} missing text`);
        return {
          name,
          description: text.trim(),
          type: "number",
          dimensionality: new RegExp(`\\b${name}: number\\[`).test(signature) ? "matrix" : "scalar",
        };
      });
      const result = {
        type: "number",
        dimensionality: /\): (?:number|Cell)\[/.test(signature) ? "matrix" : "scalar",
      };
      if (/\): Cell\[/.test(signature)) result.type = "any";
      functions.push({ id, name: id, description, parameters, result });
    }
  }
  functions.sort((a, b) => a.id.localeCompare(b.id, "en"));
  if (new Set(functions.map((f) => f.id)).size !== functions.length) fail("duplicate function id");
  return { functions };
}
function functionsJson(check) {
  const data = metadata();
  const expected = JSON.stringify(data, null, 2) + "\n";
  const path = "excel/generated/functions.json";
  if (!check) {
    mkdirSync(resolve(root, "excel/generated"), { recursive: true });
    writeFileSync(resolve(root, path), expected);
    return;
  }
  const actual = existsSync(resolve(root, path)) ? read(path).split("\n") : [];
  const lines = expected.split("\n");
  const line = lines.findIndex((text, index) => text !== actual[index]);
  if (line !== -1 || actual.length !== lines.length) {
    const index = line === -1 ? lines.length : line;
    const id =
      [
        ...lines
          .slice(0, index + 1)
          .join("\n")
          .matchAll(/"id": "([^"]+)"/g),
      ].at(-1)?.[1] ?? data.functions[0]?.id;
    fail(`${id}: ${path} differs at line ${index + 1}`);
  }
}
function xmlCheck(xml) {
  const stack = [];
  let roots = 0;
  const tokens = xml.match(/<!--[\s\S]*?-->|<\?[\s\S]*?\?>|<[^>]*>|[^<]+/g) ?? [];
  if (tokens.join("") !== xml) fail("malformed XML");
  for (const token of tokens) {
    if (token.startsWith("<?") || token.startsWith("<!--")) continue;
    if (!token.startsWith("<")) {
      if (!stack.length && token.trim()) fail("text outside XML root");
      continue;
    }
    const tag = /^<(\/?)([\w:.-]+)((?:\s+[\w:.-]+\s*=\s*(?:"[^"<]*"|'[^'<]*'))*\s*)(\/?)>$/.exec(
      token,
    );
    if (!tag) fail("malformed XML tag");
    const [, close, name, attrs, empty] = tag;
    const names = [...attrs.matchAll(/([\w:.-]+)\s*=/g)].map((m) => m[1]);
    if (new Set(names).size !== names.length) fail("duplicate XML attribute");
    if (close) {
      if (attrs.trim() || empty || stack.pop() !== name) fail("unbalanced XML");
    } else {
      if (!stack.length) roots++;
      if (!empty) stack.push(name);
    }
  }
  if (stack.length || roots !== 1 || /&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-f]+;)/i.test(xml))
    fail("malformed XML document");
}
const assets = [
  "excel/src/functions.html",
  "excel/src/register.js",
  "excel/generated/functions.json",
];
function checkManifest() {
  const xml = read("excel/manifest.xml");
  xmlCheck(xml);
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/i.test(xml))
    fail("manifest Id must be a GUID");
  if (
    !/<Namespace resid="Functions.Namespace"\s*\/>/.test(xml) ||
    !/<bt:String id="Functions.Namespace" DefaultValue="TEOS10"\s*\/>/.test(xml)
  )
    fail("manifest namespace must be TEOS10");
  const version = JSON.parse(read("excel/package.json")).version + ".0";
  if (!xml.includes(`<Version>${version}</Version>`))
    fail("manifest Version differs from package.json");
  const urls = [...xml.matchAll(/(?:DefaultValue|SourceLocation)="(https?:[^"\s]+)"/g)].map(
    (m) => m[1],
  );
  for (const url of urls) {
    const path = new URL(url);
    if (
      path.origin !== "https://localhost:3000" ||
      path.search ||
      path.hash ||
      !assets.includes(path.pathname.slice(1))
    )
      fail(`manifest resource missing from build: ${url}`);
  }
  for (const asset of assets) {
    if (!urls.includes(`https://localhost:3000/${asset}`))
      fail(`manifest resource missing: ${asset}`);
    const source = asset.endsWith(".js") ? asset.slice(0, -3) + ".ts" : asset;
    if (!existsSync(resolve(root, source))) fail(`manifest file missing: ${source}`);
  }
}
function build(out) {
  if (!out) fail("build requires an output directory");
  functionsJson(true);
  checkManifest();
  const dest = resolve(out);
  execFileSync(
    "tsc",
    ["-p", resolve(root, "excel/tsconfig.json"), "--rootDir", root, "--outDir", dest],
    { stdio: "inherit" },
  );
  const files = [
    "excel/package.json",
    "wasm/js/teos10.js",
    "wasm/js/number-forms.js",
    "wasm/js/package.json",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ];
  for (const file of files) {
    const target = resolve(dest, file === "excel/manifest.xml" ? "manifest.xml" : file);
    mkdirSync(dirname(target), { recursive: true });
    copyFileSync(resolve(root, file), target);
  }
  const wasm = "target/wasm/ricemath_teos10_wasm.wasm";
  if (existsSync(resolve(root, wasm)))
    copyFileSync(resolve(root, wasm), resolve(dest, "excel/src/ricemath_teos10_wasm.wasm"));
  else console.log("SKIPPED: wasm module is not built; add-in module copy");
}
try {
  const [command, option] = process.argv.slice(2);
  if (command === "functions-json" && (!option || option === "--check"))
    functionsJson(option === "--check");
  else if (command === "check-manifest" && !option) checkManifest();
  else if (command === "build") build(option);
  else fail("usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
