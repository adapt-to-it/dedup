#!/bin/sh
# Build the C library, build the PHP extension against it and run the test.
#   sh bindings/php/test.sh          plain cc build with -Wall -Wextra -Werror
#   sh bindings/php/test.sh phpize   phpize && ./configure && make, as an installer does, with
#                                    the library laid out as a prebuilt download (libdedup/)
# PHP_CONFIG and PHPIZE pick another PHP (default: php-config and phpize on PATH); DEDUP_LIB, the
# path of a libdedup_c.a built beforehand, skips the cargo build.
set -e
cd "$(dirname "$0")/../.."
if [ -z "$DEDUP_LIB" ]; then
  cargo build -q --release -p dedup-c
  DEDUP_LIB=target/release/libdedup_c.a
fi
php_config="${PHP_CONFIG:-php-config}"
php="$("$php_config" --php-binary)"
mkdir -p target/phpext
if [ "$1" = phpize ]; then
  stage=target/phpext/phpize
  rm -rf "$stage"
  mkdir -p "$stage/libdedup/include" "$stage/libdedup/lib"
  cp bindings/php/config.m4 bindings/php/dedup.c "$stage/"
  cp bindings/c/include/dedup.h "$stage/libdedup/include/"
  cp "$DEDUP_LIB" "$stage/libdedup/lib/"
  (cd "$stage" && "${PHPIZE:-phpize}" >/dev/null && ./configure -q --with-php-config="$php_config" && make -s >/dev/null)
  so="$PWD/$stage/modules/dedup.so"
else
  case "$(uname -s)" in
    Darwin) shared="-bundle -undefined dynamic_lookup"; libs="-liconv" ;;
    *) shared="-shared"; libs="-lpthread -ldl -lm -Wl,--exclude-libs,ALL" ;;
  esac
  # PHP's headers as system headers: the warnings that count are the ones in dedup.c (the
  # PHP_*_FUNCTION macros declare parameters a module may leave unused).
  so="$PWD/target/phpext/dedup.so"
  cc -std=gnu11 -Wall -Wextra -Wno-unused-parameter -Werror -O2 -fPIC $shared \
    -DCOMPILE_DL_DEDUP -DZEND_ENABLE_STATIC_TSRMLS_CACHE=1 \
    $("$php_config" --includes | sed 's/-I/-isystem /g') -I bindings/c/include \
    bindings/php/dedup.c "$DEDUP_LIB" $libs -o "$so"
fi
"$php" -n -d extension="$so" bindings/php/test.php
