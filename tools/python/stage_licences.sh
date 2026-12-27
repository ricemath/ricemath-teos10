#!/usr/bin/env bash
# Copies the licence files of the repository root into python/ before maturin builds a wheel.
# maturin gives no error for a license-files entry that is missing, so this stops when a root file
# is missing. Run it from anywhere; it works from the repository root. The source package does not
# call it (tools/python/build_sdist.sh keeps the copies out of python/).
set -euo pipefail
cd "$(dirname "$0")/../.."
for file in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ ! -f "$file" ]; then
    echo "stage_licences: $file is missing in the repository root" >&2
    exit 1
  fi
  cp "$file" "python/$file"
done
echo "stage_licences: LICENSE-MIT LICENSE-APACHE NOTICE copied to python/"
