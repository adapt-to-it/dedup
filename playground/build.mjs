// Build the playground into playground/dist, the folder GitHub Pages publishes: the page from
// playground/www, pkg/ (wasm-bindgen, --target web) and samples/.
// `node playground/build.mjs --zstd` adds zstd: it needs a clang with the WebAssembly target.
//
// Every reference between files carries ?v=<hash of the target>, so a deploy never mixes a new
// page with an old script still in the browser cache.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "..");
const www = join(here, "www");
const dist = join(here, "dist");
const bindgenOut = join(root, "target", "playground-pkg");
// The caller's RUSTFLAGS (e.g. target-cpu for the host CPU) do not apply to wasm32.
const env = { ...process.env };
delete env.RUSTFLAGS;
const run = (cmd, args) => execFileSync(cmd, args, { cwd: root, env, stdio: "inherit" });

const features = process.argv.includes("--zstd") ? ["--features", "zstd"] : [];
run("cargo", ["build", "--release", "-q", "-p", "dedup-playground", "--target", "wasm32-unknown-unknown", ...features]);
const wasm = join(root, "target", "wasm32-unknown-unknown", "release", "dedup_playground.wasm");
run("wasm-bindgen", ["--target", "web", "--no-typescript", "--out-dir", bindgenOut, wasm]);

rmSync(dist, { recursive: true, force: true });
mkdirSync(join(dist, "pkg"), { recursive: true });
mkdirSync(join(dist, "samples"));

// Writes a file into dist and returns the short hash of its content.
function put(rel, content) {
  writeFileSync(join(dist, rel), content);
  return createHash("sha256").update(content).digest("hex").slice(0, 12);
}
function versioned(text, file, from, version) {
  if (!text.includes(from)) throw new Error(`${file}: reference ${from} not found`);
  return text.replace(from, from.replace(/(["'])$/, `?v=${version}$1`));
}
const read = (dir, name) => readFileSync(join(dir, name), "utf8");

// Leaves first: each file is hashed after the references it contains have been versioned.
const wasmV = put("pkg/dedup_playground_bg.wasm", readFileSync(join(bindgenOut, "dedup_playground_bg.wasm")));
const glue = versioned(read(bindgenOut, "dedup_playground.js"), "dedup_playground.js", "'dedup_playground_bg.wasm'", wasmV);
const glueV = put("pkg/dedup_playground.js", glue);
const appV = put("app.js", versioned(read(www, "app.js"), "app.js", '"./pkg/dedup_playground.js"', glueV));
const cssV = put("style.css", read(www, "style.css"));
let html = read(www, "index.html");
html = versioned(html, "index.html", 'href="style.css"', cssV);
html = versioned(html, "index.html", 'src="app.js"', appV);
put("index.html", html);
copyFileSync(join(root, "esempi", "piccolo.json"), join(dist, "samples", "piccolo.json"));
console.log(`playground: ${dist}${features.length ? " (with zstd)" : ""}`);
