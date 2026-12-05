# dedup-format-wasm

deDUP in WebAssembly, per browser e Node. Stessa API e stessa mappatura dei tipi del pacchetto nativo `dedup-format`.

Node:

```js
import { encode, decode } from "dedup-format-wasm";
const bytes = encode({ id: 1, tag: ["a", "b"] });
decode(bytes); // { id: 1, tag: ["a", "b"] }
```

Browser (modulo ES): il file `.wasm` va caricato una volta con `init()`.

```js
import init, { encode, decode } from "dedup-format-wasm";
await init();
const bytes = encode({ id: 1 });
```

Il modulo occupa circa 480 KB (non compresso).
