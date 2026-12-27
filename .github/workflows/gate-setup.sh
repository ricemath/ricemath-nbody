#!/usr/bin/env bash
# Install prerequisites on the CI runner before the offline gate.
set -euo pipefail
cd "$(dirname "$0")/../.."
sudo apt-get update
sudo apt-get install -y build-essential clang-tidy cppcheck libffi-platypus-perl \
  libperl-critic-perl libtest2-suite-perl perltidy octave liboctave-dev python3-venv \
  gcc-mingw-w64-x86-64 binutils-mingw-w64-x86-64 wine wine64 qemu-user r-base-core r-cran-testthat gcc-aarch64-linux-gnu gfortran default-jdk-headless dotnet-sdk-10.0
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown aarch64-unknown-linux-gnu x86_64-pc-windows-gnu
sudo npm install --global typescript@5.9.3
# The gate and the ESLint config read this prefix.
npm install --prefix "$HOME/.local/share/ricemath-js-tools" --no-audit --no-fund \
  typescript@5.9.3 eslint@9.39.5 typescript-eslint@8.74.0 prettier@3.10.1 @types/node@22.20.7
python3 -m pip install --user --break-system-packages ruff==0.17.6 pytest==9.2.0 \
  miss_hit==0.9.44 maturin==1.16.0 fpm==0.12.0 pyright==1.1.414
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
