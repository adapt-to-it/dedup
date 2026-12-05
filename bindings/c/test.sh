#!/bin/sh
# Compila la libreria C, il test con -Wall -Werror contro dedup.h, ed esegue il test.
set -e
cd "$(dirname "$0")/../.."
cargo build -q --release -p dedup-c
mkdir -p target/ctest
cc -std=c11 -Wall -Wextra -Werror -O1 -g -fsanitize=address,undefined \
  -I bindings/c/include bindings/c/test.c -L target/release -ldedup_c \
  -Wl,-rpath,"$PWD/target/release" -o target/ctest/test
target/ctest/test
