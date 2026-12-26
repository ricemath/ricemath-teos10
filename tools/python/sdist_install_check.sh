#!/usr/bin/env bash
# Install the pyrmathteos10 source package with NO built C library and run the replay test on it.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
set -euo pipefail

fail() { printf 'sdist_install_check: %s\n' "$*" >&2; exit 1; }
[ "$#" -eq 2 ] || fail "usage: $0 <folder with the .tar.gz> <results file>"
repo=$(cd "$(dirname "$0")/../.." && pwd)
dist=$(cd "$1" && pwd)
results=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
[ -s "$results" ] || fail "results file $results is missing or empty"
archive=$(ls "$dist"/*.tar.gz 2>/dev/null | head -n 1)
[ -n "$archive" ] || fail "no .tar.gz in $dist"

unset RICEMATH_TEOS10_LIB PYTHONPATH
work=$(mktemp -d "${TMPDIR:-/tmp}/sdist-check-XXXXXX")
python3 -m venv --system-site-packages "$work/venv"
if [ -x "$work/venv/bin/python" ]; then py="$work/venv/bin/python"; else py="$work/venv/Scripts/python.exe"; fi

offline=--offline
[ "${CARGO_NET_OFFLINE:-}" = "false" ] && offline=
if "$py" -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install --no-deps --no-build-isolation "$archive"
else
  # maturin is a program only: unpack the archive, build the wheel in it and install that.
  mkdir "$work/unpacked"
  python3 -I -c 'import sys, tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2], filter="data")' "$archive" "$work/unpacked"
  top=$(ls -d "$work/unpacked"/*/)
  (cd "$top" && maturin build --release $offline --out "$work/wheelhouse")
  "$py" -m pip install --no-deps --no-index --find-links "$work/wheelhouse" pyrmathteos10
fi

site=$("$py" -I -c 'import importlib.util as u; print(u.find_spec("pyrmathteos10").submodule_search_locations[0])')
[ ! -e "$site/_lib" ] || fail "_lib/ exists in the install: $site/_lib"

# The ctypes layer must load the C functions from the module file.
"$py" -c '
import pyrmathteos10
import pyrmathteos10._native as n
loaded = str(n.LOADED_FROM[0])
assert "_native_pyo3" in loaded, "ctypes layer loaded " + loaded
print("ctypes layer loaded", loaded)
'

mkdir "$work/run"
cd "$work/run"
RICEMATH_TEOS10_WHEEL_INSTALLED=1 RICEMATH_TEOS10_RESULTS="$results" \
  "$py" -m pytest -q -p no:cacheprovider --import-mode=importlib --rootdir=. \
  "$repo/python/tests/test_replay.py"
