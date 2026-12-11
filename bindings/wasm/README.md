# dedup-format-wasm

deDUP in WebAssembly, for browsers and Node. Same API and same type mapping as the native `dedup-format` package.

Node:

```js
import { encode, decode } from "dedup-format-wasm";
const bytes = encode({ id: 1, tag: ["a", "b"] });
decode(bytes); // { id: 1, tag: ["a", "b"] }
```

Browser (ES module): the `.wasm` file must be loaded once with `init()`.

```js
import init, { encode, decode } from "dedup-format-wasm";
await init();
const bytes = encode({ id: 1 });
```

The module is about 480 KB (uncompressed).

Untrusted input: a few bytes of a valid message can expand to gigabytes. Pass a budget, for
example `decode(bytes, { maxBytes: 64 * 2 ** 20 })` (also for `decodeMany`): the decoder throws an
`Error` ("Limit") before the decoded data would take more than about that much memory. Without
`maxBytes` there is no limit.
