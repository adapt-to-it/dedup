#!/bin/sh
# Compila l'addon napi, lo copia come dedup.node ed esegue i test condivisi.
set -e
cd "$(dirname "$0")/../.."
cargo build -q --release -p dedup-node
cp target/release/libdedup_node.dylib bindings/node/dedup.node
node bindings/node/test.mjs
