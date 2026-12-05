#!/bin/sh
# Costruisce i pacchetti distribuibili in dist/: wheel Python, pacchetti npm Node e WebAssembly.
# Su Apple Silicon compila per apple-m1 invece che per la CPU di questa macchina,
# così i binari girano su tutti i Mac M (vedi .cargo/config.toml).
set -e
cd "$(dirname "$0")/.."
rm -rf dist && mkdir -p dist
for d in python node wasm; do cp LICENSE.md NOTICE COMMERCIAL.md bindings/$d/; done
case "$(uname -s)-$(uname -m)" in
  Darwin-arm64) export RUSTFLAGS="-C target-cpu=apple-m1" ;;
esac

export PYO3_USE_ABI3_FORWARD_COMPATIBILITY=1
.venv/bin/maturin build --release -q -m bindings/python/Cargo.toml -o dist

node bindings/node/build.mjs > /dev/null
node bindings/wasm/build.mjs > /dev/null
(cd bindings/node && npm pack -q --pack-destination ../../dist)
(cd bindings/wasm && npm pack -q --pack-destination ../../dist)
ls -l dist
