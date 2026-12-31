#!/bin/sh
# Isolated repository and tool stubs: no language toolchain is needed.
set -eu
SOURCE=$PWD/tools/lint.sh
CASE=$1
ROOT=$(mktemp -d)
trap '/usr/bin/rm -rf "$ROOT"' EXIT
mkdir -p "$ROOT/tools" "$ROOT/wasm" "$ROOT/cobol" "$ROOT/bin" "$ROOT/home"
cp "$SOURCE" "$ROOT/tools/lint.sh"
cd "$ROOT"
git init -q
git config commit.gpgsign false
git -c user.name=Test -c user.email=test@example.invalid commit -qm seed --allow-empty
git update-ref refs/remotes/origin/main HEAD
for tool in dirname mktemp git cut sort grep cat touch sed find bash tr xargs env sh; do
    ln -s "/usr/bin/$tool" "bin/$tool"
done
# The script's temporary output is removed by its trap.
ln -s /usr/bin/rm bin/rm
cat > bin/node <<'STUB'
#!/bin/sh
printf 'node called\n'
exit "${LINT_TEST_STATUS:-0}"
STUB
chmod +x bin/node
LINT_PATH=$PWD/bin
run() { HOME="$ROOT/home" PATH="$LINT_PATH" /bin/sh tools/lint.sh; }
case "$CASE" in
selection)
    test -z "$(run)"
    printf '// new file\n' > wasm/new.js
    output=$(run)
    printf '%s\n' "$output" | grep -q 'lint: wasm is done'
    ! printf '%s\n' "$output" | grep -q 'lint: cobol'
    test -z "$(printf '%s\n' "$output" | grep 'has findings' || true)"
    git add wasm/new.js
    git -c user.name=Test -c user.email=test@example.invalid commit -qm language
    output=$(run)
    printf '%s\n' "$output" | grep -q 'lint: wasm is done'
    ! printf '%s\n' "$output" | grep -q 'lint: cobol'
    git update-ref refs/remotes/origin/main HEAD
    test -z "$(run)"
    printf '// modified file\n' >> wasm/new.js
    output=$(run)
    printf '%s\n' "$output" | grep -q 'lint: wasm is done'
    ;;
finding)
    printf '// finding\n' > wasm/new.js
    export LINT_TEST_STATUS=1
    status=0
    output=$(run) || status=$?
    test "$status" -eq 1
    printf '%s\n' "$output" | grep -q 'lint: wasm has findings'
    ;;
missing)
    printf 'program-id. absent.\n' > cobol/new.cob
    status=0
    output=$(run) || status=$?
    test "$status" -eq 1
    printf '%s\n' "$output" | grep -q 'lint: cobol has findings'
    ;;
esac
