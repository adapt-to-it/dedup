// Build the playground into playground/www: pkg/ (wasm-bindgen, --target web) and samples/.
// `node playground/build.mjs --zstd` adds zstd: it needs a clang with the WebAssembly target.
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "..");
const www = join(here, "www");
// The caller's RUSTFLAGS (e.g. target-cpu for the host CPU) do not apply to wasm32.
const env = { ...process.env };
delete env.RUSTFLAGS;
const run = (cmd, args) => execFileSync(cmd, args, { cwd: root, env, stdio: "inherit" });

const features = process.argv.includes("--zstd") ? ["--features", "zstd"] : [];
run("cargo", ["build", "--release", "-q", "-p", "dedup-playground", "--target", "wasm32-unknown-unknown", ...features]);
const wasm = join(root, "target", "wasm32-unknown-unknown", "release", "dedup_playground.wasm");
run("wasm-bindgen", ["--target", "web", "--no-typescript", "--out-dir", join(www, "pkg"), wasm]);

mkdirSync(join(www, "samples"), { recursive: true });
copyFileSync(join(root, "esempi", "piccolo.json"), join(www, "samples", "piccolo.json"));
console.log(`playground: ${www}${features.length ? " (with zstd)" : ""}`);
