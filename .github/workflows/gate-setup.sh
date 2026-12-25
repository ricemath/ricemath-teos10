#!/usr/bin/env bash
# Install runner prerequisites before the offline gate.
set -euo pipefail
cd "$(dirname "$0")/../.."

sudo apt-get update
sudo apt-get install -y --no-install-recommends build-essential gnucobol gcc-aarch64-linux-gnu libc6-dev-arm64-cross qemu-user clang-tidy cppcheck gcc-mingw-w64-x86-64 \
  libffi-platypus-perl octave-dev libperl-critic-perl libtest2-suite-perl \
  octave openjdk-25-jdk-headless perltidy python3-dev python3-venv wine wine64
rustup target add aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages \
  ruff==0.17.6 pytest==9.2.0 miss_hit==0.9.44 maturin==1.16.0

export GOMAXPROCS=2
export GOFLAGS=-p=2
nice -n 10 go install mvdan.cc/gofumpt@v0.8.0
nice -n 10 go install golang.org/x/tools/cmd/goimports@v0.31.0
nice -n 10 go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
nice -n 10 go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$JS_TOOLS" --no-save --package-lock=false \
  eslint@9.39.5 prettier@3.10.2 typescript-eslint@8.74.0 \
  typescript@5.9.3 @types/node@22.20.7
if [ -n "${GITHUB_PATH:-}" ]; then
  printf '%s\n' "$HOME/.local/bin" "$HOME/go/bin" "$JS_TOOLS/node_modules/.bin" >> "$GITHUB_PATH"
fi
# Fetch each lockfile, including packages outside the workspace.
while IFS= read -r -d '' lockfile; do
  nice -n 10 cargo fetch --locked --manifest-path "${lockfile%Cargo.lock}Cargo.toml"
done < <(git ls-files -z -- Cargo.lock '**/Cargo.lock')
