#!/usr/bin/env bash
# Optional Ada checks. Build products stay under target/ada.
set -euo pipefail
cd "$(dirname "$0")/.."
step() { printf '\n== %s\n' "$*"; }
fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
# BEGIN ADA GATE
# AUnit ships its project file in these folders; keep the present value.
GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr:/usr/local/share/gpr:$HOME/.local/share/gpr"
export GPR_PROJECT_PATH
# The gnatcheck tool may sit in a folder that is not on the default PATH; use it when present.
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
  export PATH
fi
if ! command -v gprbuild >/dev/null 2>&1; then
  fail "required tool gprbuild is not installed"
fi
step "Ada: build with warnings as errors"
ADA_BUILD_DIR="$PWD/target/ada"
export ADA_BUILD_DIR
nice -n 10 gprbuild -j2 -p -P ada/ricemath_teos10.gpr -U

step "Ada: gnatformat --check"
if command -v gnatformat >/dev/null 2>&1; then
  gnatformat --check --no-subprojects -U -P ada/ricemath_teos10.gpr
  gnatformat --check --no-project ada/tests/*.ad?
else
  echo "SKIPPED: gnatformat"
fi

step "Ada: gnatcheck"
if command -v gnatcheck >/dev/null 2>&1; then
  # Exit code other than 0 is red; the findings are in gnatcheck.out in the object folder.
  nice -n 10 gnatcheck -P ada/ricemath_teos10.gpr -U -rules -from=gnatcheck.rules
else
  echo "SKIPPED: gnatcheck"
fi

step "Ada: SPARK silver proof, level 2"
if command -v gnatprove >/dev/null 2>&1; then
  nice -n 10 gnatprove -j2 -P ada/ricemath_teos10.gpr --no-subprojects -U \
    --level=2 --mode=silver --checks-as-errors=on --warnings=error
else
  echo "SKIPPED: gnatprove"
fi

step "Ada: AUnit tests (Float and Long_Float)"
# A fresh build folder each run: gprbuild does not rebuild when only a switch changes.
# The object folder must exist before gprls reads the project.
mkdir -p "$PWD/target/ada"
ADA_BUILD_DIR="$(mktemp -d "$PWD/target/ada/aunit.XXXXXX")"
export ADA_BUILD_DIR
mkdir -p "$ADA_BUILD_DIR/obj" "$ADA_BUILD_DIR/tests" "$ADA_BUILD_DIR/bin"
if ! aunit_out=$(gprls -P ada/tests/tests.gpr 2>&1); then
  fail "required tool AUnit is missing: its project aunit.gpr is not found on GPR_PROJECT_PATH ($(printf '%s' "$aunit_out" | tail -n 2 | tr '\n' ' '))"
fi
nice -n 10 gprbuild -j2 -p -P ada/tests/tests.gpr
# The program reads docs/ada.md and ada/examples from the repository root.
# No pipe: a failed test sets a nonzero status and stops the gate here.
timeout 60 "$ADA_BUILD_DIR/bin/run_tests"
# END ADA GATE
