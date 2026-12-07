#!/usr/bin/env bash
# Build the WebAssembly module and copy it and the licence files into the npm package wasm/js/.
# The copied files are git-ignored; a built .wasm is never committed.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(dirname "$here")"
cargo build --locked ${CARGO_OFFLINE:+--offline} --release --target wasm32-unknown-unknown \
  --manifest-path "$here/Cargo.toml"
target="${CARGO_TARGET_DIR:-$root/target}"
cp "$target/wasm32-unknown-unknown/release/ricemath_teos10_wasm.wasm" "$here/js/teos10.wasm"
for file in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$root/$file" "$here/js/$file"
done
echo "npm package files ready in $here/js"
