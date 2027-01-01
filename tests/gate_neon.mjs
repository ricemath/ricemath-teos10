//! Gate checks for the ARM64 tools and target.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import test from "node:test";

const gate = readFileSync(new URL("../tools/gate.sh", import.meta.url), "utf8");
const helpersStart = gate.indexOf("fail()");
const helpersEnd = gate.indexOf("\nrequire_tools c++", helpersStart);
assert.ok(
  helpersStart >= 0 && helpersEnd > helpersStart,
  "gate helper boundaries exist",
);
const helpers = gate.slice(helpersStart, helpersEnd);
const checksStart = gate.indexOf("AARCH64_QEMU=qemu-aarch64");
const checksEnd = gate.indexOf("node --test tests/gate_neon.mjs", checksStart);
assert.ok(
  checksStart >= 0 && checksEnd > checksStart,
  "ARM64 check boundaries exist",
);
const checks = gate.slice(checksStart, checksEnd);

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
      timeout: 5000,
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
    assert.equal(result.error, undefined);
    assert.equal(result.status, 1, result.stderr);
    const diagnostic =
      missing === "qemu-aarch64-static" ? "qemu-aarch64" : missing;
    if (missing === "aarch64-unknown-linux-gnu") {
      assert.equal(
        result.stderr.trim(),
        `gate: ERROR: required Rust target ${diagnostic} is not installed (rustup target add ${diagnostic})`,
      );
    } else {
      assert.equal(result.stderr.trim(), `MISSING TOOL: ${diagnostic}`);
    }
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
  });
}

for (const staticOnly of [false, true]) {
  test(`Given ARM64 tools (static=${staticOnly}), when prerequisites run, then they pass`, () => {
    const result = run("", staticOnly);
    assert.equal(result.error, undefined);
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.stderr, "");
  });
}

// The shared gate image provides the ARM64 cross libc files, so setup installs nothing.
test("Given CI setup, when the gate runs, then no ARM64 libc package is installed by setup", () => {
  const setup = readFileSync(
    new URL("../.github/workflows/gate-setup.sh", import.meta.url),
    "utf8",
  );
  assert.doesNotMatch(setup, /apt-get|libc6-dev-arm64-cross/);
});
