#!/usr/bin/env bash
# Build and test the Swift package against the C library, then run the example of the page.
set -euo pipefail
HERE=${BASH_SOURCE[0]}
case "$HERE" in */*) HERE=${HERE%/*} ;; *) HERE=. ;; esac
cd "$HERE/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
fail() { echo "swift/gate.sh: $*" >&2; exit 1; }

python3 -I tools/gen_swift.py --check
cargo build --release --offline --locked -p ricemath-teos10-capi
LIB="$PWD/target/release"
[ -f "$LIB/libricemath_teos10_capi.so" ] || fail "target/release/libricemath_teos10_capi.so is missing"
SCRATCH="$PWD/target/swift"
mkdir -p "$SCRATCH"
FLAGS=(--package-path swift --scratch-path "$SCRATCH" -Xswiftc -warnings-as-errors
  -Xlinker -L"$LIB" -Xlinker -rpath -Xlinker "$LIB")

LOG="$SCRATCH/test.log"
swift test "${FLAGS[@]}" 2>&1 | tee "$LOG"
EXECUTED=$(grep -E '^[[:space:]]*Executed [0-9]+ tests?' "$LOG" | tail -n 1 | sed -E 's/^[[:space:]]*Executed ([0-9]+) test.*/\1/' || true)
[ -n "$EXECUTED" ] || fail "no line 'Executed N tests' in the output"
[ "$EXECUTED" -gt 0 ] || fail "no test was executed"
if grep -Eqi "skipped|with [1-9][0-9]* failure" "$LOG"; then fail "a test was skipped or failed"; fi
grep -q "^REPLAY: " "$LOG" || fail "the replay did not run"
grep -q "^UNCERTAIN REPLAY: " "$LOG" || fail "the uncertain replay did not run"

# The example and its output come from the page; the program of the page must be the example program.
python3 -I - "$SCRATCH" <<'PY'
import re
import sys
from pathlib import Path

page = Path("swift/README.md").read_text(encoding="utf-8")
m = re.search(r"## Example\n.*?```swift\n(.*?)```.*?Output:\n\n```text\n(.*?)```", page, re.S)
if not m:
    sys.exit("swift/gate.sh: the page has no example with an output")
Path(sys.argv[1], "page-example.swift").write_text(m.group(1), encoding="utf-8")
Path(sys.argv[1], "page-output.txt").write_text(m.group(2), encoding="utf-8")
PY
cmp "$SCRATCH/page-example.swift" swift/Sources/RiceMathTeos10Example/main.swift \
  || fail "the example of the page is not the example program"
swift run "${FLAGS[@]}" RiceMathTeos10Example > "$SCRATCH/example-output.txt"
cmp "$SCRATCH/example-output.txt" "$SCRATCH/page-output.txt" || fail "the output of the example differs from the page"
echo "swift/gate.sh: $EXECUTED tests and the example of the page passed"
