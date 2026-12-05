// Vettori di conformità deDUP per i binding JavaScript (napi e WebAssembly).
// Uso: node js_conformance.mjs <modulo> <vectors.json>
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";

const modPath = process.argv[2];
const vectorsPath = process.argv[3];
const m = createRequire(import.meta.url)(path.resolve(modPath));
const vectors = JSON.parse(readFileSync(vectorsPath, "utf8"));

// Opzioni che le API dei binding non espongono: con level4 valgono i predefiniti.
const DEFAULTS = {
  shapes: true, value_refs: true, tokens: true,
  block_roots: 0, index: false, crc: false, legend_copy_every: 0,
};
const INT_LIKE = /^(0|[1-9]\d*)$/;
const view = new DataView(new ArrayBuffer(8));

function bitsToFloat(bits) {
  view.setBigUint64(0, bits);
  return view.getFloat64(0);
}

function floatToBits(x) {
  view.setFloat64(0, x);
  return view.getBigUint64(0);
}

const micros = (s) => Number(BigInt(s) / 1000n);
const bytes = (hex) => new Uint8Array(Buffer.from(hex, "hex"));

// Interi: number se nel range sicuro, altrimenti BigInt.
function intJs(b) {
  return b >= -(2n ** 53n - 1n) && b <= 2n ** 53n - 1n ? Number(b) : b;
}

// Valore tipizzato di fmt -> valore JavaScript in ingresso all'encoder.
function toJs(v) {
  switch (v[0]) {
    case "null": return null;
    case "bool": return v[1];
    case "int": return intJs(BigInt(v[1]));
    case "float": return bitsToFloat(BigInt(`0x${v[1]}`));
    case "str": return v[1];
    case "bytes": return bytes(v[1]);
    case "list": return v[1].map(toJs);
    case "map": return Object.fromEntries(v[1].map(([k, x]) => [k, toJs(x)]));
    case "ts": return new Date(micros(v[1]));
    case "dec": return { mantissa: BigInt(v[1]), scale: v[2] };
    default: throw new Error(`unsupported type ${v[0]}`);
  }
}

// Vero se il valore torna senza perdita dalla rappresentazione JavaScript.
function encodable(v) {
  switch (v[0]) {
    case "tstz": case "day": case "time": return false;
    case "ts": return BigInt(v[1]) % 1000n === 0n;
    case "float": {
      const x = bitsToFloat(BigInt(`0x${v[1]}`));
      return !Number.isNaN(x) && !(Number.isInteger(x) && !Object.is(x, -0));
    }
    case "list": return v[1].every(encodable);
    case "map": return v[1].every(([k, x]) => !INT_LIKE.test(k) && encodable(x));
    default: return true;
  }
}

// Confronta il valore decodificato `a` con il valore tipizzato atteso `t`.
function check(t, a, where) {
  const fail = () => { throw new Error(`mismatch at ${where || "/"} (expected ${JSON.stringify(t)})`); };
  switch (t[0]) {
    case "null":
      if (a !== null) fail();
      return;
    case "bool":
      if (a !== t[1]) fail();
      return;
    case "int":
      if (a !== intJs(BigInt(t[1]))) fail();
      return;
    case "float": {
      const want = BigInt(`0x${t[1]}`);
      if (Number.isNaN(bitsToFloat(want))) {
        if (!Number.isNaN(a)) fail();
      } else if (typeof a !== "number" || floatToBits(a) !== want) {
        fail();
      }
      return;
    }
    case "str":
      if (a !== t[1]) fail();
      return;
    case "bytes":
      if (!(a instanceof Uint8Array) || Buffer.compare(a, Buffer.from(t[1], "hex")) !== 0) fail();
      return;
    case "list":
      if (!Array.isArray(a) || a.length !== t[1].length) fail();
      t[1].forEach((x, i) => check(x, a[i], `${where}/${i}`));
      return;
    case "map": {
      if (a === null || typeof a !== "object" || Array.isArray(a)) fail();
      const keys = t[1].map(([k]) => k);
      const got = Object.keys(a);
      if (got.length !== keys.length || keys.some((k) => !Object.hasOwn(a, k))) fail();
      if (!keys.some((k) => INT_LIKE.test(k)) && keys.some((k, i) => got[i] !== k)) fail();
      t[1].forEach(([k, x]) => check(x, a[k], `${where}/${k}`));
      return;
    }
    case "ts": case "tstz": case "time":
      if (!(a instanceof Date) || a.getTime() !== micros(t[1])) fail();
      return;
    case "day":
      if (!(a instanceof Date) || a.getTime() !== t[1] * 86400000) fail();
      return;
    case "dec":
      if (a === null || typeof a !== "object" || a.mantissa !== BigInt(t[1]) || a.scale !== t[2]) fail();
      return;
    default: throw new Error(`unsupported type ${t[0]}`);
  }
}

let current = "";
let cases = 0;
let decoded = 0;
let encoded = 0;
let rejected = 0;
try {
  for (const c of vectors.cases) {
    current = c.name;
    cases++;
    for (const enc of c.encodings) {
      check(["list", c.roots], m.decodeMany(bytes(enc.hex)), "");
      decoded++;
    }
    if (!c.roots.every(encodable)) continue;
    const js = c.roots.map(toJs);
    for (const enc of c.encodings) {
      if (!Object.entries(DEFAULTS).every(([k, v]) => enc.opts[k] === v)) continue;
      const out = Buffer.from(m.encodeMany(js, { level4: enc.opts.entropy })).toString("hex");
      if (out !== enc.hex) throw new Error(`encode mismatch (entropy=${enc.opts.entropy}): got ${out}`);
      encoded++;
    }
  }
  for (const inv of vectors.invalid) {
    current = inv.name;
    let threw = false;
    try {
      m.decodeMany(bytes(inv.hex));
    } catch {
      threw = true;
    }
    if (!threw) throw new Error("accepted, must be rejected");
    rejected++;
  }
} catch (e) {
  console.error(`js conformance: FAIL ${current}: ${e.message}`);
  process.exit(1);
}
console.log(`cases ${cases}, decoded ${decoded}, encoded ${encoded}, invalid rejected ${rejected}`);
console.log(`js conformance: ok (${modPath})`);
