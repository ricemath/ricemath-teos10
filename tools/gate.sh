#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export RICEMATH_JS_TOOLS="$JS_TOOLS"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
# The Ada coding rules tool (gnatcheck) is installed in a folder that is not on the default PATH.
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  export PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
fi
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() {
  if [ "$1" = qemu-aarch64 ] && command -v qemu-aarch64-static >/dev/null 2>&1; then
    return
  fi
  command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"
}
require_target() {
  local installed
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  case $'\n'"$installed"$'\n' in
    *$'\n'"$1"$'\n'*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}

for tool in c++ aarch64-linux-gnu-gcc cargo cc clang-tidy cobc cppcheck g++ gcc go gofumpt goimports golangci-lint \
  dotnet jar java javac javadoc mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove \
  python3 qemu-aarch64 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
for target in aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
step "joined files of the tasks"
python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write

# Scratch, build and object files must not be tracked. In a git checkout the list is git ls-files;
# in a copy without git it is every file of that copy, except target/ and .git/.
step "vendored shared number crate matches its SNAPSHOT (standard-library check)"
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_core_snapshot.py --self-test

step "tracked scratch and build files"
scratch_list() {
  if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    git ls-files
  else
    find . \( -path ./target -o -path ./.git \) -prune -o -type f -print | sed 's|^\./||'
  fi
}
scratch_re='(^|/)(\.grok-write-[^/]*|[^/]*\.orig|[^/]*\.tmp|\.scratch[^/]*/.*|perl/blib/.*|perl/pm_to_blib|perl/MYMETA\..*|python/build/.*|obj/.*)$|\.(o|so|a|dll|exe|class|pyc)$'
if scratch_hits=$(scratch_list | grep -E "$scratch_re"); then
  printf '%s\n' "$scratch_hits" >&2
  fail "tracked scratch or build files (remove them with git rm and keep them in .gitignore)"
fi

perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"
for tool in eslint prettier; do require_tool "$tool"; done
for module in @types/node typescript-eslint; do
  [ -d "$JS_TOOLS/node_modules/$module" ] || fail "required JavaScript module $module is missing"
done

step "basics: files, versions, workflows, links, words, package (standard-library check)"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "third-party notices: NOTICE holds the licence texts of the compiled crates"
python3 -I tools/third_party_notices.py --check || fail "NOTICE is old (run python3 -I tools/third_party_notices.py --write)"
python3 -I tools/check_notice_copies.py || fail "NOTICE copies or package copy steps are wrong"

step "workflow actions are pinned by full commit hash"
uses_pattern='^[[:space:]-]*uses:'
pinned_pattern='^[[:space:]-]*uses: [[:alnum:]_.-]+/[[:alnum:]_.-]+(/[[:alnum:]_./-]+)?@[[:xdigit:]]{40} # [^[:space:]].*$'
for workflow in .github/workflows/*.yml; do
  [ -f "$workflow" ] || continue
  while IFS= read -r line || [ -n "$line" ]; do
    if [[ "$line" =~ $uses_pattern ]] && [[ ! "$line" =~ $pinned_pattern ]]; then
      fail "workflow action must be pinned by full commit hash with a tag comment: $workflow: $line"
    fi
  done < "$workflow"
done

step "action pins: no known-bad publish pin, every uses sha is 40 lowercase hex"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py .github/workflows/*.yml

step "npm workflow: publish only on tag npm-v*, dry run on a manual run, environment npm"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "release-ci emulated job: every cross test step has the cross settings file (standard-library check)"
python3 -I tools/check_cross_settings.py --self-test
python3 -I tools/check_cross_settings.py .github/workflows/release-ci.yml .github/cross.toml

step "workflows do not name retired macOS runners (macos-13, macos-14)"
retired_runner_pattern='macos-1[34]([^0-9]|$)'
for workflow in .github/workflows/*.yml; do
  [ -f "$workflow" ] || continue
  if grep -n -E "$retired_runner_pattern" "$workflow"; then
    fail "retired macOS runner (macos-13 or macos-14) in $workflow: use macos-15-intel or macos-15"
  fi
done

step "wheels.yml: py-v* trigger, publish job, id-token scope, version check, pinned actions"
python3 -I - <<'PYWHEELS'
import re
from pathlib import Path

path = Path(".github/workflows/wheels.yml")
text = path.read_text(encoding="utf-8")
lines = text.splitlines()


def require(condition, message):
    if not condition:
        raise SystemExit(f"wheels.yml: {message}")


# Tag triggers: py-v* only, and no v* tag trigger (the Rust tag must not start the workflow).
tag_patterns = re.findall(r'^\s*-\s*"([^"]+)"\s*$', text, re.MULTILINE)
require("py-v*" in tag_patterns, "trigger must include tag py-v*")
require(not any(p == "v*" or p.startswith("v*") for p in tag_patterns), "a v* tag trigger must not start it")
require(re.search(r"^  workflow_dispatch:\s*$", text, re.MULTILINE) is not None, "workflow_dispatch trigger is missing")

# Split jobs: each top-level key under "jobs:" starts at two-space indent.
jobs_start = lines.index("jobs:")
jobs = {}
current = None
for line in lines[jobs_start + 1:]:
    match = re.match(r"^  ([A-Za-z_][\w-]*):\s*$", line)
    if match:
        current = match.group(1)
        jobs[current] = []
    elif current is not None:
        jobs[current].append(line)
require("publish" in jobs, "job publish is missing")
# A job whose artifacts are all named extra- is not a wheel build: publish does not take it.
def extra_only(body):
    names = re.findall(r"^\s+name: (extra-.+)$", "\n".join(body), re.MULTILINE)
    return bool(names) and "wheels-" not in "\n".join(body)


build_jobs = [name for name in jobs if name != "publish" and not extra_only(jobs[name])]
for name in ("sdist", "freethreaded"):
    require(name in jobs and extra_only(jobs[name]), f"job {name} must exist and name its artifacts extra-")
require(build_jobs, "no build job")
publish = "\n".join(jobs["publish"])

needs = re.search(r"^    needs:\s*(.+)$", publish, re.MULTILINE)
require(needs is not None, "publish job has no needs")
needed = [n.strip() for n in needs.group(1).strip("[]").split(",")]
require(all(name in needed for name in build_jobs), "publish must need every build job")
require("startsWith(github.ref, 'refs/tags/py-v')" in publish, "publish must run only on a py-v tag")
require(re.search(r"^      name: pypi$", publish, re.MULTILINE) is not None, "publish environment must be pypi")
require("url: https://pypi.org/p/pyrmathteos10" in publish, "publish environment url must name pyrmathteos10")
require("pypa/gh-action-pypi-publish@" in publish, "publish must use pypa/gh-action-pypi-publish")
require("packages-dir: dist" in publish, "publish must set packages-dir: dist")
require("pattern: wheels-*" in publish and "merge-multiple: true" in publish, "publish must download wheels-* artifacts")
require("tomllib" in publish and 'refs/tags/py-v' in publish, "publish must check the version against the tag")
require("pyrmathteos10-*" in publish, "publish must check the dist file names")

# id-token: write only in publish.
for name, body in jobs.items():
    has_id_token = any("id-token: write" in line for line in body)
    require(has_id_token == (name == "publish"), f"id-token: write is allowed only in publish (job {name})")

# Every uses: line is pinned to a 40-hex commit with a version comment.
uses_lines = [line for line in lines if re.match(r"^\s*-?\s*uses:", line)]
require(uses_lines, "no uses lines")
for line in uses_lines:
    require(re.search(r"@[0-9a-f]{40} # v\S+\s*$", line) is not None, f"unpinned action: {line.strip()}")
print(f"wheels.yml: {len(uses_lines)} actions pinned, publish job checked")
PYWHEELS

step "release files: python/pyproject.toml version equals the crate version"
python3 -I tools/lint/check_python_version.py || fail "python/pyproject.toml version differs from Cargo.toml"

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PYRELEASE'
import json
import re
from pathlib import Path


def require(condition, message):
    if not condition:
        raise SystemExit(f"release files: {message}")


citation = Path("CITATION.cff").read_text(encoding="utf-8")
fields = {}
for line in citation.splitlines():
    match = re.fullmatch(r"(?:\s*-?\s*)?([\w-]+):\s*(.*?)\s*", line)
    if match:
        key, value = match.groups()
        if key in {"orcid", "doi", "date-released"}:
            require(value == '\"\"', f"CITATION.cff {key} must be empty")
        if not line.startswith((" ", "-")):
            require(key not in fields, f"CITATION.cff duplicate {key}")
            fields[key] = value

require(fields.get("cff-version") == "1.2.0", "CITATION.cff cff-version must be 1.2.0")
require(fields.get("license") == '\"MIT OR Apache-2.0\"', "CITATION.cff license must be MIT OR Apache-2.0")
title = fields.get("title", "").strip('\"')
require(bool(title), "CITATION.cff title is missing")
zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
require(zenodo.get("title") == title, ".zenodo.json title must match CITATION.cff")
require(zenodo.get("license") == "MIT OR Apache-2.0", ".zenodo.json license must be MIT OR Apache-2.0")
for key in ("doi", "publication_date"):
    require(zenodo.get(key) == "", f".zenodo.json {key} must be empty")
creators = zenodo.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json creators are missing")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "", ".zenodo.json creator orcid must be empty")
PYRELEASE

step "crates.io package: file list and size"
python3 -I - <<'PYPACKAGE'
import os
import subprocess
import tarfile
import tempfile
from pathlib import Path

LIMIT = 5_000_000
ALLOWED = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/")
# Paths outside FOLDERS that a test reads (Cargo.toml include, docs/release-checklist-0.1.md).
EXTRA = ("docs/guide/", "spec/", "tools/gate.sh", "tools/lint/")
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")


def require(condition, message):
    if not condition:
        raise SystemExit(f"crates.io package: {message}")


def allowed(path):
    if path in ALLOWED:
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra))
               for extra in (*FOLDERS, *EXTRA))


result = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline"],
    capture_output=True, text=True, check=False,
)
require(result.returncode == 0,
        f"cargo package --list failed (exit {result.returncode}): {result.stderr.strip()}")
paths = [line.strip() for line in result.stdout.splitlines() if line.strip()]
for path in paths:
    require(allowed(path), f"path not allowed in the package: {path}")
for path in REQUIRED:
    require(path in paths, f"required path missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if Path(path).is_file():
                tar.add(path)
    size = Path(archive).stat().st_size
finally:
    Path(archive).unlink()
require(size <= LIMIT, f"archive is {size} bytes, larger than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PYPACKAGE

step "crates.io package: unpack it and run its tests with only the build tools on PATH"
bash tools/package_test.sh

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "user pages: functions.md sections, shared lines, banned text (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "bibliography: sources and method of each public function (standard-library check)"
python3 -I tools/bibliography.py --check

step "user text has no task names, no plan row and no private file names (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "public functions keep Usage, Examples, See also and Errors rustdoc sections"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "ARM64 required tools and target"
AARCH64_QEMU=qemu-aarch64
if ! command -v "$AARCH64_QEMU" >/dev/null 2>&1 && command -v qemu-aarch64-static >/dev/null 2>&1; then
  AARCH64_QEMU=qemu-aarch64-static
fi
for tool in "$AARCH64_QEMU" aarch64-linux-gnu-gcc; do
  require_tool "$tool"
done
for target in aarch64-unknown-linux-gnu; do
  require_target "$target"
done
node --test tests/gate_neon.mjs

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
for f in $(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort); do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "batch benchmark document and README checks"
cargo test --offline --locked $J --bench batch

step "validation report is current"
cargo run --offline --locked $J -q --example validation_report | cmp - docs/validation-report.json

step "SIMD kernels and forced scalar fallback"
cargo clippy --offline --locked $J --all-targets --features simd -- -D warnings
cargo test --offline --locked $J --features simd
RM_TEOS10_FORCE_SCALAR=1 cargo test --offline --locked $J --features simd --test batch
cargo test --offline --locked $J --no-default-features --features simd --test batch

step "ARM64 NEON clippy and batch tests under QEMU"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
# Find the cross libc prefix for the emulator's dynamic loader.
aarch64_libc=$(aarch64-linux-gnu-gcc -print-file-name=libc.so.6)
aarch64_prefix=$(cd "$(dirname "$aarch64_libc")/.." && pwd)
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$AARCH64_QEMU -L $aarch64_prefix"
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --all-targets --features simd -- -D warnings
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --test batch
RM_TEOS10_FORCE_SCALAR=1 cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
python3 -I tools/gen_capi_propagate.py --check
python3 -I tools/gen_capi_measured.py --check
python3 -I tools/gen_keep.py --check
python3 -I tools/gen_wasm_uncertain.py --check

step "Language functions match the C header"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-teos10-capi
mkdir -p target/capi
python3 -I tools/check_language_functions.py --exports target/release/libricemath_teos10_capi.so

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_teos10_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/propagate.c target/release/libricemath_teos10_capi.a -ldl -lpthread -lm -o target/capi/propagate
target/capi/propagate

step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-teos10-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_teos10_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_teos10_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_teos10_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

step "C library: parts list and pkg-config file of the C archive"
sbom_dir=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-teos10-capi "$sbom_dir/capi.cdx.json"
test -s "$sbom_dir/capi.cdx.json"
pc_dir=$(mktemp -d)
mkdir -p "$pc_dir/include" "$pc_dir/lib"
cp capi/include/*.h "$pc_dir/include/"
cp target/release/libricemath_teos10_capi.so "$pc_dir/lib/"
python3 -I tools/c_pkg_config.py "$pc_dir" ricemath_teos10_capi
PKG_CONFIG_PATH="$pc_dir/lib/pkgconfig" pkg-config --exists ricemath_teos10_capi
# shellcheck disable=SC2046
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c -o "$pc_dir/example" -Wl,-rpath,"$pc_dir/lib" $(PKG_CONFIG_PATH="$pc_dir/lib/pkgconfig" pkg-config --cflags --libs ricemath_teos10_capi)
"$pc_dir/example" > "$pc_dir/example.actual"
diff -u target/capi/example.expected "$pc_dir/example.actual"
find "$sbom_dir" "$pc_dir" -delete

step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff-python.toml python && ruff format --config tools/lint/ruff-python.toml --check python

step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-teos10-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_TEOS10_LIB="$PWD/target/release/libricemath_teos10_capi.so" RICEMATH_TEOS10_RESULTS="$PWD/target/python/fixture_results.tsv" RICEMATH_TEOS10_HEADER_REFERENCE="$PWD/target/python/header_reference.tsv" python3 -m pytest -q -p no:cacheprovider python/tests

step "Python: pyo3 module pyrmathteos10._native_pyo3 (fmt, clippy, develop build, tests)"
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
cargo build --offline --locked $J --manifest-path python/pyo3/Cargo.toml
rm -rf target/pyo3 && mkdir -p target/pyo3/pyrmathteos10
cp python/pyo3/target/debug/lib_native_pyo3.so target/pyo3/pyrmathteos10/_native_pyo3.abi3.so
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_TEOS10_LIB="$PWD/target/release/libricemath_teos10_capi.so" timeout 60 python3 python/tests/freezing_air.py "$PWD/target/pyo3/pyrmathteos10"
pyo3_added=$(git log --format=%H -S 'exclude = ["python/pyo3"]' -- Cargo.toml | tail -n 1)
[ -n "$pyo3_added" ] || fail "no commit adds the pyo3 workspace exclude"
# Keep the historical comparison, with the authorized optional SIMD feature.
git show "$pyo3_added^:Cargo.toml" | sed '/^std = \[\]$/a simd = []' > target/pyo3/root-base.toml
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_TEOS10_LIB="$PWD/target/release/libricemath_teos10_capi.so" RICEMATH_TEOS10_PYO3_ROOT_BASE="$PWD/target/pyo3/root-base.toml" RICEMATH_TEOS10_PYO3_DIR="$PWD/target/pyo3/pyrmathteos10" RICEMATH_TEOS10_PYO3_REQUIRED=1 timeout 60 python3 -m pytest -q -p no:cacheprovider python/tests/test_bdd_pyo3_package.py python/tests/test_bdd_pyo3_errors.py python/tests/test_bdd_pyo3_surface.py

step "Python: maturin wheel (pyo3 module and ctypes layer), install and replay through pyo3"
command -v maturin >/dev/null 2>&1 || fail "required tool maturin is missing"
bash tools/python/stage_licences.sh
cmp python/LICENSE-MIT LICENSE-MIT
cmp python/LICENSE-APACHE LICENSE-APACHE
cmp python/NOTICE NOTICE
rm -rf target/wheels target/wheel-venv target/wheel-test
(cd python && maturin build --quiet --release --locked --offline --compatibility linux --out ../target/wheels)
python3 -I tools/python/check_wheel_licences.py target/wheels || fail "wheel: licence files are missing or differ from the root"
wheel_file=$(ls target/wheels/pyrmathteos10-0.1.2-cp311-abi3-*.whl)
[ "$(ls target/wheels | wc -l)" = 1 ] || fail "wheel: expected one pyrmathteos10-0.1.2-cp311-abi3 wheel"
echo "wheel: $wheel_file"
python3 -m venv --clear target/wheel-venv
target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index "$wheel_file"
mkdir -p target/wheel-test
root="$PWD"
venv_python="$root/target/wheel-venv/bin/python"
(
  cd target/wheel-test
  unset RICEMATH_TEOS10_LIB
  "$venv_python" -I -c 'import pathlib, sys, pyrmathteos10; p = pathlib.Path(pyrmathteos10.__file__).resolve(); assert "wheel-venv" in p.parts, p; assert "pyrmathteos10._native_pyo3" in sys.modules; print("wheel: imports", p, "with pyrmathteos10._native_pyo3")'
  PYTHONPATH="$(python3 -c 'import pytest, pathlib; print(pathlib.Path(pytest.__file__).parents[1])')" PYTHONDONTWRITEBYTECODE=1 RICEMATH_TEOS10_WHEEL_INSTALLED=1 RICEMATH_TEOS10_WHEEL_FILE="$root/$wheel_file" RICEMATH_TEOS10_RESULTS="$root/target/python/fixture_results.tsv" timeout 60 "$venv_python" -m pytest -q -p no:cacheprovider --import-mode=importlib --rootdir=. "$root/python/tests/test_replay.py" "$root/python/tests/test_bdd_pyo3_wheel.py"
)

step "Python: source package holds the Rust sources and no built library; install with no C library, replay"
rm -rf target/sdist && mkdir -p target/sdist
bash tools/python/build_sdist.sh target/sdist
python3 -I - <<'PYSDIST'
import tarfile
from pathlib import Path

archive = next(Path("target/sdist").glob("*.tar.gz"))
with tarfile.open(archive) as tar:
    names = [member.name.split("/", 1)[1] for member in tar.getmembers() if "/" in member.name]


def need(condition, message):
    if not condition:
        raise SystemExit(f"sdist: {message}")


for wanted in ("src/lib.rs", "capi/src/lib.rs", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs",
               "Cargo.lock", "python/pyo3/Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE"):
    need(wanted in names, f"{wanted} is missing")
bad = [n for n in names if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
need(not bad, f"built files in the source package: {bad}")
print(f"sdist: {archive.name} holds {len(names)} files, no built library")
PYSDIST
bash tools/python/sdist_install_check.sh target/sdist target/python/fixture_results.tsv
cargo check --offline --locked $J --manifest-path python/pyo3/Cargo.toml --no-default-features --features free-threaded

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build (f64 and f32)"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-teos10-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_teos10_wasm.wasm target/wasm/ricemath_teos10_wasm.wasm
node wasm/tests/check-types.mjs target/wasm/ricemath_teos10_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-teos10-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_teos10_wasm.wasm < target/wasm/fixture_results.tsv
node wasm/tests/reference.mjs target/wasm/ricemath_teos10_wasm.wasm
node wasm/tests/uncertain.mjs target/wasm/ricemath_teos10_wasm.wasm
node wasm/tests/bulk.mjs target/wasm/ricemath_teos10_wasm.wasm
node --test wasm/tests/readme.mjs

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_teos10_wasm.wasm > target/wasm/example.actual
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for f in go/testdata/fixtures/*; do
  cmp -s "$f" "tests/fixtures/${f##*/}" || fail "$f differs from tests/fixtures/${f##*/}"
done

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
lint_base="${XDG_CACHE_HOME:-${HOME:-/nonexistent}/.cache}"
if [ -z "${GOLANGCI_LINT_CACHE:-}" ] && ! { [ -d "$lint_base/golangci-lint" ] && [ -w "$lint_base/golangci-lint" ]; } \
  && ! { [ -d "$lint_base" ] && [ -w "$lint_base" ]; } \
  && ! { [ -d "${HOME:-/nonexistent}" ] && [ -w "${HOME:-/nonexistent}" ]; }; then
  export GOLANGCI_LINT_CACHE="${TMPDIR:-/tmp}/golangci-lint-cache-$(id -u)"
fi
(cd go && golangci-lint run --build-tags ricemath_capi --allow-serial-runners ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
tar -cf - go | tar -xf - -C "$tmp"
(cd "$tmp/go" && unset RICEMATH_REPO_TESTS && export CGO_ENABLED=0 &&
  test "$(go list -m)" = ricemath.com/teos10 &&
  go build ./... && go vet ./... && go test -count=1 ./... && go mod tidy -diff)
rm -rf "$tmp"

step "C#: build, format and tests (csharp/, no package source)"
dotnet build csharp/tests/RiceMath.Teos10.Tests.csproj --nologo -v q
dotnet format csharp/tests/RiceMath.Teos10.Tests.csproj --verify-no-changes --no-restore
RICEMATH_TEOS10_LIB="$PWD/target/release/libricemath_teos10_capi.so" timeout 120 dotnet run --no-build --project csharp/tests/RiceMath.Teos10.Tests.csproj

step "C#: NuGet package for this platform in target/, replay against the package only"
rid=$(bash csharp/package.sh host-rid)
bash csharp/package.sh stage "$rid" target/release/libricemath_teos10_capi.so
bash csharp/package.sh pack
timeout 300 bash csharp/package.sh replay
python3 -I csharp/check_workflow.py .github/workflows/nuget.yml

step "C#: pack.sh builds the package and replays the fixtures against it"
bash csharp/pack.sh

step "Ada: no 'Epsilon attribute (use 'Model_Epsilon, the machine epsilon)"
if grep -rnI "'Epsilon\b" ada; then
  fail "ada/ uses the attribute 'Epsilon at the lines above; use 'Model_Epsilon instead"
fi

step "Ada: uncertainty forms cover the C headers; the user-page examples are current"
cargo test --offline --locked $J --test ada_uncertain_coverage
cargo test --offline --locked $J --test xll_uncertain_coverage
cargo test --offline --locked $J --test xll_uncertain_part2_coverage
python3 -I tools/gen_ada_uncertain_docs.py --check

step "Ada: build, format, lint, SPARK and AUnit"
bash ada/gate.sh
node --test ada/tests/gate.mjs

step "COBOL: generated files are current; all programs of cobol/tests build and pass (cobc is required)"
python3 -I cobol/tools/gen_dispatch.py --check
python3 -I cobol/tools/gen_uncertain.py --check
command -v cobc >/dev/null 2>&1 || fail "required tool cobc (GnuCOBOL 3 or later) is missing"
mkdir -p target/cobol
cargo run --offline --locked --quiet --release -p ricemath-teos10-wasm --example fixture_results > target/cobol/results.tsv
for prog in freezing_air turner_profile profiles uncertain replay; do
  cobc -x -free -fstatic-call -I cobol/copybooks -I cobol/tests "cobol/tests/$prog.cob" \
    -L target/release -l ricemath_teos10_capi -o "target/cobol/$prog"
  RICEMATH_TEOS10_RESULTS="$PWD/target/cobol/results.tsv" LD_LIBRARY_PATH="$PWD/target/release" timeout 120 "target/cobol/$prog"
done

step "Fortran: generated files are current; fpm builds and runs the tests and the example"
bash fortran/gate.sh

mapfile -t PERL_FILES < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)

step "Perl: perl -c and podchecker (perl/)"
for f in "${PERL_FILES[@]}"; do
  perl -Iperl/lib -c "$f"
  if [[ "$f" == *.pm ]]; then
    if ! pod_output=$(podchecker -warnings -warnings "$f" 2>&1); then
      printf '%s\n' "$pod_output"; exit 1
    fi
    if printf '%s\n' "$pod_output" | grep -Eq '\*\*\* (WARNING|ERROR)'; then
      printf '%s\n' "$pod_output"; exit 1
    fi
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perl -ne '
  if (/##\s*no\s+critic\b/
      && !/##[ ]no[ ]critic[ ]\([A-Za-z]\w*(?:::\w+)+(?:[ ,]+[A-Za-z]\w*(?:::\w+)+)*\)[ ]--[ ]\S/) {
    die "$ARGV:$.: no critic requires named policies and a -- reason\n";
  }
  close ARGV if eof;
' "${PERL_FILES[@]}"
perlcritic --profile perl/.perlcriticrc "${PERL_FILES[@]}"

step "Perl: perltidy -st shows no change"
for f in "${PERL_FILES[@]}"; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-teos10-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-teos10-wasm --example fixture_results > target/perl/fixture_results.tsv
# The gate runs every Perl test against the built library: none may skip.
RICEMATH_TEOS10_LIB="$PWD/target/release/libricemath_teos10_capi.so" RICEMATH_TEOS10_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -v -I perl/lib -r perl/t 2>&1 | tee target/perl/prove.log >/dev/null || fail "Perl tests failed (see target/perl/prove.log)"
! grep -E 'skipped|# skip' target/perl/prove.log || fail "a Perl test skipped in the gate (see target/perl/prove.log)"

step "Perl: standalone CPAN tarball test outside the repository"
PERL_LIB_FILE="$PWD/target/release/libricemath_teos10_capi.so"
PERL_BUILD=$(mktemp -d)
PERL_UNPACK=$(mktemp -d)
cp -R perl "$PERL_BUILD/perl"
(cd "$PERL_BUILD/perl" && perl Makefile.PL && make distcheck && make dist)
tar -xzf "$PERL_BUILD/perl/Math-RiceMath-Teos10-v0.1.2.tar.gz" -C "$PERL_UNPACK"
(cd "$PERL_UNPACK/Math-RiceMath-Teos10-v0.1.2" && perl Makefile.PL && RICEMATH_TEOS10_LIB="$PERL_LIB_FILE" make test)
rm -rf "$PERL_BUILD" "$PERL_UNPACK"

step "R: build and install r/ into a temporary library, then run testthat"
R_BIN="$HOME/.local/rlang/bin"
PATH_BEFORE_R="$PATH"
[[ -d "$R_BIN" ]] && PATH="$R_BIN:$PATH"
command -v Rscript >/dev/null 2>&1 || fail "required tool Rscript is missing (PATH or $R_BIN)"
command -v R >/dev/null 2>&1 || fail "required tool R is missing (PATH or $R_BIN)"
Rscript -e 'quit(status = !requireNamespace("testthat", quietly = TRUE))' || fail "required R package testthat is missing"
cargo build --offline --locked $J --release -p ricemath-teos10-capi
R_LIB=$(mktemp -d)
RM_ROOT="$PWD" R CMD INSTALL --no-docs --library="$R_LIB" r
mkdir -p target/r
cargo run --offline --locked $J --quiet -p ricemath-teos10-wasm --example fixture_results > target/r/fixture_results.tsv
# The gate runs every R test against the built library with the fixture results: none may skip.
RM_ROOT="$PWD" RICEMATH_TEOS10_RESULTS="$PWD/target/r/fixture_results.tsv" LD_LIBRARY_PATH="$PWD/target/release" R_LIBS="$R_LIB" Rscript -e 'library(testthat); library(ricemathteos10); r <- as.data.frame(test_dir("r/tests/testthat", reporter = "silent", stop_on_failure = FALSE)); cat(sprintf("R tests: %d expectations, %d failed, %d errors, %d skipped\n", sum(r$nb), sum(r$failed), sum(r$error), sum(r$skipped))); quit(status = as.integer(sum(r$failed) > 0 || any(r$error) || any(r$skipped)))' || fail "R tests failed or skipped (r/tests/testthat)"
rm -rf "$R_LIB"
# The R tool folder holds its own compiler: take it off PATH so later steps use the system tools.
PATH="$PATH_BEFORE_R"

step "MATLAB: generated files match the C header"
M_START=$SECONDS
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
python3 -I - <<'PYMATLAB'
from pathlib import Path
import re
for path in (*Path("matlab").rglob("*.m"), *Path("matlab").rglob("*.cfg")):
    for line in path.read_text().splitlines():
        if "mh:ignore_style" in line and not re.search(r"mh:ignore_style -- \S", line):
            raise SystemExit(f"{path}: lint exception needs a -- reason")
        if "pragma Justify" in line and not re.search(
            r'pragma Justify\(mh_metric, "[^"]+", "[^"\s][^"]*"\);', line
        ):
            raise SystemExit(f"{path}: metric exception needs a reason")
PYMATLAB
for t in mh_style mh_lint mh_metric; do
  if "$t" --help | grep -q -- --ci; then "$t" --single --ci matlab; else "$t" --single --brief matlab; fi
done

step "MATLAB: MEX gateway C lint"
MW="-Wall -Wextra -Wpedantic -Werror"
MI="-Icapi/include -Imatlab/src -Imatlab/generated"
OCT_INC="$(mkoctfile -p OCTINCLUDEDIR)"
gcc -std=c99 $MW -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $MI -isystem "$OCT_INC" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $MI -isystem "$OCT_INC"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $MI matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-teos10-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_teos10_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_teos10_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-teos10-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_TEOS10_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
echo "MATLAB steps: $((SECONDS - M_START)) s"

E_START=$SECONDS

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "SKIPPED: excel/tools/addin.mjs is not present; functions.json"
fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly \
  --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess \
  --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
python3 -I - <<'PYEXCEL'
from pathlib import Path
import re
for path in Path("excel").rglob("*"):
    if path.suffix not in {".ts", ".js", ".mjs"}:
        continue
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if "eslint-disable" in line and not re.fullmatch(
            r"\s*// eslint-disable-next-line [@\w/-]+(?:,\s*[@\w/-]+)* -- \S.*", line
        ):
            raise SystemExit(f"{path}:{number}: eslint-disable needs named rules and a -- reason")
PYEXCEL
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "SKIPPED: excel/manifest.xml is not present; manifest check"
fi

step "Excel: custom functions under Node over the wasm module"
RICEMATH_TEOS10_WASM="$PWD/target/wasm/ricemath_teos10_wasm.wasm" RICEMATH_TEOS10_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "SKIPPED: excel/tools/addin.mjs is not present; add-in build"
fi
echo "Excel steps: $((SECONDS - E_START)) s"

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu

XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -static -Icapi/include -Iexcel-xll/src"
XLL_START=$SECONDS
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-teos10-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-teos10-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_teos10_capi.a"
# -static-libgcc: a shared add-in otherwise imports libgcc_s_seh-1.dll, and wine LoadLibrary returns 126.
$XLL_CC $XLL_FLAGS -shared -static-libgcc excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_teos10.xll
$XLL_CC $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_SYSTEM=$(dirname "$($XLL_CC -print-file-name=libkernel32.a)")/../include
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -isystem "$XLL_SYSTEM" -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-teos10-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_teos10.xll target/xll/fixture_results.tsv tests/fixtures
echo "XLL steps: $((SECONDS - XLL_START)) s"

step "Java: javac -Xlint:all -Werror, tests and javadoc"
cargo build --offline --locked $J --release -p ricemath-teos10-capi
JAVA_OUT=target/java
mkdir -p "$JAVA_OUT/classes" "$JAVA_OUT/test" "$JAVA_OUT/doc"
javac -Xlint:all -Werror --release 22 -d "$JAVA_OUT/classes" java/src/main/java/com/ricemath/teos10/*.java
javac -Xlint:all -Werror --release 22 -cp "$JAVA_OUT/classes" -d "$JAVA_OUT/test" java/src/test/java/com/ricemath/teos10/*.java
for t in Coverage Error Threads Replay Measured MeasuredOverloads UncertainReference PlainCalls Bulk BulkStats; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.teos10.lib="$PWD/target/release/libricemath_teos10_capi.so" \
    -cp "$JAVA_OUT/classes:$JAVA_OUT/test" "com.ricemath.teos10.${t}Test"
done
JAVADOC_LOG=$(javadoc -Xdoclint:all -Werror --release 22 -quiet -d "$JAVA_OUT/doc" java/src/main/java/com/ricemath/teos10/*.java 2>&1) || { printf '%s\n' "$JAVADOC_LOG"; fail "javadoc failed"; }
if printf '%s' "$JAVADOC_LOG" | grep -qi 'warning'; then printf '%s\n' "$JAVADOC_LOG"; fail "javadoc has warnings"; fi

step "Java: offline jar with the host native library and Maven metadata"
java -cp "$JAVA_OUT/classes:$JAVA_OUT/test" com.ricemath.teos10.PackagingTest
JAVA_PLATFORM=$(python3 - <<'PYJAVA'
import platform
os_name = {"Linux": "linux", "Darwin": "macos", "Windows": "windows"}[platform.system()]
arch = {"amd64": "x86_64", "x86_64": "x86_64", "arm64": "aarch64", "aarch64": "aarch64"}[platform.machine().lower()]
print(os_name + "-" + arch)
PYJAVA
)
case "$JAVA_PLATFORM" in
  linux-*) JAVA_LIBRARY=libricemath_teos10_capi.so ;;
  macos-*) JAVA_LIBRARY=libricemath_teos10_capi.dylib ;;
  windows-*) JAVA_LIBRARY=ricemath_teos10_capi.dll ;;
esac
# Stage only this host's resource, separately from the compiled classes.
JAVA_STAGE=$(mktemp -d "$JAVA_OUT/jar-stage-XXXXXX")
mkdir -p "$JAVA_STAGE/native/$JAVA_PLATFORM" "$JAVA_STAGE/META-INF"
cp "target/release/$JAVA_LIBRARY" "$JAVA_STAGE/native/$JAVA_PLATFORM/"
cp LICENSE-MIT LICENSE-APACHE NOTICE "$JAVA_STAGE/META-INF/"
jar --create --file "$JAVA_OUT/ricemath-teos10.jar" -C "$JAVA_OUT/classes" com -C "$JAVA_STAGE" .
(
  unset RICEMATH_TEOS10_LIB JAVA_TOOL_OPTIONS JDK_JAVA_OPTIONS _JAVA_OPTIONS LD_LIBRARY_PATH DYLD_LIBRARY_PATH
  for t in Coverage Error Threads Replay Measured MeasuredOverloads Loader; do
    java --enable-native-access=ALL-UNNAMED -cp "$JAVA_OUT/ricemath-teos10.jar:$JAVA_OUT/test" "com.ricemath.teos10.${t}Test"
  done
)

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
