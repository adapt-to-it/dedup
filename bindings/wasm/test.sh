#!/bin/sh
# Compila in wasm32, genera il wrapper Node con wasm-bindgen ed esegue i test condivisi.
set -e
cd "$(dirname "$0")/../.."
cargo build -q --release -p dedup-wasm --target wasm32-unknown-unknown
wasm-bindgen --target nodejs --out-dir bindings/wasm/pkg target/wasm32-unknown-unknown/release/dedup_wasm.wasm
node bindings/wasm/test.mjs
