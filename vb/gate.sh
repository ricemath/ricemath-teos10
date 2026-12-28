#!/usr/bin/env bash
# Visual Basic: build and run the tests and the example of vb/ over the C# assembly.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

echo "Visual Basic: the C library"
cargo build --release --offline --locked -p ricemath-teos10-capi
lib="$PWD/target/release/libricemath_teos10_capi.so"
test -f "$lib"

# The tests read the reference files of tests/ that the C# tests read; nothing is generated here.
rm -rf target/vb/nosrc
mkdir -p target/vb/nosrc
src="$PWD/target/vb/nosrc"
tests=vb/tests/RiceMath.Teos10.Vb.Tests.vbproj
example=vb/example/Example.vbproj

echo "Visual Basic: the page is the output of its generator"
python3 -I vb/tools/gen_readme.py --check

echo "Visual Basic: restore with no package source, build with warnings as errors"
for p in "$tests" "$example"; do
  dotnet restore "$p" --nologo -v q "-p:RestoreSources=$src"
  dotnet build "$p" -c Release -warnaserror --no-restore --nologo -v q
done

echo "Visual Basic: tests"
RICEMATH_TEOS10_LIB="$lib" timeout 120 dotnet run --no-build -c Release --project "$tests"

echo "Visual Basic: the example of the page"
RICEMATH_TEOS10_LIB="$lib" timeout 120 dotnet run --no-build -c Release --project "$example" > target/vb/example.out
python3 -I - <<'PY'
import re
import sys
from pathlib import Path

page = Path("vb/README.md").read_text(encoding="utf-8")
code = re.search(r"^```vb\n(.*?)^```\n\nOutput:\n\n```text\n(.*?)^```", page, re.MULTILINE | re.DOTALL)
if code is None:
    sys.exit("vb/README.md: no example with its output")
if code.group(1) != Path("vb/example/Program.vb").read_text(encoding="utf-8"):
    sys.exit("vb/README.md: the example differs from vb/example/Program.vb")
got = Path("target/vb/example.out").read_text(encoding="utf-8")
if got != code.group(2):
    sys.exit("vb/README.md: the output differs\n--- page\n" + code.group(2) + "--- run\n" + got)
print("the example and its output are the same as on the page")
PY
echo "Visual Basic: ok"
