#!/usr/bin/env bash
# Test the crate package as a user gets it: package, unpack in a new folder outside the
# repository, run `cargo test` there with a PATH that holds only the build tools.
# The copy of vendor/generated/num-core into the unpacked folder is only for this test: the core
# crate 0.1.3 is not on crates.io yet and cargo does not use [patch.crates-io] of a package.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
patch="patch.crates-io.ricemath-core.path=\"$root/vendor/generated/num-core\""
pkgdir="${CARGO_TARGET_DIR:-target}/package"
cargo package --locked --offline --no-verify --allow-dirty --config "$patch"
shopt -s nullglob
crates=("$pkgdir"/ricemath-teos10-*.crate)
[ "${#crates[@]}" -eq 1 ] || { echo "package test: expected one .crate file, found ${#crates[@]}" >&2; exit 1; }
work=$(mktemp -d)
bin=$(mktemp -d)
trap 'find "$work" "$bin" -delete' EXIT
tar xzf "${crates[0]}" -C "$work"
unpacked=("$work"/ricemath-teos10-*)
[ "${#unpacked[@]}" -eq 1 ] || { echo "package test: unpack failed" >&2; exit 1; }
mkdir -p "${unpacked[0]}/vendor/generated"
cp -r vendor/generated/num-core "${unpacked[0]}/vendor/generated/num-core"
for tool in cargo rustc cc gcc ld as ar; do
  ln -s "$(command -v "$tool")" "$bin/$tool"
done
out="$work/test.log"
cd "${unpacked[0]}"
CARGO_TARGET_DIR="$work/target" PATH="$bin" cargo test --offline --locked --config "$patch" 2>&1 | tee "$out"
count=$(grep -E '^test result: ok\. [0-9]+ passed' "$out" | awk '{s+=$4} END {print s+0}')
[ "$count" -gt 0 ] || { echo "package test: no test ran" >&2; exit 1; }
echo "package test: $count tests passed in the unpacked package"
