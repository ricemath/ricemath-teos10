#!/usr/bin/env bash
# Build the pyrmathteos10 source package with maturin, with the licence files taken from the root only once.
# maturin refuses a licence file that the root crate also adds ("was already added"), so the copies in python/
# are moved away for the build and put back on exit, also after a failure.
# Usage: tools/python/build_sdist.sh OUT_FOLDER     (MATURIN overrides the program, default: maturin)
set -euo pipefail

fail() { printf 'build_sdist: %s\n' "$*" >&2; exit 1; }
[ "$#" -eq 1 ] || fail "usage: $0 OUT_FOLDER"
repo=$(cd "$(dirname "$0")/../.." && pwd)
mkdir -p "$1"
out=$(cd "$1" && pwd)
py_dir="$repo/python"
[ -d "$py_dir" ] || fail "no python folder at $py_dir"

stash=$(mktemp -d "${TMPDIR:-/tmp}/build-sdist-XXXXXX")
moved=()
restore() {
  local name
  for name in ${moved[@]+"${moved[@]}"}; do
    mv -f "$stash/$name" "$py_dir/$name"
  done
  rm -rf "$stash"
}
trap restore EXIT

for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ -e "$py_dir/$name" ]; then
    mv "$py_dir/$name" "$stash/$name"
    moved+=("$name")
  fi
done

(cd "$py_dir" && ${MATURIN:-maturin} sdist --out "$out")
