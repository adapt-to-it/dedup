// Tests shared by the JavaScript bindings (napi and WebAssembly): same API, same mapping.
import assert from "node:assert/strict";

export function run(m, name) {
  const rt = (v, level4) => m.decode(m.encode(v, level4 === undefined ? undefined : { level4 }));
  for (const level4 of [undefined, true, false]) {
    // Values that round-trip unchanged.
    const same = [
      null, true, false, 0, -1, 42, Number.MAX_SAFE_INTEGER, -Number.MAX_SAFE_INTEGER,
      1.5, -2.25, Infinity, -Infinity, "", "ciao è 🚀", [], [1, "a", null, [2, [3]]],
      {}, { a: 1, b: [{ c: 2.5 }, { c: 3.5 }], d: { e: "x" } },
      JSON.parse('{"__proto__": 1, "constructor": 2}'),
      Array.from({ length: 300 }, (_, i) => ({ id: i, name: `user${i}`, active: i % 2 === 0, points: i / 4 })),
    ];
    for (const v of same) assert.deepStrictEqual(rt(v, level4), v);
    assert.ok(Number.isNaN(rt(NaN, level4)));
    assert.ok(Object.is(rt(-0, level4), -0));
    assert.equal(rt(undefined, level4), null);
    // Integers outside the safe range: BigInt on output; inside the range a BigInt comes back as number.
    assert.equal(rt(2n ** 63n - 1n, level4), 2n ** 63n - 1n);
    assert.equal(rt(-(2n ** 63n), level4), -(2n ** 63n));
    assert.equal(rt(2n ** 53n, level4), 2n ** 53n);
    assert.equal(rt(7n, level4), 7);
    assert.throws(() => m.encode(2n ** 63n));
    // Bytes.
    const b = rt(new Uint8Array([0, 255, 7]), level4);
    assert.ok(b instanceof Uint8Array);
    assert.deepStrictEqual(Array.from(b), [0, 255, 7]);
    // Date: exact milliseconds; invalid Date rejected.
    const d = new Date(Date.UTC(2026, 11, 5, 10, 30, 0, 123));
    const dd = rt(d, level4);
    assert.ok(dd instanceof Date);
    assert.equal(dd.getTime(), d.getTime());
    assert.throws(() => m.encode(new Date(NaN)));
    // Map with string keys -> object; non-string key rejected.
    assert.deepStrictEqual(rt(new Map([["x", 1], ["y", [2]]]), level4), { x: 1, y: [2] });
    assert.throws(() => m.encode(new Map([[1, 2]])));
    // Decimal: object with exactly { mantissa: bigint, scale: number }.
    assert.deepStrictEqual(rt({ mantissa: 12345n, scale: 3 }, level4), { mantissa: 12345n, scale: 3 });
    assert.deepStrictEqual(rt({ p: { mantissa: -1n, scale: 0 } }, level4), { p: { mantissa: -1n, scale: 0 } });
    // Unsupported types.
    assert.throws(() => m.encode(() => 1));
    assert.throws(() => m.encode(Symbol("s")));
  }
  // Multiple roots.
  const roots = [1, "two", { three: 3 }];
  assert.deepStrictEqual(m.decodeMany(m.encodeMany(roots)), roots);
  assert.deepStrictEqual(m.decodeMany(m.encode(5)), [5]);
  assert.throws(() => m.decode(m.encodeMany([1, 2])));
  // Corrupt input: an exception, never a crash.
  const ok = m.encode({ a: [1, 2, 3], b: "repeated text repeated text" });
  assert.ok(ok instanceof Uint8Array);
  assert.throws(() => m.decode(new Uint8Array([1, 2, 3])));
  for (let i = 0; i < ok.length; i++) {
    const bad = Uint8Array.from(ok);
    bad[i] ^= 0xff;
    try { m.decode(bad); } catch (e) { assert.ok(e instanceof Error); }
  }
  // Level 4 is the default: same bytes as { level4: true }.
  const big = Array.from({ length: 200 }, (_, i) => ({ id: i, s: "abc".repeat(i % 7) }));
  assert.deepStrictEqual(Array.from(m.encode(big)), Array.from(m.encode(big, { level4: true })));
  assert.notDeepStrictEqual(Array.from(m.encode(big)), Array.from(m.encode(big, { level4: false })));
  // Optimal parsing: same format, never larger here; ignored without level 4.
  const texts = Array.from({ length: 3000 }, (_, i) => ({ id: i, t: "lorem ipsum dolor ".repeat(i % 13) + i }));
  const opt = m.encodeMany(texts, { optimal: true });
  assert.deepStrictEqual(m.decodeMany(opt), texts);
  assert.ok(opt.length <= m.encodeMany(texts).length);
  assert.deepStrictEqual(
    Array.from(m.encodeMany(texts, { level4: false, optimal: true })),
    Array.from(m.encodeMany(texts, { level4: false })),
  );
  assert.throws(() => m.encode(1, { optimal: 1 }));
  // Memory budget for untrusted input: these 12 bytes are 52 million nulls (about 1.7 GB).
  const bomb = Uint8Array.from(Buffer.from("444455500180aeccfe180200", "hex"));
  assert.throws(() => m.decodeMany(bomb, { maxBytes: 1 << 20 }), /Limit/);
  assert.throws(() => m.decode(bomb, { maxBytes: 1 << 20 }), /Limit/);
  assert.deepStrictEqual(m.decode(ok, { maxBytes: 1 << 20 }), m.decode(ok));
  assert.deepStrictEqual(m.decodeMany(opt, {}), texts);
  for (const maxBytes of [-1, 1.5, "1", NaN]) assert.throws(() => m.decode(ok, { maxBytes }), /maxBytes/);
  assert.throws(() => m.decode(ok, 5), /opts/);
  // Nesting: a value at depth 512 (roots at depth 0) round-trips, one deeper is refused, since
  // no decoder would read it back.
  const nest = (n, inner) => { let v = inner; for (let i = 0; i < n; i++) v = [v]; return v; };
  for (const level4 of [true, false]) {
    for (const v of [nest(512, 1), nest(512, [])]) assert.deepStrictEqual(m.decode(m.encode(v, { level4 })), v);
    assert.throws(() => m.encode(nest(513, 1), { level4 }), /nesting deeper than 512 levels/);
    assert.throws(() => m.encode(nest(100000, 1), { level4 }), /nesting deeper than 512 levels/); // no stack overflow
    assert.throws(() => m.encodeMany([1, { k: nest(512, 1) }], { level4 }), /nesting deeper than 512 levels/);
  }
  console.log(`${name}: ok`);
}
