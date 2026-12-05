#!/bin/sh
# Build the WebAssembly module and run the shared tests.
set -e
cd "$(dirname "$0")"
node build.mjs > /dev/null
node test.mjs
