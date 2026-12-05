#!/bin/sh
# Rigenera i vettori dal core Rust e li verifica con il test di riferimento.
set -e
cd "$(dirname "$0")/.."
cargo run -q --release --example conformance
cargo test -q --release --test conformance
