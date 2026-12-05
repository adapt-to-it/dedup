#!/bin/sh
# Compila l'addon ed esegue i test condivisi.
set -e
cd "$(dirname "$0")"
node build.mjs > /dev/null
node test.mjs
