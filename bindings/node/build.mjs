// Compila l'addon per questa piattaforma e lo copia come dedup.<piattaforma>-<arch>.node.
// Su Apple Silicon compila per apple-m1, così il binario gira su tutti i Mac M.
import { execFileSync } from "node:child_process";
import { copyFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "..", "..");
const env = { ...process.env };
if (process.platform === "darwin" && process.arch === "arm64") {
  env.RUSTFLAGS = "-C target-cpu=apple-m1";
}
execFileSync("cargo", ["build", "--release", "-q", "-p", "dedup-node"], { cwd: root, env, stdio: "inherit" });

const lib = { darwin: "libdedup_node.dylib", linux: "libdedup_node.so", win32: "dedup_node.dll" }[process.platform];
if (!lib) throw new Error(`piattaforma non supportata: ${process.platform}`);
const out = join(here, `dedup.${process.platform}-${process.arch}.node`);
copyFileSync(join(root, "target", "release", lib), out);
console.log(`addon: ${out}`);
