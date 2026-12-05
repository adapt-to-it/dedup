"use strict";
// Carica l'addon compilato per la piattaforma corrente.
const name = `dedup.${process.platform}-${process.arch}.node`;
try {
  module.exports = require(`./${name}`);
} catch (e) {
  throw new Error(`deDUP: addon ${name} non disponibile per questa piattaforma (${e.message}). ` +
    "Compilalo con `npm run build` (serve Rust) oppure usa il pacchetto WebAssembly.");
}
