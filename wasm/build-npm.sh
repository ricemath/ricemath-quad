#!/usr/bin/env bash
# Build the npm package contents of wasm/js/: the wasm32-unknown-unknown module as
# wasm/js/quad.wasm and the licence files of the repository root. The copied files are
# git-ignored. This script publishes nothing.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown --manifest-path "$ROOT/wasm/Cargo.toml"
cp "$TARGET_DIR/wasm32-unknown-unknown/release/ricemath_quad_wasm.wasm" "$ROOT/wasm/js/quad.wasm"
for file in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$ROOT/$file" "$ROOT/wasm/js/$file"
done
echo "build-npm: wasm/js/quad.wasm $(wc -c < "$ROOT/wasm/js/quad.wasm") bytes; licence files copied"
