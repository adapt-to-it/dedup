// Test condivisi dai binding JavaScript (napi e WebAssembly): stessa API, stessa mappatura.
import assert from "node:assert/strict";

export function run(m, name) {
  const rt = (v, level4) => m.decode(m.encode(v, level4 === undefined ? undefined : { level4 }));
  for (const level4 of [undefined, true, false]) {
    // Valori che tornano identici.
    const same = [
      null, true, false, 0, -1, 42, Number.MAX_SAFE_INTEGER, -Number.MAX_SAFE_INTEGER,
      1.5, -2.25, Infinity, -Infinity, "", "ciao è 🚀", [], [1, "a", null, [2, [3]]],
      {}, { a: 1, b: [{ c: 2.5 }, { c: 3.5 }], d: { e: "x" } },
      JSON.parse('{"__proto__": 1, "constructor": 2}'),
      Array.from({ length: 300 }, (_, i) => ({ id: i, nome: `utente${i}`, attivo: i % 2 === 0, punti: i / 4 })),
    ];
    for (const v of same) assert.deepStrictEqual(rt(v, level4), v);
    assert.ok(Number.isNaN(rt(NaN, level4)));
    assert.ok(Object.is(rt(-0, level4), -0));
    assert.equal(rt(undefined, level4), null);
    // Interi fuori dal range sicuro: BigInt in uscita; dentro il range un BigInt torna number.
    assert.equal(rt(2n ** 63n - 1n, level4), 2n ** 63n - 1n);
    assert.equal(rt(-(2n ** 63n), level4), -(2n ** 63n));
    assert.equal(rt(2n ** 53n, level4), 2n ** 53n);
    assert.equal(rt(7n, level4), 7);
    assert.throws(() => m.encode(2n ** 63n));
    // Byte.
    const b = rt(new Uint8Array([0, 255, 7]), level4);
    assert.ok(b instanceof Uint8Array);
    assert.deepStrictEqual(Array.from(b), [0, 255, 7]);
    // Date: millisecondi esatti; Date non valida rifiutata.
    const d = new Date(Date.UTC(2026, 11, 5, 10, 30, 0, 123));
    const dd = rt(d, level4);
    assert.ok(dd instanceof Date);
    assert.equal(dd.getTime(), d.getTime());
    assert.throws(() => m.encode(new Date(NaN)));
    // Map con chiavi stringa → oggetto; chiave non stringa rifiutata.
    assert.deepStrictEqual(rt(new Map([["x", 1], ["y", [2]]]), level4), { x: 1, y: [2] });
    assert.throws(() => m.encode(new Map([[1, 2]])));
    // Decimale: oggetto con esattamente { mantissa: bigint, scale: number }.
    assert.deepStrictEqual(rt({ mantissa: 12345n, scale: 3 }, level4), { mantissa: 12345n, scale: 3 });
    assert.deepStrictEqual(rt({ p: { mantissa: -1n, scale: 0 } }, level4), { p: { mantissa: -1n, scale: 0 } });
    // Tipi non supportati.
    assert.throws(() => m.encode(() => 1));
    assert.throws(() => m.encode(Symbol("s")));
  }
  // Più radici.
  const roots = [1, "due", { tre: 3 }];
  assert.deepStrictEqual(m.decodeMany(m.encodeMany(roots)), roots);
  assert.deepStrictEqual(m.decodeMany(m.encode(5)), [5]);
  assert.throws(() => m.decode(m.encodeMany([1, 2])));
  // Ingresso corrotto: eccezione, mai crash.
  const ok = m.encode({ a: [1, 2, 3], b: "testo ripetuto testo ripetuto" });
  assert.ok(ok instanceof Uint8Array);
  assert.throws(() => m.decode(new Uint8Array([1, 2, 3])));
  for (let i = 0; i < ok.length; i++) {
    const bad = Uint8Array.from(ok);
    bad[i] ^= 0xff;
    try { m.decode(bad); } catch (e) { assert.ok(e instanceof Error); }
  }
  // Il livello 4 è il predefinito: stessi byte di { level4: true }.
  const big = Array.from({ length: 200 }, (_, i) => ({ id: i, s: "abc".repeat(i % 7) }));
  assert.deepStrictEqual(Array.from(m.encode(big)), Array.from(m.encode(big, { level4: true })));
  assert.notDeepStrictEqual(Array.from(m.encode(big)), Array.from(m.encode(big, { level4: false })));
  console.log(`${name}: ok`);
}
