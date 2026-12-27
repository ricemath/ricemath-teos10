import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  chmodSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";

const gate = readFileSync(
  new URL("../../tools/gate.sh", import.meta.url),
  "utf8",
);
const tools =
  "c++ aarch64-linux-gnu-gcc cargo cc clang-tidy cobc cppcheck g++ gcc go gofumpt goimports golangci-lint dotnet jar java javac javadoc mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove python3 qemu-aarch64 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc".split(
    " ",
  );
const targets = [
  "aarch64-unknown-linux-gnu",
  "thumbv7em-none-eabihf",
  "wasm32-unknown-unknown",
  "x86_64-pc-windows-gnu",
];

function run({
  missingTool,
  missingTarget,
  brokenRustup,
  missingModule,
  missingComponent,
  workflow,
} = {}) {
  const root = mkdtempSync(join(tmpdir(), "teos10-gate-"));
  try {
    const bin = join(root, "bin");
    mkdirSync(bin);
    mkdirSync(join(root, "tools"));
    mkdirSync(join(root, ".github/workflows"), { recursive: true });
    writeFileSync(join(root, "tools/gate.sh"), gate);
    // The package step runs tools/package_test.sh with bash; the stub cargo then stops it.
    writeFileSync(
      join(root, "tools/package_test.sh"),
      readFileSync(new URL("../../tools/package_test.sh", import.meta.url)),
    );
    if (workflow !== undefined)
      writeFileSync(join(root, ".github/workflows/ci.yml"), workflow);
    symlinkSync("/usr/bin/dirname", join(bin, "dirname"));
    symlinkSync("/bin/bash", join(bin, "bash"));
    for (const tool of [...tools, "eslint", "prettier"]) {
      if (tool === missingTool) continue;
      let body = "exit 0";
      if (tool === "cargo")
        body = `
if [[ "$2" == --version ]]; then
  [[ "$1" != '${missingComponent}' ]]
  exit $?
fi
printf 'unexpected cargo invocation\\n' >&2
exit 73`;
      if (tool === "rustup")
        body = brokenRustup
          ? "exit 9"
          : `printf '%s\\n' ${targets.filter((target) => target !== missingTarget).join(" ")}`;
      if (tool === "perl" || tool === "python3")
        body = `[[ "$*" != *'${missingModule || "never-missing"}'* ]]`;
      writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`);
      chmodSync(join(bin, tool), 0o755);
    }
    const jsTools = join(root, ".local/share/ricemath-js-tools");
    for (const module of ["@types/node", "typescript-eslint"]) {
      if (module !== missingModule)
        mkdirSync(join(jsTools, "node_modules", module), { recursive: true });
    }
    return spawnSync("/bin/bash", ["tools/gate.sh"], {
      cwd: root,
      env: { HOME: root, PATH: bin, RICEMATH_JS_TOOLS: jsTools },
      encoding: "utf8",
      timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function failedBeforeBuild(result, message) {
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(
    result.stdout + result.stderr,
    /SKIPPED|GATE GREEN|unexpected cargo invocation/,
  );
}

for (const tool of [...tools, "eslint", "prettier"]) {
  test(`missing tool ${tool} fails before cargo`, () => {
    failedBeforeBuild(
      run({ missingTool: tool }),
      `required tool ${tool} is not installed`,
    );
  });
}
for (const target of targets) {
  test(`missing Rust target ${target} fails before cargo`, () => {
    failedBeforeBuild(
      run({ missingTarget: target }),
      `required Rust target ${target} is not installed (rustup target add ${target})`,
    );
  });
}
test("rustup failure has a specific diagnostic", () => {
  failedBeforeBuild(
    run({ brokenRustup: true }),
    "cannot list installed Rust targets",
  );
});
for (const module of ["FFI::Platypus", "Test2::V0", "pytest"]) {
  test(`missing module ${module} fails before build`, () => {
    failedBeforeBuild(
      run({ missingModule: module }),
      `required ${module === "pytest" ? "Python" : "Perl"} module ${module} is missing`,
    );
  });
}
for (const module of ["@types/node", "typescript-eslint"]) {
  test(`missing JavaScript module ${module} fails before build`, () => {
    failedBeforeBuild(
      run({ missingModule: module }),
      `required JavaScript module ${module} is missing`,
    );
  });
}
for (const component of ["fmt", "clippy"]) {
  test(`missing Rust component ${component} fails before build`, () => {
    failedBeforeBuild(
      run({ missingComponent: component }),
      `required Rust component ${component === "fmt" ? "rustfmt" : component} is not installed`,
    );
  });
}
test("unpinned workflow action fails", () => {
  failedBeforeBuild(
    run({ workflow: "steps:\n  - uses: actions/checkout@v4\n" }),
    "workflow action must be pinned",
  );
});
for (const reference of [
  `${"a".repeat(39)} # v4`,
  `${"a".repeat(41)} # v4`,
  "a".repeat(40),
]) {
  test(`invalid workflow pin ${reference} fails`, () => {
    failedBeforeBuild(
      run({ workflow: `steps:\n  - uses: actions/checkout@${reference}` }),
      "workflow action must be pinned",
    );
  });
}
test("only repository-file skip guards remain", () => {
  assert.doesNotMatch(gate, /\b(?:have|have_go|xll_ready)\b/);
  const skips = gate.split("\n").filter((line) => line.includes("SKIPPED:"));
  assert.equal(skips.length, 4);
  for (const line of skips) {
    assert.match(
      line,
      /SKIPPED: (?:no C files|excel\/(?:tools\/addin\.mjs|manifest\.xml) is not present)/,
    );
  }
});
test("Go lint waits for another runner instead of failing on its lock", () => {
  const root = mkdtempSync(join(tmpdir(), "teos10-go-lint-"));
  try {
    mkdirSync(join(root, "go"));
    const bin = join(root, "bin");
    mkdirSync(bin);
    for (const tool of ["staticcheck", "golangci-lint"]) {
      const body =
        tool === "staticcheck"
          ? "exit 0"
          : `[[ "$*" == 'run --build-tags ricemath_capi --allow-serial-runners ./...' ]] || {
  printf 'parallel golangci-lint is running\\n' >&2
  exit 3
}`;
      writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`);
      chmodSync(join(bin, tool), 0o755);
    }
    const start = gate.indexOf('step "Go: staticcheck and golangci-lint"');
    const end = gate.indexOf('step "Go: tests with the race detector', start);
    assert.ok(start >= 0 && end > start);
    const result = spawnSync(
      "/bin/bash",
      ["-ec", `step() { :; }\n${gate.slice(start, end)}`],
      { cwd: root, env: { PATH: bin }, encoding: "utf8", timeout: 5000 },
    );
    assert.equal(result.error, undefined);
    assert.equal(result.status, 0, result.stderr);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
for (const workflow of [
  undefined,
  `steps:\n  - uses: actions/checkout@${"a".repeat(40)} # v4\n`,
]) {
  test(
    workflow === undefined
      ? "no workflow passes pin check"
      : "pinned workflow action passes",
    () => {
      const result = run({ workflow });
      assert.equal(result.status, 73, result.stderr);
      assert.match(
        result.stdout,
        /workflow actions are pinned by full commit hash/,
      );
      assert.match(result.stderr, /unexpected cargo invocation/);
      assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
    },
  );
}

function releaseCheck(citation, zenodo) {
  const root = mkdtempSync(join(tmpdir(), "teos10-release-"));
  try {
    writeFileSync(join(root, "CITATION.cff"), citation);
    writeFileSync(join(root, ".zenodo.json"), zenodo);
    const start = gate.indexOf(
      'step "release files: CITATION.cff and .zenodo.json"',
    );
    assert.ok(start >= 0, "release metadata gate step exists");
    const end = gate.indexOf('\nstep "', start + 1);
    assert.ok(end > start, "release metadata gate step has a boundary");
    return spawnSync(
      "/bin/bash",
      ["-ec", `step() { :; }\n${gate.slice(start, end)}`],
      { cwd: root, encoding: "utf8", timeout: 5000 },
    );
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test("real release files pass with empty owner fields", () => {
  const result = releaseCheck(
    readFileSync(new URL("../../CITATION.cff", import.meta.url), "utf8"),
    readFileSync(new URL("../../.zenodo.json", import.meta.url), "utf8"),
  );
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stderr);
});
for (const file of ["CITATION.cff", ".zenodo.json"]) {
  test(`filled doi in ${file} fails the release step`, () => {
    let citation = readFileSync(
      new URL("../../CITATION.cff", import.meta.url),
      "utf8",
    );
    const zenodo = JSON.parse(
      readFileSync(new URL("../../.zenodo.json", import.meta.url), "utf8"),
    );
    if (file === "CITATION.cff") citation += '\ndoi: "10.example/filled"\n';
    else zenodo.doi = "10.example/filled";
    const result = releaseCheck(citation, JSON.stringify(zenodo));
    assert.equal(result.error, undefined);
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, /doi must be empty/);
  });
}

for (const [name, change] of [
  ["invalid JSON", (cff) => [cff, "{"]],
  ["mismatched title", (cff, data) => [cff, { ...data, title: "different" }]],
  ["wrong Zenodo license", (cff, data) => [cff, { ...data, license: "MIT" }]],
  [
    "filled publication date",
    (cff, data) => [cff, { ...data, publication_date: "2026-01-01" }],
  ],
  [
    "filled creator orcid",
    (cff, data) => [cff, { ...data, creators: [{ orcid: "filled" }] }],
  ],
  ["missing creators", (cff, data) => [cff, { ...data, creators: [] }]],
  ["wrong CFF version", (cff, data) => [cff.replace("1.2.0", "1.1.0"), data]],
  [
    "wrong CFF license",
    (cff, data) => [cff.replace("MIT OR Apache-2.0", "MIT"), data],
  ],
  [
    "filled CFF date",
    (cff, data) => [cff + '\ndate-released: "2026-01-01"\n', data],
  ],
  [
    "filled author orcid",
    (cff, data) => [
      cff.replace("    given-names:", '    orcid: "filled"\n    given-names:'),
      data,
    ],
  ],
]) {
  test(`release step rejects ${name}`, () => {
    const [citation, zenodo] = change(
      readFileSync(new URL("../../CITATION.cff", import.meta.url), "utf8"),
      JSON.parse(
        readFileSync(new URL("../../.zenodo.json", import.meta.url), "utf8"),
      ),
    );
    const result = releaseCheck(
      citation,
      typeof zenodo === "string" ? zenodo : JSON.stringify(zenodo),
    );
    assert.equal(result.error, undefined);
    assert.equal(result.status, 1, result.stderr);
  });
}
test("explicitly empty CFF owner fields pass", () => {
  const result = releaseCheck(
    readFileSync(new URL("../../CITATION.cff", import.meta.url), "utf8") +
      '\norcid: ""\ndoi: ""\ndate-released: ""\n',
    readFileSync(new URL("../../.zenodo.json", import.meta.url), "utf8"),
  );
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stderr);
});
const repoRoot = new URL("../../", import.meta.url).pathname;

function repositoryPackageList() {
  const listed = spawnSync(
    "git",
    [
      "ls-files",
      "src",
      "tests",
      "examples",
      "docs/guide",
      "spec",
      "tools/lint",
      "tools/gate.sh",
    ],
    { cwd: repoRoot, encoding: "utf8" },
  );
  assert.equal(listed.status, 0, listed.stderr);
  return [
    ".cargo_vcs_info.json",
    "CHANGELOG.md",
    "CITATION.cff",
    "Cargo.lock",
    "Cargo.toml",
    "Cargo.toml.orig",
    "LICENSE-APACHE",
    "LICENSE-MIT",
    "NOTICE",
    "PROVENANCE.md",
    "README.md",
    ...listed.stdout.split("\n").filter(Boolean),
  ];
}

function packageCheck(list, cargoExit = 0) {
  const root = mkdtempSync(join(tmpdir(), "teos10-package-"));
  try {
    const bin = join(root, "bin");
    mkdirSync(bin);
    writeFileSync(join(root, "list.txt"), `${list.join("\n")}\n`);
    writeFileSync(join(root, "Cargo.toml"), "[package]\n");
    writeFileSync(
      join(bin, "cargo"),
      `#!/bin/bash\n[[ "$*" == 'package --list --allow-dirty --offline' ]] || exit 64\ncat '${join(root, "list.txt")}'\nexit ${cargoExit}\n`,
    );
    chmodSync(join(bin, "cargo"), 0o755);
    const start = gate.indexOf('step "crates.io package: file list and size"');
    assert.ok(start >= 0, "package gate step exists");
    const end = gate.indexOf('\nstep "', start + 1);
    assert.ok(end > start, "package gate step has a boundary");
    return spawnSync(
      "/bin/bash",
      ["-ec", `step() { :; }\n${gate.slice(start, end)}`],
      {
        cwd: root,
        env: { PATH: `${bin}:${process.env.PATH}` },
        encoding: "utf8",
        timeout: 5000,
      },
    );
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test("package list of this repository passes and prints count and size", () => {
  const list = repositoryPackageList();
  const result = packageCheck(list);
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stderr);
  assert.match(
    result.stdout,
    new RegExp(
      `^crates\\.io package: ${list.length} files, archive \\d+ bytes$`,
      "m",
    ),
  );
});
test("package list with an extra path fails and names it", () => {
  const result = packageCheck([...repositoryPackageList(), "go/go.mod"]);
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /path not allowed in the package: go\/go\.mod/);
});
test("package list without LICENSE-MIT fails", () => {
  const result = packageCheck(
    repositoryPackageList().filter((path) => path !== "LICENSE-MIT"),
  );
  assert.equal(result.status, 1, result.stderr);
  assert.match(
    result.stderr,
    /required path missing from the package: LICENSE-MIT/,
  );
});
test("failing cargo package fails the package step", () => {
  const result = packageCheck(repositoryPackageList(), 1);
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /cargo package --list failed \(exit 1\)/);
});
function releaseWorkflowCheck(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(
    workflow,
    /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n/m,
  );
  assert.match(workflow, /^permissions:\n  contents: read\n\nenv:\n/m);
  assert.match(workflow, /^jobs:\n  check:\n/m);
  assert.doesNotMatch(workflow, /pull_request|schedule|branches/);
  assert.doesNotMatch(workflow, /secrets\./);
  const jobs = workflow.split(/^  (?=[\w-]+:$)/m);
  const check = jobs.find((job) => job.startsWith("check:"));
  const publish = jobs.find((job) => job.startsWith("publish-crate:"));
  assert.ok(check && publish, "jobs check and publish-crate exist");
  assert.doesNotMatch(check, /id-token/);
  assert.match(publish, /^\s+id-token: write$/m);
  assert.equal(workflow.match(/id-token/g)?.length, 1);
  assert.match(publish, /needs: check/);
  assert.match(publish, /if: startsWith\(github\.ref, 'refs\/tags\/v'\)/);
  assert.match(publish, /environment: crates-io/);
  assert.doesNotMatch(check, /tools\/gate\.sh/);
  assert.match(check, /cargo test --workspace --locked --release/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(check, /cargo package --locked/);
  assert.match(publish, /id: exists/);
  assert.match(publish, /index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}/);
  assert.match(publish, /id: auth/);
  assert.match(
    publish,
    /run: cargo publish --locked\n\s+if: steps\.exists\.outputs\.found == 'false'\n\s+env:\n\s+CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/,
  );
  assert.equal(workflow.match(/cargo publish --locked/g)?.length, 1);
  for (const line of workflow.split("\n").filter((l) => /\buses:/.test(l)))
    assert.match(line, /uses: [\w/-]+@[a-f0-9]{40} # (v[\d.]+|stable)$/);
}
const releaseWorkflow = () =>
  readFileSync(new URL("./release.yml", import.meta.url), "utf8");
test("release workflow publishes by trusted publishing from a tag only", () => {
  releaseWorkflowCheck(releaseWorkflow());
});
test("release workflow with a secrets token fails the check", () => {
  const workflow = releaseWorkflow().replace(
    "        env:\n          CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}\n",
    "        env:\n          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n",
  );
  assert.throws(() => releaseWorkflowCheck(workflow));
});
test("release workflow with id-token in the check job fails the check", () => {
  const workflow = releaseWorkflow()
    .replace(
      "    permissions:\n      contents: read\n      id-token: write\n",
      "    permissions:\n      contents: read\n",
    )
    .replace(
      "  check:\n    runs-on: ubuntu-24.04\n",
      "  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n",
    );
  assert.throws(() => releaseWorkflowCheck(workflow));
});
test("release workflow without the crates-io environment fails the check", () => {
  const workflow = releaseWorkflow().replace(
    "    environment: crates-io\n",
    "",
  );
  assert.throws(() => releaseWorkflowCheck(workflow));
});
test("release workflow whose check job runs the full gate fails the check", () => {
  const workflow = releaseWorkflow().replace(
    "      - run: cargo fetch --locked\n",
    "      - run: nice -n 10 tools/gate.sh\n      - run: cargo fetch --locked\n",
  );
  assert.throws(() => releaseWorkflowCheck(workflow));
});
test("CI runs setup, prerequisite tests and the gate on push and pull request", () => {
  const workflow = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
  assert.match(workflow, /^name: gate$/m);
  assert.match(
    workflow,
    /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\n/m,
  );
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  assert.match(
    workflow,
    /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt\n\s+rustup default 1\.100\.1/,
  );
  assert.doesNotMatch(workflow, /dtolnay\/rust-toolchain/);
  assert.match(
    workflow,
    /bash \.github\/workflows\/gate-setup\.sh[\s\S]*node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*nice -n 10 tools\/gate\.sh/,
  );
  const uses = workflow.split("\n").filter((line) => /\buses:/.test(line));
  assert.equal(uses.length, 3);
  for (const line of uses)
    assert.match(line, /uses: [\w/-]+@[a-f0-9]{40} # v[\d.]+$/);
});

const setup = readFileSync(new URL("./gate-setup.sh", import.meta.url), "utf8");
const lockedFiles = spawnSync(
  "git",
  ["ls-files", "Cargo.lock", "**/Cargo.lock"],
  {
    cwd: repoRoot,
    encoding: "utf8",
  },
);
assert.equal(lockedFiles.status, 0, lockedFiles.stderr);
const lockfiles = lockedFiles.stdout.trim().split("\n");

// Run the setup without downloads. Each stub reports its command and arguments.
function setupCommands(source = setup) {
  const root = mkdtempSync(join(tmpdir(), "teos10-setup-"));
  try {
    const bin = join(root, "bin");
    mkdirSync(bin);
    mkdirSync(join(root, ".github/workflows"), { recursive: true });
    writeFileSync(join(root, ".github/workflows/gate-setup.sh"), source);
    symlinkSync("/usr/bin/dirname", join(bin, "dirname"));
    for (const tool of [
      "sudo",
      "nice",
      "apt-get",
      "npm",
      "python3",
      "go",
      "rustup",
      "cargo",
      "git",
    ]) {
      let body = `printf '%s' '${tool}'; printf ' %s' "$@"; printf '\\n'`;
      if (tool === "sudo") body = 'exec "$@"';
      if (tool === "nice") body = 'shift 2; exec "$@"';
      if (tool === "git")
        body = `printf '%s\\0' ${lockfiles.map((file) => `'${file}'`).join(" ")}`;
      writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`);
      chmodSync(join(bin, tool), 0o755);
    }
    const result = spawnSync("/bin/bash", [".github/workflows/gate-setup.sh"], {
      cwd: root,
      env: { HOME: root, PATH: bin },
      encoding: "utf8",
      timeout: 5000,
    });
    assert.equal(result.error, undefined);
    assert.equal(result.status, 0, result.stderr);
    return result.stdout
      .split("\n")
      .filter(Boolean)
      .map((line) => line.split(" "));
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

// Package names describe the commands provided by Ubuntu, not stored runner state.
const aptTools = {
  "gcc-aarch64-linux-gnu": ["aarch64-linux-gnu-gcc"],
  "qemu-user": ["qemu-aarch64"],
  "build-essential": ["c++", "cc", "g++", "gcc"],
  "clang-tidy": ["clang-tidy"],
  cppcheck: ["cppcheck"],
  gnucobol: ["cobc"],
  "gcc-mingw-w64-x86-64": ["x86_64-w64-mingw32-gcc"],
  "libffi-platypus-perl": ["FFI::Platypus"],
  "libperl-critic-perl": ["perlcritic"],
  "libtest2-suite-perl": ["Test2::V0"],
  "octave-dev": ["mkoctfile"],
  "openjdk-25-jdk-headless": ["jar", "java", "javac", "javadoc"],
  octave: ["octave"],
  perltidy: ["perltidy"],
  "python3-venv": ["venv", "ensurepip"],
  "python3-dev": ["Python.h"],
  wine: ["wine"],
  wine64: ["wine64"],
};
const versionedTools = {
  "ruff==0.17.6": ["ruff"],
  "pytest==9.2.0": ["pytest"],
  "miss_hit==0.9.44": ["mh_lint", "mh_metric", "mh_style"],
  "maturin==1.16.0": ["maturin"],
  "typescript@5.9.3": ["tsc"],
  "eslint@9.39.5": ["eslint"],
  "prettier@3.10.2": ["prettier"],
  "typescript-eslint@8.74.0": ["typescript-eslint"],
  "@types/node@22.20.7": ["@types/node"],
  "mvdan.cc/gofumpt@v0.8.0": ["gofumpt"],
  "golang.org/x/tools/cmd/goimports@v0.31.0": ["goimports"],
  "honnef.co/go/tools/cmd/staticcheck@v0.8.2": ["staticcheck"],
  "github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0": [
    "golangci-lint",
  ],
};
function checkSetup(commands) {
  const provides = new Set();
  for (const [program, ...args] of commands) {
    if (program === "apt-get" && args[0] === "install") {
      assert.ok(
        args.includes("--no-install-recommends"),
        "apt needs --no-install-recommends",
      );
      for (const [pkg, names] of Object.entries(aptTools))
        if (args.includes(pkg)) for (const name of names) provides.add(name);
    }
    const installs =
      (program === "python3" &&
        args.slice(0, 3).join(" ") === "-m pip install") ||
      ((program === "npm" || program === "go") && args[0] === "install");
    if (installs)
      for (const [pkg, names] of Object.entries(versionedTools))
        if (args.includes(pkg)) for (const name of names) provides.add(name);
  }
  const missing = [
    ...Object.values(aptTools).flat(),
    ...Object.values(versionedTools).flat(),
  ].filter((name) => !provides.has(name));
  assert.equal(missing.length, 0, `setup must install ${missing.join(", ")}`);
  for (const target of targets)
    assert.ok(
      commands.some(
        ([program, ...args]) =>
          program === "rustup" &&
          args[0] === "target" &&
          args[1] === "add" &&
          args.includes(target),
      ),
      `setup must install ${target}`,
    );
  for (const lock of lockfiles) {
    const manifest = lock.replace(/Cargo\.lock$/, "Cargo.toml");
    assert.ok(
      commands.some(
        ([program, ...args]) =>
          program === "cargo" &&
          args[0] === "fetch" &&
          args.includes("--locked") &&
          args[args.indexOf("--manifest-path") + 1] === manifest,
      ),
      `setup must fetch ${lock}`,
    );
  }
  return provides;
}

test("setup supplies the tools, modules, targets and every tracked Cargo.lock", () => {
  const provided = checkSetup(setupCommands());
  // These commands ship in the Ubuntu image or the pinned workflow toolchains.
  const imageTools =
    "cargo rustup dotnet node go perl prove podchecker python3 bash git awk cmp cp diff dirname find grep ls mkdir mktemp nice sed sort tail tar wc".split(
      " ",
    );
  const required = gate
    .match(/for tool in c\+\+[\s\S]*?; do/)[0]
    .replace(/\\\n/g, " ")
    .replace(/^for tool in |; do$/g, "")
    .trim()
    .split(/\s+/);
  assert.deepEqual(required, tools);
  for (const tool of [...required, "maturin", "podchecker"])
    assert.ok(
      provided.has(tool) || imageTools.includes(tool),
      `setup must supply ${tool}`,
    );
});

for (const name of [
  ...Object.values(aptTools).flat(),
  ...Object.values(versionedTools).flat(),
  ...targets,
  ...lockfiles,
]) {
  test(`setup regression names missing prerequisite ${name}`, () => {
    const commands = setupCommands();
    checkSetup(commands);
    const pkg = Object.entries({ ...aptTools, ...versionedTools }).find(
      ([, names]) => names.includes(name),
    )?.[0];
    const changed = commands.map((args) =>
      args.filter(
        (arg) =>
          arg !== (pkg || name) &&
          arg !== name.replace(/Cargo\.lock$/, "Cargo.toml"),
      ),
    );
    assert.throws(() => checkSetup(changed), {
      message: new RegExp(name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")),
    });
  });
}

test("gate jobs fetch history for the pyo3 workspace test", () => {
  for (const file of ["ci.yml"]) {
    const workflow = readFileSync(new URL(file, import.meta.url), "utf8");
    assert.match(
      workflow,
      /uses: actions\/checkout@[^\n]+\n\s+with:\n\s+fetch-depth: 0/,
    );
  }
});
