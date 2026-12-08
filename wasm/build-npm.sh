#!/usr/bin/env bash
# Builds the wasm32-unknown-unknown module and stages it, with the licence files, in wasm/js/
# for `npm pack` / `npm publish`. Extra arguments go to cargo (for example --offline --locked).
# The staged files are git-ignored; never commit them.
set -euo pipefail
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cargo build --release --target wasm32-unknown-unknown --manifest-path "$ROOT/wasm/Cargo.toml" "$@"
TARGET_DIR=${CARGO_TARGET_DIR:-$ROOT/target}
cp "$TARGET_DIR/wasm32-unknown-unknown/release/ricemath_nbody_wasm.wasm" "$ROOT/wasm/js/nbody.wasm"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do cp "$ROOT/$f" "$ROOT/wasm/js/$f"; done
echo "wasm/build-npm.sh: staged nbody.wasm, LICENSE-MIT, LICENSE-APACHE, NOTICE in wasm/js/"
