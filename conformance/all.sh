#!/bin/sh
# Esegue la conformità su tutte le implementazioni: Rust, Python, Node, WebAssembly, C.
set -e
cd "$(dirname "$0")/.."
sh conformance/test.sh
sh bindings/python/conformance.sh
sh bindings/js_conformance.sh
sh bindings/c/conformance.sh
