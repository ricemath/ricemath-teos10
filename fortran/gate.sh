#!/usr/bin/env bash
# Fortran step of tools/gate.sh: build with fpm, replay the native results, run the example.
# Needs target/release/libricemath_teos10_capi.so (built earlier in the gate).
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
export PATH="$HOME/.local/rlang/bin:$PATH"
for tool in gfortran fpm; do
  command -v "$tool" >/dev/null || { echo "missing required tool: $tool" >&2; exit 1; }
done
# the generated files must be current
python3 -I "$root/fortran/gen/gen_dispatch.py"
git -C "$root" diff --exit-code -- fortran/src fortran/test/replay_dispatch.f90 fortran/gen/signatures.txt
lib="$root/target/release"
mkdir -p "$root/target/fortran" "$root/target/python"
(cd "$root" && cargo run --offline --locked --quiet --release -p ricemath-teos10-wasm --example fixture_results > target/fortran/results.tsv)
(cd "$root" && cargo run --offline --locked --quiet --release -p ricemath-teos10-wasm --example fixture_results -- --ice > target/fortran/ice_results.tsv)
cd "$root/fortran"
export RICEMATH_TEOS10_RESULTS="$root/target/fortran/results.tsv"
export RICEMATH_TEOS10_ICE_RESULTS="$root/target/fortran/ice_results.tsv"
export RICEMATH_TEOS10_UNCERTAIN_REFERENCE="$root/tests/data/uncertain_reference.tsv"
flags="-std=f2018 -Wall -Wextra -Wno-compare-reals -Werror -fcheck=all"
link="-L$lib -Wl,-rpath,$lib"
fpm test --flag "$flags" --link-flag "$link"
fpm run --example demo --flag "$flags" --link-flag "$link" | tee "$root/target/fortran/demo.out"
grep -qx 'rho =  1027.27[0-9]*' "$root/target/fortran/demo.out"
