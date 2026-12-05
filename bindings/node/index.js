"use strict";
// Load the addon built for the current platform.
const name = `dedup.${process.platform}-${process.arch}.node`;
try {
  module.exports = require(`./${name}`);
} catch (e) {
  throw new Error(`deDUP: addon ${name} not available for this platform (${e.message}). ` +
    "Build it with `npm run build` (requires Rust) or use the WebAssembly package.");
}
