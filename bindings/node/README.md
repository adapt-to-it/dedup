# dedup-format (Node)

Addon nativo per Node di deDUP, un formato binario per il trasferimento di dati strutturati.

```js
const dedup = require("dedup-format");

const buf = dedup.encode({ utenti: [{ id: 1, nome: "Ada" }, { id: 2, nome: "Lin" }] });
dedup.decode(buf).utenti[1].nome; // "Lin"
```

| deDUP | JavaScript |
|---|---|
| int | `number` se intero sicuro, altrimenti `bigint` |
| float | `number` non intero (anche `-0`, `NaN`, `Infinity`) |
| string, bytes | `string`, `Buffer` / `Uint8Array` |
| list, map | `Array`, oggetto o `Map` con chiavi stringa (in uscita sempre oggetti) |
| date | `Date` (precisione al millisecondo, il fuso non si conserva) |
| decimal | `{ mantissa: bigint, scale: number }` |

Per browser e piattaforme senza addon precompilato c'è il pacchetto `dedup-format-wasm`, con la stessa API.
