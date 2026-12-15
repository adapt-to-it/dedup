dnl deDUP PHP extension: phpize && ./configure && make && make install.
dnl dedup.c is compiled here; the format itself comes from the static C library of
dnl bindings/c (libdedup_c.a and dedup.h), built with Rust or downloaded prebuilt.

PHP_ARG_ENABLE([dedup],
  [whether to enable deDUP support],
  [AS_HELP_STRING([--enable-dedup], [Enable deDUP support])],
  [yes])

PHP_ARG_WITH([dedup-lib],
  [for the deDUP C library],
  [AS_HELP_STRING([--with-dedup-lib=DIR],
    [Directory with include/dedup.h and lib/libdedup_c.a. Default: libdedup/ next to
     this file, then the build in the deDUP repository (cargo build --release -p dedup-c)])],
  [no],
  [no])

if test "$PHP_DEDUP" != "no"; then
  AC_MSG_CHECKING([for dedup.h and libdedup_c.a])
  DEDUP_INC=
  DEDUP_LIB=
  dedup_srcdir=PHP_EXT_SRCDIR([dedup])
  dnl First match wins: an include directory and a library directory.
  dedup_try() {
    if test -z "$DEDUP_LIB" && test -r "$1/dedup.h" && test -r "$2/libdedup_c.a"; then
      DEDUP_INC=`cd "$1" && pwd`
      DEDUP_LIB=`cd "$2" && pwd`/libdedup_c.a
    fi
  }
  if test "$PHP_DEDUP_LIB" != "no"; then
    dedup_try "$PHP_DEDUP_LIB/include" "$PHP_DEDUP_LIB/lib"
  else
    dedup_try "$dedup_srcdir/libdedup/include" "$dedup_srcdir/libdedup/lib"
    dedup_try "$dedup_srcdir/../c/include" "$dedup_srcdir/../../target/release"
  fi
  dnl In the repository (a git checkout, or the source archive PIE downloads) with no library
  dnl built yet: build it, if cargo is there.
  if test -z "$DEDUP_LIB" && test "$PHP_DEDUP_LIB" = "no" && test -r "$dedup_srcdir/../../Cargo.toml"; then
    AC_MSG_RESULT([not built yet])
    AC_PATH_PROG([CARGO], [cargo], [no], [$PATH:$HOME/.cargo/bin])
    if test "$CARGO" != "no"; then
      AC_MSG_NOTICE([building libdedup_c.a with $CARGO (Rust, about a minute)])
      (cd "$dedup_srcdir/../.." && CARGO_TARGET_DIR="$PWD/target" "$CARGO" build --release --locked -p dedup-c) ||
        AC_MSG_ERROR([cargo build --release -p dedup-c failed])
      dedup_try "$dedup_srcdir/../c/include" "$dedup_srcdir/../../target/release"
    fi
    AC_MSG_CHECKING([for dedup.h and libdedup_c.a])
  fi
  if test -z "$DEDUP_LIB"; then
    AC_MSG_RESULT([not found])
    AC_MSG_ERROR([libdedup_c.a not found. Install Rust (https://rustup.rs) and configure again, or
in the deDUP repository run
  cargo build --release -p dedup-c
or extract the prebuilt library of a GitHub Release (libdedup_c-VERSION-TARGET.tar.gz) and pass
  --with-dedup-lib=DIR (DIR/include/dedup.h, DIR/lib/libdedup_c.a)])
  fi
  AC_MSG_RESULT([$DEDUP_LIB])

  PHP_ADD_INCLUDE([$DEDUP_INC])
  dnl The archive by path, not -ldedup_c: next to it may sit libdedup_c.so or .dylib.
  DEDUP_SHARED_LIBADD="$DEDUP_LIB"
  dnl Native libraries of the Rust standard library (rustc --print native-static-libs).
  case $host_os in
    darwin*)
      PHP_ADD_LIBRARY([iconv], [1], [DEDUP_SHARED_LIBADD])
      dnl Without a deployment target, phpize's libtool links with -flat_namespace: ld64 then
      dnl leaves references to private Rust symbols for dyld to bind, and loading fails with
      dnl "symbol not found in flat namespace". With one (Rust's minimum by default) it uses
      dnl -undefined dynamic_lookup. This file is read before libtool is configured.
      if test -z "$MACOSX_DEPLOYMENT_TARGET"; then
        case $host_cpu in
          aarch64*|arm64*) MACOSX_DEPLOYMENT_TARGET=11.0 ;;
          *) MACOSX_DEPLOYMENT_TARGET=10.12 ;;
        esac
        export MACOSX_DEPLOYMENT_TARGET
      fi
      ;;
    *)
      PHP_ADD_LIBRARY([pthread], [1], [DEDUP_SHARED_LIBADD])
      PHP_ADD_LIBRARY([dl], [1], [DEDUP_SHARED_LIBADD])
      PHP_ADD_LIBRARY([m], [1], [DEDUP_SHARED_LIBADD])
      dnl Keep the Rust symbols of the archive out of the module's dynamic symbol table.
      DEDUP_SHARED_LIBADD="$DEDUP_SHARED_LIBADD -Wl,--exclude-libs,ALL"
      ;;
  esac
  PHP_SUBST([DEDUP_SHARED_LIBADD])

  PHP_NEW_EXTENSION([dedup], [dedup.c], [$ext_shared], [], [-DZEND_ENABLE_STATIC_TSRMLS_CACHE=1])
fi
