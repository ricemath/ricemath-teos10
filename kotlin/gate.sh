#!/usr/bin/env bash
# Kotlin package gate: generator check, compile, tests and the examples of the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
fail() { echo "ERROR: Kotlin: $*" >&2; exit 1; }
command -v javac >/dev/null 2>&1 || fail "javac is not installed"
command -v java >/dev/null 2>&1 || fail "java is not installed"
KOTLINC_REAL=$(readlink -f "$(command -v kotlinc)")
STDLIB="$(dirname "$KOTLINC_REAL")/../lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || fail "kotlin-stdlib.jar is not in ../lib beside $KOTLINC_REAL"

OUT=target/kotlin
LIB="$PWD/target/release/libricemath_teos10_capi.so"
rm -rf "$OUT"
mkdir -p "$OUT/java" "$OUT/classes" "$OUT/examples"

python3 -I tools/gen_kotlin.py --check
cargo build --release --offline --locked -p ricemath-teos10-capi
[ -f "$LIB" ] || fail "the C library was not built"

javac --release 22 -d "$OUT/java" java/src/main/java/com/ricemath/teos10/*.java
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/classes" \
  kotlin/src/main/kotlin/com/ricemath/teos10/kotlin/*.kt kotlin/src/test/kotlin/*.kt
RUNCP="$OUT/classes:$OUT/java:$STDLIB"

for t in coverage replay errors calls page; do
  echo "== Kotlin test: $t"
  java --enable-native-access=ALL-UNNAMED -Dricemath.teos10.lib="$LIB" -cp "$RUNCP" TestMainKt "$t"
done

# The examples of the page: each ```kotlin block, then the ```text block after "Output:".
python3 -I - "$OUT/examples" <<'PY'
import re
import sys
from pathlib import Path

page = Path("kotlin/README.md").read_text(encoding="utf-8")
pairs = re.findall(r"```kotlin\n(.*?)```\n+Output:\n+```text\n(.*?)```", page, re.DOTALL)
if not pairs:
    sys.exit("ERROR: Kotlin: the page has no example with its output")
for i, (code, out) in enumerate(pairs, 1):
    Path(sys.argv[1], f"Example{i}.kt").write_text(code, encoding="utf-8")
    Path(sys.argv[1], f"Example{i}.expected").write_text(out, encoding="utf-8")
PY
for src in "$OUT"/examples/Example*.kt; do
  name=$(basename "$src" .kt)
  echo "== Kotlin example: $name"
  kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/classes" -d "$OUT/examples" "$src"
  java --enable-native-access=ALL-UNNAMED -Dricemath.teos10.lib="$LIB" \
    -cp "$OUT/examples:$RUNCP" "${name}Kt" > "$OUT/examples/$name.actual"
  diff -u "$OUT/examples/$name.expected" "$OUT/examples/$name.actual" \
    || fail "the output of $name differs from the page"
done
echo "Kotlin: all tests and examples passed"
