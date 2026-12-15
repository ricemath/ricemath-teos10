//! Gate checks for the ARM64 tools and target.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import test from "node:test";

const gate = readFileSync(new URL("../tools/gate.sh", import.meta.url), "utf8");
const helpers = gate.slice(
  gate.indexOf("fail()"),
  gate.indexOf("for tool in c++"),
);
const checks = gate.slice(
  gate.indexOf("AARCH64_QEMU=qemu-aarch64"),
  gate.indexOf("node --test tests/gate_neon.mjs"),
);

function run(missing, staticOnly = false) {
  return spawnSync(
    "/bin/bash",
    [
      "-ec",
      `${helpers}
command() {
  if [[ "$1" == -v ]]; then
    [[ "$2" != "$MISSING" && ( "$STATIC_ONLY" != true || "$2" != qemu-aarch64 ) ]]
  else
    builtin command "$@"
  fi
}
rustup() {
  if [[ "$MISSING" != aarch64-unknown-linux-gnu ]]; then
    printf '%s\\n' aarch64-unknown-linux-gnu
  fi
}
${checks}
require_tool qemu-aarch64`,
    ],
    {
      env: { MISSING: missing, STATIC_ONLY: String(staticOnly) },
      encoding: "utf8",
    },
  );
}

for (const missing of [
  "qemu-aarch64-static",
  "aarch64-linux-gnu-gcc",
  "aarch64-unknown-linux-gnu",
]) {
  test(`Given missing ${missing}, when prerequisites run, then the gate fails by name`, () => {
    const result = run(missing, missing === "qemu-aarch64-static");
    assert.equal(result.status, 1, result.stderr);
    const diagnostic =
      missing === "qemu-aarch64-static" ? "qemu-aarch64" : missing;
    assert.ok(result.stderr.includes(diagnostic), result.stderr);
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
  });
}

for (const staticOnly of [false, true]) {
  test(`Given ARM64 tools (static=${staticOnly}), when prerequisites run, then they pass`, () => {
    const result = run("", staticOnly);
    assert.equal(result.status, 0, result.stderr);
  });
}

// Cross linking needs the development startup objects even without apt recommendations.
test("Given CI setup, when cross GCC is installed, then ARM64 libc development files are explicit", () => {
  const setup = readFileSync(
    new URL("../.github/workflows/gate-setup.sh", import.meta.url),
    "utf8",
  );
  assert.match(setup, /apt-get install[^\n]*libc6-dev-arm64-cross/);
});
