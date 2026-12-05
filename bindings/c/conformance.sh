#!/bin/sh
# Check the C interface against the conformance vectors (flat form, vectors.txt).
set -e
cd "$(dirname "$0")/../.."
cargo build -q --release -p dedup-c
mkdir -p target/ctest
cc -std=c11 -Wall -Wextra -Werror -O1 -g -fsanitize=address,undefined \
  -I bindings/c/include bindings/c/conformance.c -L target/release -ldedup_c \
  -Wl,-rpath,"$PWD/target/release" -o target/ctest/conformance
target/ctest/conformance conformance/vectors.txt
