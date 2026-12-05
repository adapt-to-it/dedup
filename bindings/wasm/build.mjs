// Compila in wasm32 e genera due wrapper: pkg/node (CommonJS, carica il .wasm da sé)
// e pkg/web (modulo ES con init() da chiamare una volta prima dell'uso).
import { execFileSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "..", "..");
// RUSTFLAGS del chiamante (es. target-cpu per la CPU host) non valgono per wasm32.
const env = { ...process.env };
delete env.RUSTFLAGS;
const run = (cmd, args) => execFileSync(cmd, args, { cwd: root, env, stdio: "inherit" });

run("cargo", ["build", "--release", "-q", "-p", "dedup-wasm", "--target", "wasm32-unknown-unknown"]);
const wasm = join(root, "target", "wasm32-unknown-unknown", "release", "dedup_wasm.wasm");
for (const target of ["nodejs", "web"]) {
  const dir = join(here, "pkg", target === "nodejs" ? "node" : "web");
  run("wasm-bindgen", ["--target", target, "--out-dir", dir, wasm]);
}
// pkg/node è CommonJS dentro un pacchetto "type": "module".
writeFileSync(join(here, "pkg", "node", "package.json"), '{ "type": "commonjs" }\n');
console.log("wasm: pkg/node, pkg/web");
