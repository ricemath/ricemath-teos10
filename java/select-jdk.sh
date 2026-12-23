#!/usr/bin/env bash
# Select a runner-installed JDK; no additional action or JDK download is needed.
set -euo pipefail
for version in 25 24 23 22; do
  for arch in X64 ARM64 AARCH64; do
    variable="JAVA_HOME_${version}_${arch}"
    candidate="${!variable:-}"
    if [[ -n "$candidate" && -x "$candidate/bin/javac" ]]; then
      echo "JAVA_HOME=$candidate" >> "$GITHUB_ENV"
      echo "$candidate/bin" >> "$GITHUB_PATH"
      "$candidate/bin/java" -version
      exit 0
    fi
  done
done
if java -version 2>&1 | grep -Eq 'version "(2[2-9]|[3-9][0-9])'; then
  exit 0
fi
echo '::error::This runner needs an installed JDK 22 or newer.' >&2
exit 1
