#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT_DIR="$ROOT/web/pkg"

mkdir -p "$OUT_DIR"
cargo build --offline --manifest-path "$ROOT/Cargo.toml" --target wasm32-unknown-unknown --release -p wb-wasm
cp "$ROOT/target/wasm32-unknown-unknown/release/wb_wasm.wasm" "$OUT_DIR/wb_wasm.wasm"
ls -lh "$OUT_DIR/wb_wasm.wasm"
