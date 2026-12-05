#!/bin/sh
# Regenerate the vectors from the Rust core and check them with the reference test.
set -e
cd "$(dirname "$0")/.."
cargo run -q --release --example conformance
cargo test -q --release --test conformance
