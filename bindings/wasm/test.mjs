import { createRequire } from "node:module";
import { run } from "../js_cases.mjs";
run(createRequire(import.meta.url)("./pkg/node/dedup_wasm.js"), "wasm");
