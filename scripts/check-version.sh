#!/bin/sh
# Check that every manifest carries the same version, and that it matches the tag if one is given.
# Usage: scripts/check-version.sh [vX.Y.Z]
set -e
cd "$(dirname "$0")/.."
want="${1#v}"
status=0
for f in Cargo.toml bindings/*/Cargo.toml playground/Cargo.toml bindings/python/pyproject.toml bindings/*/package.json \
  bindings/php/dedup.c; do
  v=$(sed -n -E -e 's/^(version = |  "version": )"([^"]+)".*/\2/p' \
    -e 's/^#define PHP_DEDUP_VERSION "([^"]+)"/\1/p' "$f" | head -1)
  [ -z "$want" ] && want="$v"
  if [ "$v" != "$want" ]; then
    echo "$f: version $v, expected $want" >&2
    status=1
  fi
done
[ $status -eq 0 ] && echo "all manifests at version $want"
exit $status
