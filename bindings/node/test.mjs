import { createRequire } from "node:module";
import { run } from "../js_cases.mjs";
run(createRequire(import.meta.url)("./dedup.node"), "node");
