# dedup-format (Node)

Native Node addon for deDUP, a binary format for transferring structured data.

```js
const dedup = require("dedup-format");

const buf = dedup.encode({ users: [{ id: 1, name: "Ada" }, { id: 2, name: "Lin" }] });
dedup.decode(buf).users[1].name; // "Lin"
```

| deDUP | JavaScript |
|---|---|
| int | `number` if a safe integer, otherwise `bigint` |
| float | non-integer `number` (also `-0`, `NaN`, `Infinity`) |
| string, bytes | `string`, `Buffer` / `Uint8Array` |
| list, map | `Array`, object or `Map` with string keys (on output always objects) |
| date | `Date` (millisecond precision, the time zone is not preserved) |
| decimal | `{ mantissa: bigint, scale: number }` |

For browsers and platforms without a prebuilt addon there is the `dedup-format-wasm` package, with the same API.

Untrusted input: a few bytes of a valid message can expand to gigabytes. Pass a budget, for
example `decode(bytes, { maxBytes: 64 * 2 ** 20 })` (also for `decodeMany`): the decoder throws an
`Error` ("Limit") before the decoded data would take more than about that much memory. Without
`maxBytes` there is no limit.
