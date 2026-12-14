#!/usr/bin/env bash
# Optional Ada checks. Build products stay under target/ada.
set -euo pipefail
cd "$(dirname "$0")/.."
step() { printf '\n== %s\n' "$*"; }
# BEGIN ADA GATE
step "Ada: build with warnings as errors"
ADA_BUILD_DIR="$PWD/target/ada"
export ADA_BUILD_DIR
if command -v gprbuild >/dev/null 2>&1; then
  nice -n 10 gprbuild -j2 -p -P ada/ricemath_teos10.gpr -U
else
  echo "SKIPPED: gprbuild"
fi

step "Ada: gnatformat --check"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatformat >/dev/null 2>&1; then
  gnatformat --check --no-subprojects -U -P ada/ricemath_teos10.gpr
  gnatformat --check --no-project ada/tests/*.ad?
else
  echo "SKIPPED: gnatformat"
fi

step "Ada: gnatcheck"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatcheck >/dev/null 2>&1; then
  nice -n 10 gnatcheck -P ada/ricemath_teos10.gpr -U -rules -from=ada/gnatcheck.rules
else
  echo "SKIPPED: gnatcheck"
fi

step "Ada: SPARK silver proof, level 2"
if command -v gprbuild >/dev/null 2>&1 && command -v gnatprove >/dev/null 2>&1; then
  nice -n 10 gnatprove -j2 -P ada/ricemath_teos10.gpr --no-subprojects -U \
    --level=2 --mode=silver --checks-as-errors=on --warnings=error
else
  echo "SKIPPED: gnatprove"
fi

step "Ada: AUnit tests (Float and Long_Float)"
if command -v gprbuild >/dev/null 2>&1; then
  if gprls -P ada/tests/tests.gpr >/dev/null 2>&1; then
    nice -n 10 gprbuild -j2 -p -P ada/tests/tests.gpr
    timeout 60 "$ADA_BUILD_DIR/bin/run_tests"
  else
    echo "SKIPPED: AUnit"
  fi
else
  echo "SKIPPED: AUnit"
fi
# END ADA GATE
