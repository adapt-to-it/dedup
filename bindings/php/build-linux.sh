#!/bin/sh
# Linux builds of the PHP extension, run as root inside almalinux:8 (glibc 2.28, the base of
# cPanel's EA-PHP on EL8: a module built here loads on any newer glibc). From the repository root:
#   bindings/php/build-linux.sh lib
#       -> dist/libdedup_c-VERSION-ARCH-linux-glibc.tar.gz (include/dedup.h, lib/libdedup_c.a)
#   bindings/php/build-linux.sh ext 8.4 [zts]
#       compiles a minimal PHP 8.4 from php.net (sha256 checked), builds dedup.so with phpize
#       against the library from the step above, runs test.php
#       -> dist/php_dedup-VERSION_php8.4-ARCH-linux-glibc-nts.zip (PIE's naming)
set -e
cd "$(dirname "$0")/../.."
version=$(sed -n 's/^#define PHP_DEDUP_VERSION "\(.*\)"/\1/p' bindings/php/dedup.c)
arch=$(uname -m)
pie_arch=$arch
[ "$arch" = aarch64 ] && pie_arch=arm64
libtar="dist/libdedup_c-$version-$arch-linux-glibc.tar.gz"
mkdir -p dist
dnf -q -y install gcc make autoconf diffutils file findutils xz zip >/dev/null

case "$1" in
lib)
  if ! command -v cargo >/dev/null; then
    curl -fsSL https://sh.rustup.rs | sh -s -- -y -q --profile minimal
    . "$HOME/.cargo/env"
  fi
  export CARGO_TARGET_DIR="$PWD/target/linux-$arch"
  cargo build -q --release --locked -p dedup-c
  pkg=$(mktemp -d)
  mkdir -p "$pkg/include" "$pkg/lib"
  cp bindings/c/include/dedup.h "$pkg/include/"
  cp "$CARGO_TARGET_DIR/release/libdedup_c.a" "$pkg/lib/"
  cp LICENSE-APACHE LICENSE-MIT NOTICE "$pkg/"
  tar -czf "$libtar" -C "$pkg" .
  echo "$libtar"
  ;;
ext)
  minor="$2"
  ts=nts
  zts=
  [ "$3" = zts ] && { ts=zts; zts=--enable-zts; }
  # Latest release of the minor version, and its checksum, from php.net's releases API.
  meta=$(curl -fsSL "https://www.php.net/releases/?json&version=$minor")
  full=$(echo "$meta" | /usr/libexec/platform-python -c 'import json,sys; print(json.load(sys.stdin)["version"])')
  sha=$(echo "$meta" | /usr/libexec/platform-python -c 'import json,sys; print([s["sha256"] for s in json.load(sys.stdin)["source"] if s["filename"].endswith(".tar.xz")][0])')
  prefix="/opt/php-$full-$ts"
  if [ ! -x "$prefix/bin/php" ]; then
    src=$(mktemp -d)
    curl -fsSL -o "$src/php.tar.xz" "https://www.php.net/distributions/php-$full.tar.xz"
    echo "$sha  $src/php.tar.xz" | sha256sum -c --quiet
    tar -xJf "$src/php.tar.xz" -C "$src"
    (cd "$src/php-$full" && ./configure -q --prefix="$prefix" --disable-all --disable-cgi --disable-phpdbg $zts \
      && make -s -j"$(nproc)" >/dev/null && make -s install >/dev/null)
  fi
  lib=$(mktemp -d)
  tar -xzf "$libtar" -C "$lib"
  DEDUP_LIB="$lib/lib/libdedup_c.a" PHP_CONFIG="$prefix/bin/php-config" PHPIZE="$prefix/bin/phpize" \
    sh bindings/php/test.sh phpize
  so=target/phpext/phpize/modules/dedup.so
  echo "PHP $full $ts, $(objdump -T "$so" | grep -o 'GLIBC_[0-9.]*' | sort -uV | tail -1) at most"
  zip -q -j "dist/php_dedup-${version}_php$minor-$pie_arch-linux-glibc-$ts.zip" "$so" LICENSE-APACHE LICENSE-MIT NOTICE
  ls dist/php_dedup-"${version}"_php"$minor"-*
  ;;
*)
  echo "usage: $0 lib | ext PHP_MINOR [zts]" >&2
  exit 2
  ;;
esac
