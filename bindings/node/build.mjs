// Compila l'addon e lo copia come dedup.<piattaforma>-<arch>.node.
// Uso: node build.mjs [--target <triple rust> --name <piattaforma>-<arch>]
// Senza argomenti compila per la macchina corrente. Su Apple Silicon compila per apple-m1,
// così il binario gira su tutti i Mac M.
import { execFileSync } from "node:child_process";
import { copyFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "..", "..");
const arg = (flag) => {
  const i = process.argv.indexOf(flag);
  return i > 0 ? process.argv[i + 1] : undefined;
};
const target = arg("--target");
const name = arg("--name") ?? `${process.platform}-${process.arch}`;
const os = name.split("-")[0];

const env = { ...process.env };
if (!target && process.platform === "darwin" && process.arch === "arm64") {
  env.RUSTFLAGS = "-C target-cpu=apple-m1";
}
const cargoArgs = ["build", "--release", "-q", "-p", "dedup-node"];
if (target) cargoArgs.push("--target", target);
execFileSync("cargo", cargoArgs, { cwd: root, env, stdio: "inherit" });

const lib = { darwin: "libdedup_node.dylib", linux: "libdedup_node.so", win32: "dedup_node.dll" }[os];
if (!lib) throw new Error(`piattaforma non supportata: ${os}`);
const dir = target ? join(root, "target", target, "release") : join(root, "target", "release");
const out = join(here, `dedup.${name}.node`);
copyFileSync(join(dir, lib), out);
console.log(`addon: ${out}`);
