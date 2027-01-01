printf '%s\n' "language gate scripts fail when their required tool is missing"

bin="$PWD/target/language-gate-tools/bin"
mkdir -p "$bin"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$bin/$name"
done

red=0
for entry in "kotlin:kotlinc" "php:php" "swift:swift" "vb:dotnet"; do
  script=${entry%%:*}
  tool=${entry#*:}
  output="$PWD/target/language-gate-tools/$script.out"
  status=0
  PATH="$bin" bash "$script/gate.sh" >"$output" 2>&1 || status=$?
  if [ "$status" -ne 1 ] || ! grep -Fxq "MISSING TOOL: $tool" "$output"; then
    printf 'language gate tool check failed: %s (status %s)\n' "$script" "$status" >&2
    red=1
  fi
  if grep -n 'S[K]IPPED' "$script/gate.sh" >/dev/null; then
    printf 'language gate still contains a skipped check: %s\n' "$script/gate.sh" >&2
    red=1
  fi
done

if [ "$red" -ne 0 ]; then
  exit 1
fi
printf '%s\n' 'language gate scripts name missing tools and stop'
