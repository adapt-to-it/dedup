#!/bin/sh
# Build the C library, build the PHP extension against it with -Wall -Werror, and run the test.
set -e
cd "$(dirname "$0")/../.."
cargo build -q --release -p dedup-c
mkdir -p target/phpext
case "$(uname -s)" in
  Darwin) shared="-bundle -undefined dynamic_lookup"; libs="-liconv" ;;
  *) shared="-shared"; libs="-lpthread -ldl -lm" ;;
esac
# PHP's headers as system headers: the warnings that count are the ones in dedup.c.
cc -std=gnu11 -Wall -Wextra -Werror -O2 -fPIC $shared \
  $(php-config --includes | sed 's/-I/-isystem /g') -I bindings/c/include \
  bindings/php/dedup.c target/release/libdedup_c.a $libs -o target/phpext/dedup.so
php -n -d extension="$PWD/target/phpext/dedup.so" bindings/php/test.php
