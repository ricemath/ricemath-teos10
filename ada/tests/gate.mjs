// Copyright (c) 2026 Kevin J. Rice
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { spawnSync } from "node:child_process";
import test from "node:test";

const gate = readFileSync("ada/gate.sh", "utf8");
assert.match(readFileSync("tools/gate.sh", "utf8"), /bash ada\/gate\.sh/);
const block = gate.split("# BEGIN ADA GATE\n")[1]?.split("# END ADA GATE")[0];

test("Given no gprbuild, when Ada gate runs, then the step fails and names it", () => {
  assert.ok(block, "Ada gate block exists");
  // A shell function masks tool discovery without changing the host tools.
  const result = spawnSync(
    "bash",
    [
      "-c",
      `set -euo pipefail
step() { :; }
fail() { echo "gate: ERROR: $*" >&2; exit 1; }
command() {
  if [ "$2" = gprbuild ]; then return 1; fi
  builtin command "$@"
}
${block}
echo 'GATE GREEN'`,
    ],
    { encoding: "utf8", timeout: 5000 },
  );
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /MISSING TOOL: gprbuild/);
  assert.ok(!result.stdout.includes("SKIPPED"), result.stdout);
  assert.ok(!result.stdout.includes("GATE GREEN"), result.stdout);
});

test("Given no AUnit project, when Ada gate runs, then the step fails and names AUnit", () => {
  assert.ok(block, "Ada gate block exists");
  // The project lookup is masked so that gprls cannot find aunit.gpr; the
  // builds and the optional proof tools are stubbed so that the test is quick.
  const result = spawnSync(
    "bash",
    [
      "-c",
      `set -euo pipefail
step() { :; }
fail() { echo "gate: ERROR: $*" >&2; exit 1; }
gprls() { return 1; }
gprbuild() { :; }
gnatprove() { :; }
command() {
  case "$2" in gnatformat|gnatcheck) return 1 ;; esac
  builtin command "$@"
}
${block}
echo 'GATE GREEN'`,
    ],
    { encoding: "utf8", timeout: 20000 },
  );
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /required tool AUnit is missing/);
  assert.ok(!result.stdout.includes("GATE GREEN"), result.stdout);
});

test("Given Rust metadata, when Ada is read, then version and constants agree", () => {
  const cargo = readFileSync("Cargo.toml", "utf8");
  const version = cargo.match(/^version = "([^"]+)"/m)[1];
  const root = readFileSync("ada/src/ricemath_teos10.ads", "utf8");
  assert.ok(root.includes(`Version : constant String := "${version}"`));
  const manifest = readFileSync("ada/alire.toml", "utf8");
  assert.ok(manifest.includes(`version = "${version}"`));
  assert.ok(!manifest.includes("depends-on"), "no library dependencies");
  const rust = readFileSync("src/constants.rs", "utf8");
  const ada = readFileSync("ada/src/ricemath_teos10-numerics.ads", "utf8");
  for (const match of rust.matchAll(/pub const (\w+): f64 = ([^;]+);/g)) {
    const name = match[1];
    const value = ada.match(
      new RegExp(
        `^\\s*${name}_C64\\s*:\\s*constant Long_Float := ([^;]+);`,
        "im",
      ),
    );
    assert.ok(value, name);
    assert.equal(
      Number(value[1].replaceAll("_", "")),
      Number(match[2].replaceAll("_", "")),
      name,
    );
    assert.match(
      ada,
      new RegExp(
        `^\\s*${name}\\s*:\\s*constant Real := Real \\(${name}_C64\\);`,
        "im",
      ),
    );
  }
});

function tree(folder) {
  return readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
    const path = `${folder}/${entry.name}`;
    return entry.isDirectory()
      ? tree(path)
      : [[path, readFileSync(path).toString("base64")]];
  });
}

test("Given Ada gate, when it builds, then ada/ stays unchanged", () => {
  const before = tree("ada");
  // The optional proof and format tools are not run here; the build and the
  // AUnit program still run.
  const result = spawnSync(
    "bash",
    [
      "-c",
      `set -euo pipefail
step() { :; }
fail() { echo "$*" >&2; exit 1; }
gnatprove() { :; }
command() {
  case "$2" in gnatformat|gnatcheck) return 1 ;; esac
  builtin command "$@"
}
${block}`,
    ],
    { encoding: "utf8", timeout: 540000 },
  );
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.deepEqual(tree("ada"), before);
});
