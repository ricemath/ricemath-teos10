#!/bin/sh
# Lint of the languages other than Rust and Python: tools/lint.sh [--all | --list | LANGUAGE ...]
# With no argument it takes the languages whose folder has a change that no shared branch has. It builds nothing.
# A missing tool is an error. The gate runs it with --all.
set -u
cd "$(dirname "$0")/.." || exit 1
for place in "$HOME/.local/bin" "$HOME/.local/opt/gnatcheck/gate-bin" "$HOME/.local/rlang/bin" "$HOME/perl5/bin"; do
    PATH="$PATH:$place"
done
JS_TOOLS=${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}
PATH="$PATH:$JS_TOOLS/node_modules/.bin:$HOME/.local/go/bin:$HOME/go/bin"
export PATH LC_ALL=C.UTF-8 JS_TOOLS
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
OUT=$(mktemp -d) || exit 1
export OUT
trap 'rm -rf "$OUT"' EXIT
COBOL_FORM=-free
LANGUAGES="capi wasm go ada r java csharp fortran cobol perl matlab excel excel-xll kotlin php swift vb"

changed() {
    git log --format= --name-only HEAD --not --exclude='origin/task/*' --remotes=origin
    git diff --name-only HEAD
    git ls-files --others --exclude-standard
}

files() {
    folder=$1; shift
    for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u
}

lint_capi() {
    bash -euo pipefail <<'LINT'
step() { :; }
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
W="-Wall -Wextra -Wpedantic -Werror"
for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
LINT
}

lint_wasm() {
    bash -euo pipefail <<'LINT'
step() { :; }
for f in $(find wasm tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort); do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
LINT
}

lint_go() {
    bash -euo pipefail <<'LINT'
step() { :; }
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
(cd go && go vet ./...)
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
LINT
}

lint_perl() {
    bash -euo pipefail <<'LINT'
step() { :; }
mapfile -t PERL_FILES < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)

step "Perl: perl -c and podchecker (perl/)"
for f in "${PERL_FILES[@]}"; do
  perl -Iperl/lib -c "$f"
  if [[ "$f" == *.pm ]]; then
    if ! pod_output=$(podchecker -warnings -warnings "$f" 2>&1); then
      printf '%s\n' "$pod_output"; exit 1
    fi
    if printf '%s\n' "$pod_output" | grep -Eq '\*\*\* (WARNING|ERROR)'; then
      printf '%s\n' "$pod_output"; exit 1
    fi
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perl -ne '
  if (/##\s*no\s+critic\b/
      && !/##[ ]no[ ]critic[ ]\([A-Za-z]\w*(?:::\w+)+(?:[ ,]+[A-Za-z]\w*(?:::\w+)+)*\)[ ]--[ ]\S/) {
    die "$ARGV:$.: no critic requires named policies and a -- reason\n";
  }
  close ARGV if eof;
' "${PERL_FILES[@]}"
perlcritic --profile perl/.perlcriticrc "${PERL_FILES[@]}"

step "Perl: perltidy -st shows no change"
for f in "${PERL_FILES[@]}"; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done
LINT
}

lint_matlab() {
    bash -euo pipefail <<'LINT'
step() { :; }
python3 -I - <<'PYMATLAB'
from pathlib import Path
import re
for path in (*Path("matlab").rglob("*.m"), *Path("matlab").rglob("*.cfg")):
    for line in path.read_text().splitlines():
        if "mh:ignore_style" in line and not re.search(r"mh:ignore_style -- \S", line):
            raise SystemExit(f"{path}: lint exception needs a -- reason")
        if "pragma Justify" in line and not re.search(
            r'pragma Justify\(mh_metric, "[^"]+", "[^"\s][^"]*"\);', line
        ):
            raise SystemExit(f"{path}: metric exception needs a reason")
PYMATLAB
for t in mh_style mh_lint mh_metric; do
  if "$t" --help | grep -q -- --ci; then "$t" --single --ci matlab; else "$t" --single --brief matlab; fi
done
MW="-Wall -Wextra -Wpedantic -Werror"
MI="-Icapi/include -Imatlab/src -Imatlab/generated"
OCT_INC="$(mkoctfile -p OCTINCLUDEDIR)"
gcc -std=c99 $MW -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $MI -isystem "$OCT_INC" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $MI -isystem "$OCT_INC"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $MI matlab/src/mex_core.c


LINT
}

lint_excel() {
    bash -euo pipefail <<'LINT'
step() { :; }
tsc -p excel/tsconfig.json --noEmit
tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly \
  --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess \
  --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
python3 -I - <<'PYEXCEL'
from pathlib import Path
import re
for path in Path("excel").rglob("*"):
    if path.suffix not in {".ts", ".js", ".mjs"}:
        continue
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if "eslint-disable" in line and not re.fullmatch(
            r"\s*// eslint-disable-next-line [@\w/-]+(?:,\s*[@\w/-]+)* -- \S.*", line
        ):
            raise SystemExit(f"{path}:{number}: eslint-disable needs named rules and a -- reason")
PYEXCEL
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
LINT
}

lint_java() {
    bash -euo pipefail <<'LINT'
step() { :; }
JAVA_OUT="$OUT/java"
mkdir -p "$JAVA_OUT/classes" "$JAVA_OUT/test"
javac -Xlint:all -Werror --release 22 -d "$JAVA_OUT/classes" java/src/main/java/com/ricemath/teos10/*.java
javac -Xlint:all -Werror --release 22 -cp "$JAVA_OUT/classes" -d "$JAVA_OUT/test" java/src/test/java/com/ricemath/teos10/*.java
mkdir -p "$JAVA_OUT/doc"
JAVADOC_LOG=$(javadoc -Xdoclint:all -Werror --release 22 -quiet -d "$JAVA_OUT/doc" java/src/main/java/com/ricemath/teos10/*.java 2>&1) || { printf '%s\n' "$JAVADOC_LOG"; exit 1; }
if printf '%s' "$JAVADOC_LOG" | grep -qi 'warning'; then printf '%s\n' "$JAVADOC_LOG"; exit 1; fi

LINT
}

lint_ada() {
    bash -euo pipefail <<'LINT'
step() { :; }
export GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr:/usr/local/share/gpr:$HOME/.local/share/gpr"
export ADA_BUILD_DIR="$OUT/ada"
mkdir -p "$ADA_BUILD_DIR"
gnatformat --check --no-subprojects -U -P ada/ricemath_teos10.gpr
gnatformat --check --no-project ada/tests/*.ad?
nice -n 10 gnatcheck -P ada/ricemath_teos10.gpr -U -rules -from=gnatcheck.rules
LINT
}

lint_r() {
    bash -euo pipefail <<'LINT'
step() { :; }
Rscript -e 'for (f in list.files("r", "[.]R$", recursive = TRUE, full.names = TRUE)) parse(f)' >/dev/null
Rscript -e 'e <- new.env(); for (f in list.files("r/R", full.names = TRUE)) sys.source(f, e)
x <- character(); codetools::checkUsageEnv(e, report = function(m) x <<- c(x, m), suppressLocalUnused = FALSE)
x <- grep("no visible|C_", x, value = TRUE, invert = TRUE); cat(x, sep = ""); quit(status = length(x) > 0)' 
LINT
}

lint_csharp() {
    bash -euo pipefail <<'LINT'
step() { :; }
dotnet format whitespace csharp --folder --verify-no-changes
LINT
}

lint_vb() {
    bash -euo pipefail <<'LINT'
step() { :; }
dotnet format whitespace vb --folder --verify-no-changes
LINT
}

lint_fortran() {
    bash -euo pipefail <<'LINT'
step() { :; }
todo=$(git ls-files --cached --others --exclude-standard -- 'fortran/src/*.f90' | sort -u)
while [ -n "$todo" ]; do
    pending=
    progress=0
    for f in $todo; do
        if gfortran -std=f2018 -ffree-line-length-none -Wall -Wextra -Wno-compare-reals -Werror -fsyntax-only -J "$OUT" -I "$OUT" "$f" 2>"$OUT/diagnostic"; then
            progress=1
        else
            pending="$pending $f"
        fi
    done
    [ "$progress" = 1 ] || { cat "$OUT/diagnostic" >&2; exit 1; }
    todo=$pending
done
LINT
}

lint_cobol() {
    bash -euo pipefail <<'LINT'
step() { :; }
for f in $(git ls-files --cached --others --exclude-standard -- 'cobol/*.cob' 'cobol/*.cbl' | sort -u); do
    cobc -fsyntax-only -Wall -free -I cobol/copybooks -I cobol/tests "$f"
done
LINT
}

lint_excel_xll() {
    bash -euo pipefail <<'LINT'
XLL_CC=x86_64-w64-mingw32-gcc
for f in excel-xll/src/xll.c excel-xll/tests/harness.c; do
    $XLL_CC -std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -static -Icapi/include -Iexcel-xll/src -fsyntax-only "$f"
done
XLL_SYSTEM=$(dirname "$($XLL_CC -print-file-name=libkernel32.a)")/../include
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -isystem "$XLL_SYSTEM" -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
LINT
}

lint_kotlin() {
    bash -euo pipefail <<'LINT'
step() { :; }
mkdir -p "$OUT/kotlin-java"
javac --release 22 -d "$OUT/kotlin-java" java/src/main/java/com/ricemath/teos10/*.java
kotlinc -Werror -jvm-target 22 -cp "$OUT/kotlin-java" -d "$OUT/kotlin" kotlin/src/main/kotlin/com/ricemath/teos10/kotlin/*.kt kotlin/src/test/kotlin/*.kt
LINT
}

lint_php() {
    bash -euo pipefail <<'LINT'
step() { :; }
for f in $(git ls-files --cached --others --exclude-standard -- 'php/src/*.php' 'php/tests/*.php' | sort -u); do
    php -l "$f" >/dev/null
done
LINT
}

lint_swift() {
    bash -euo pipefail <<'LINT'
step() { :; }
for f in $(git ls-files --cached --others --exclude-standard -- 'swift/*.swift' | sort -u); do
    swiftc -frontend -parse -warnings-as-errors "$f"
done
LINT
}

case "${1-}" in
    --all | --list) selected=$LANGUAGES ;;
    "") selected=$(changed | cut -d/ -f1 | sort -u) ;;
    *) selected=$* ;;
esac
# Two independent language checks may run together; each worker retains its own output.
if [ "${RICEMATH_LINT_WORKER:-0}" != 1 ] && [ "${1-}" != --list ]; then
    folders=$(
        for language in $LANGUAGES; do
            if [ -d "$language" ] && printf '%s\n' $selected | grep -qx "$language"; then
                printf '%s\n' "$language"
            fi
        done
    )
    if printf '%s\n' "$folders" | xargs -r -P 2 -n 1 env RICEMATH_LINT_WORKER=1 sh tools/lint.sh; then
        exit 0
    fi
    exit 1
fi
for language in $LANGUAGES; do
    [ -d "$language" ] && printf '%s\n' $selected | grep -qx "$language" || continue
    if [ "${1-}" = --list ]; then echo "$language"; continue; fi
    function_name=$(printf '%s' "$language" | tr - _)
    (lint_"$function_name") >"$OUT/$language.txt" 2>&1 || { cat "$OUT/$language.txt"; echo "lint: $language has findings"; touch "$OUT/red"; }
    echo "lint: $language is done"
done
test ! -e "$OUT/red"
