#!/usr/bin/env bash
# Gate of the PHP package: generator check, syntax check, tests and the example of the page.
set -euo pipefail

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

HERE="$(cd "${BASH_SOURCE[0]%/*}" 2>/dev/null && pwd || pwd)"
cd "$HERE/.."

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "PHP gate: PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')"; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "PHP gate: the PHP extension ffi is not loaded"; exit 1; }

python3 -I tools/gen_php.py --check

cargo build --release --offline --locked -p ricemath-teos10-capi
LIB="$PWD/target/release/libricemath_teos10_capi.so"
[ -f "$LIB" ] || { echo "PHP gate: $LIB was not built"; exit 1; }
mkdir -p target/php

# The replay tests read the files of tests/fixtures and tests/data of this clone, as the Java step does.
while IFS= read -r f; do
  php -l "$f" >/dev/null || { echo "PHP gate: syntax error in $f"; exit 1; }
done < <(find php/src php/tests -name '*.php' | sort)

for t in coverage replay errors loader page; do
  echo "PHP test: $t"
  RICEMATH_TEOS10_LIB="$LIB" php -d ffi.enable=1 -d error_reporting=-1 "php/tests/$t.php"
done
echo "PHP gate: ok"
