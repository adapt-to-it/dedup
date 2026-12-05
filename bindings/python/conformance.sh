#!/bin/sh
# Verifica il binding Python sui vettori di conformità.
set -e
cd "$(dirname "$0")/../.."
export PYO3_USE_ABI3_FORWARD_COMPATIBILITY=1
.venv/bin/maturin develop --release -q -m bindings/python/Cargo.toml
.venv/bin/python bindings/python/test_conformance.py conformance/vectors.json
