// Build for wasm32 and generate two wrappers: pkg/node (CommonJS, loads the .wasm itself)
// and pkg/web (ES module with init(), to be called once before use).
import { execFileSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "..", "..");
// The caller's RUSTFLAGS (e.g. target-cpu for the host CPU) do not apply to wasm32.
const env = { ...process.env };
delete env.RUSTFLAGS;
const run = (cmd, args) => execFileSync(cmd, args, { cwd: root, env, stdio: "inherit" });

run("cargo", ["build", "--release", "-q", "-p", "dedup-wasm", "--target", "wasm32-unknown-unknown"]);
const wasm = join(root, "target", "wasm32-unknown-unknown", "release", "dedup_wasm.wasm");
for (const target of ["nodejs", "web"]) {
  const dir = join(here, "pkg", target === "nodejs" ? "node" : "web");
  run("wasm-bindgen", ["--target", target, "--out-dir", dir, wasm]);
}
// pkg/node is CommonJS inside a package with "type": "module".
writeFileSync(join(here, "pkg", "node", "package.json"), '{ "type": "commonjs" }\n');
console.log("wasm: pkg/node, pkg/web");
