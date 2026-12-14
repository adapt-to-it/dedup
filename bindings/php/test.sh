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
# PHP's headers as system headers: the warnings that count are the ones in dedup.c (the
# PHP_*_FUNCTION macros declare parameters a module may leave unused).
cc -std=gnu11 -Wall -Wextra -Wno-unused-parameter -Werror -O2 -fPIC $shared -DCOMPILE_DL_DEDUP -DZEND_ENABLE_STATIC_TSRMLS_CACHE=1 \
  $(php-config --includes | sed 's/-I/-isystem /g') -I bindings/c/include \
  bindings/php/dedup.c target/release/libdedup_c.a $libs -o target/phpext/dedup.so
php -n -d extension="$PWD/target/phpext/dedup.so" bindings/php/test.php
