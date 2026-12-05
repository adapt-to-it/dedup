# deDUP — specifica del formato v0 (bozza)

> Nome: **deDUP**. Estensione proposta: `.ddup`. Magic: `DDUP`.
> Stato: **bozza**. Le sezioni marcate *[DECISO]* sono fissate; quelle marcate *[PROVVISORIO]* sono proposte da validare con il prototipo e i benchmark.

---

## 1. Principi *[DECISO]*

1. **Si parte dal dato, non dal testo.** Il formato rappresenta un modello di dati proprio (§2), non è una codifica del JSON.
2. **Messaggio autosufficiente.** Tutto ciò che serve a decodificare viaggia nel messaggio: nessun dizionario esterno.
3. **Legenda a due livelli.** Una legenda globale per il messaggio, più una Δlegenda facoltativa per ogni blocco. Un blocco dipende solo dalla legenda globale, mai da altri blocchi.
4. **Decoder semplice, encoder libero.** La specifica descrive *come leggere*. Come l'encoder trova le ripetizioni (hash, SIMD, tokenizzazione) non è normativo: un encoder che non deduplica nulla produce comunque un messaggio valido.
5. **Indipendente dal linguaggio.** La specifica è il contratto. Ogni implementazione deve superare la suite di conformità (§12).
6. **Mai più pesante del necessario.** Se la legenda non si ripaga, l'encoder può ometterla e scrivere tutto in forma letterale.

---

## 2. Modello dei dati

| Tipo | Descrizione | Stato |
|---|---|---|
| `null` | assenza di valore | DECISO |
| `bool` | vero/falso | DECISO |
| `int` | intero con segno a 64 bit | DECISO |
| `float` | IEEE 754, 32 o 64 bit | DECISO |
| `string` | sequenza UTF-8 valida | DECISO |
| `bytes` | binario puro | DECISO |
| `list` | sequenza ordinata di valori | DECISO |
| `map` | coppie chiave → valore, chiavi solo `string` | DECISO |
| `date` | istante, istante con fuso, data, ora (stile SQL, §6.4) | DECISO |
| `decimal` | decimale esatto: mantissa intera + scala (§6.5) | DECISO |

Note di mappatura per i linguaggi:
- `int` oltre ±2⁵³ in JavaScript → `BigInt`.
- `map` preserva l'ordine di inserimento delle chiavi (necessario per le forme, §5.2).

---

## 3. Primitive di codifica *[DECISO]*

- **varint**: intero senza segno LEB128 (7 bit per byte, bit alto = "continua"). Valori 0–127 occupano 1 byte, 128–16.383 ne occupano 2. Tutti gli indici della legenda sono varint.
- **zvarint**: intero con segno in codifica zigzag (`(n << 1) ^ (n >> 63)`), poi varint. Usato da `date` e `decimal`.
- **float**: little-endian.
- **Stringhe**: byte UTF-8 grezzi, preceduti dalla lunghezza in byte.

---

## 4. Struttura del messaggio *[DECISO]*

```
┌──────────────────┐
│ HEADER           │
├──────────────────┤
│ LEGENDA GLOBALE  │  chiavi, forme, valori, token
├──────────────────┤
│ BLOCCO 1         │  Δlegenda₁ (facoltativa) + dati
│ BLOCCO 2         │  Δlegenda₂ (facoltativa) + dati
│ ...              │
├──────────────────┤
│ INDICE BLOCCHI   │  facoltativo
├──────────────────┤
│ TRAILER          │  facoltativo, presente se c'è l'indice
└──────────────────┘
```

### 4.1 Header *[PROVVISORIO]*

| Campo | Dimensione | Contenuto |
|---|---|---|
| magic | 4 byte | `DDUP` (`0x44 0x44 0x55 0x50`) |
| versione | 1 byte | `0x01` per la v1; i decoder rifiutano le versioni che non conoscono. `0x00` erano le bozze, non più leggibili |
| flag | 1 byte | vedi sotto |
| lunghezza legenda globale | varint | byte della sezione legenda (di §5, o impacchettata con il flag 6); `0` = nessuna legenda |

Bit dei flag:

| Bit | Significato |
|---|---|
| 0 | livello 1: forme attive |
| 1 | livello 2: riferimenti a valori attivi |
| 2 | livello 3: stringhe tokenizzate attive |
| 3 | livello 4: dati di blocco in colonne con codifica a entropia (§7.1) |
| 4 | indice blocchi + trailer presenti |
| 5 | checksum CRC32C per blocco presente |
| 6 | la legenda globale è nella forma impacchettata (§5.7) |
| 7 | riservato, deve essere `0` |

Un decoder v0 che trova un bit riservato a `1` deve rifiutare il messaggio. I bit 0–2 sono informativi: il decoder accetta i tag corrispondenti anche se il bit è a `0`. Lunghezza legenda `0` = tutte le sezioni vuote, nessun byte di legenda.

---

## 5. Legenda *[DECISO nella struttura, PROVVISORIO nei byte]*

La legenda contiene quattro sezioni, sempre in quest'ordine. Ogni sezione inizia con il numero di voci (varint); una sezione vuota è il solo byte `0x00`.

### 5.1 Chiavi
Per ogni voce: `lunghezza (varint)` + byte UTF-8.

### 5.2 Forme
Una forma è un insieme ordinato di chiavi condiviso da più oggetti.
Per ogni voce: `numero di chiavi (varint)` + `indice chiave (varint)` × N.

### 5.3 Valori
Valori scalari ripetuti (tipicamente stringhe). Ogni voce è un valore codificato come nel corpo (§6), ma solo con i tag `0`, `1`, `2`, `3`, `4`, `6`, `B`, `C` (niente `list`, `map`, forme, stringhe tokenizzate, riferimenti).

### 5.4 Token
Frammenti di stringa (radici, prefissi, suffissi) usati dalle stringhe tokenizzate (§6.3).
Per ogni voce: `lunghezza (varint)` + byte. Un token non è necessariamente UTF-8 valido da solo; la stringa ricostruita deve esserlo.

### 5.5 Spazio degli indici
Per ogni sezione, gli indici sono unici:

```
0 … G−1        voci della legenda globale
G … G+D−1      voci della Δlegenda del blocco corrente
```

La Δlegenda di un blocco ha la stessa struttura della legenda globale e vale solo dentro quel blocco.

**Ordine per frequenza (raccomandato all'encoder, non normativo).** In ogni sezione le voci vanno ordinate per numero di usi decrescente. Così le più usate cadono negli indici più bassi:

| Dove | Indici con costo minimo |
|---|---|
| riferimento a valore, forma (parametro nel tag) | 0–14 → 1 byte in totale |
| chiave, voce di forma (varint) | 0–127 → 1 byte |
| token dentro una stringa tokenizzata (`p = 2 × indice`) | 0–63 → 1 byte |

Il decoder non dipende dall'ordine.

### 5.6 Ripetizione della legenda globale (canali con perdite)
Un blocco può contenere una copia integrale della legenda globale (flag di blocco, §7). Serve a chi si collega a metà flusso o ha perso l'inizio. Sui canali affidabili non si usa.

### 5.7 Legenda impacchettata *[PROVVISORIO]*
Una legenda (globale, copia o Δ) può stare in forma *impacchettata*; lo dicono il flag 6 dell'header per la globale e il flag 2 del blocco per copia e Δ. La lunghezza che la precede conta i byte impacchettati.

La forma impacchettata è fatta di due flussi nel formato di §7.1 (lunghezza originale · modo `0–3` · corpo), con una storia LZ propria che parte vuota e comprende entrambi:

1. **testo**: i byte di tutte le chiavi (§5.1) e poi di tutti i token (§5.4), concatenati senza separatori;
2. **struttura**: la legenda di §5 senza quei byte. Restano i conteggi, la lunghezza di ogni chiave e di ogni token, le forme e i valori.

Il decoder legge la struttura come una legenda di §5 e prende i byte di ogni chiave e di ogni token dal flusso di testo, nell'ordine. Rifiuta byte non consumati nei due flussi o dopo di essi. L'encoder sceglie la forma più corta (non normativo); il prototipo impacchetta solo con il livello 4.

---

## 6. Codifica dei valori *[PROVVISORIO]*

Ogni valore inizia con un **byte di tag**: 4 bit alti = tipo, 4 bit bassi = parametro breve. Il parametro `0–14` è il valore diretto; `15` significa "segue un varint".

| Tipo (hex) | Significato | 4 bit bassi |
|---|---|---|
| `0` | costante | `0` null, `1` false, `2` true |
| `1` | int ≥ 0 | valore (0–14) o 15 → varint |
| `2` | int < 0 | n, con valore = −1 − n |
| `3` | float | `0` = f32 (4 byte), `1` = f64 (8 byte), `2` = decimale (§6.6) |
| `4` | string letterale | lunghezza in byte |
| `5` | string tokenizzata | numero di parti |
| `6` | bytes | lunghezza |
| `7` | list | numero di elementi |
| `8` | map libera | numero di coppie |
| `9` | oggetto con forma | indice della forma |
| `A` | riferimento a valore | indice nella sezione valori |
| `B` | date | sottotipo (§6.4) |
| `C` | decimal | sottotipo (§6.5) |
| `D–F` | — | riservati |

### 6.1 Map libera (`8`)
Per ogni coppia: `indice chiave (varint)` + valore. Le chiavi stanno sempre nella legenda (globale o Δ).

### 6.2 Oggetto con forma (`9`)
Seguono solo i valori, nell'ordine delle chiavi della forma. Nessuna chiave nel corpo.

### 6.3 String tokenizzata (`5`)
Seguono N parti. Ogni parte è un varint `p`:
- `p` pari → token con indice `p / 2`;
- `p` dispari → letterale di lunghezza `(p − 1) / 2`, seguito da quei byte.

Così token e testo letterale si distinguono senza caratteri di escape.

Esempio: `"attività"` con token `T7 = "attiv"` → `0x52` (2 parti) · `0x0E` (T7) · `0x09` (letterale da 4 byte) · `ità`.

### 6.4 Date (`B`) — stile SQL

| Sottotipo | Equivalente SQL | Seguono |
|---|---|---|
| `0` | `TIMESTAMP` UTC | zvarint: microsecondi dal 1970-01-01T00:00:00Z |
| `1` | `TIMESTAMP WITH TIME ZONE` | zvarint: microsecondi UTC · zvarint: offset del fuso in minuti |
| `2` | `DATE` | zvarint: giorni dal 1970-01-01 |
| `3` | `TIME` | varint: microsecondi dalla mezzanotte locale |
| `4–15` | — | riservati |

Il sottotipo `1` conserva l'offset (es. `+60`), non il nome del fuso (`Europe/Rome`).

### 6.5 Decimal (`C`) — stile SQL `DECIMAL(p, s)`

Valore = `mantissa × 10^(−scala)`.

| Sottotipo | Seguono |
|---|---|
| `0` | zvarint: mantissa (entro 64 bit) · varint: scala |
| `1` | varint: lunghezza N · N byte: mantissa in complemento a due big-endian · varint: scala |
| `2–15` | riservati |

Esempio: `123.45` → `0xC0` · zvarint(12345) · `0x02`.

---

### 6.6 Float decimale (tag `32`)

Payload: `zvarint(m)` seguito da un byte di scala `s`. Il valore è il float64 `m / 10^s`, calcolato come divisione IEEE tra `m` e `10^s`, entrambi esatti in float64. Vincoli: `|m| ≤ 2^53` e `s ≤ 22`; fuori da questi limiti il decoder rifiuta il valore. Con questi vincoli la divisione è correttamente arrotondata, quindi il risultato coincide con la lettura del decimale `m·10^-s`.

L'encoder usa la rappresentazione decimale più corta che rilegge esattamente il float (stessi bit) e la sceglie solo se è più breve della forma binaria (`30` o `31`). `-0.0`, NaN e infiniti restano binari. Un decoder non deve mai produrre un valore diverso da `m / 10^s`.

## 7. Blocchi *[PROVVISORIO]*

Il contenuto del messaggio è una **sequenza di valori radice**. Un blocco contiene solo valori radice interi.

| Campo | Contenuto |
|---|---|
| flag blocco | 1 byte: bit 0 = contiene copia della legenda globale; bit 1 = contiene Δlegenda; bit 2 = copia e Δlegenda sono impacchettate (§5.7) |
| [copia legenda globale] | se bit 0 |
| [lunghezza Δlegenda + Δlegenda] | se bit 1 |
| numero di valori radice | varint |
| lunghezza dati | varint, in byte |
| dati | i valori radice codificati |
| [CRC32C] | 4 byte, se il flag di header bit 5 è attivo |

- I blocchi si susseguono fino alla fine del messaggio, oppure fino all'offset dell'indice se il flag 4 è attivo.
- La copia della legenda globale e la Δlegenda sono precedute dalla loro lunghezza in byte (varint) e hanno la struttura di §5, oppure quella impacchettata di §5.7 se il bit 2 è attivo.
- Il CRC32C (little-endian) copre tutti i byte del blocco dal flag di blocco all'ultimo byte di dati.

Un singolo valore radice molto grande (per esempio una `list` enorme) va spezzato dall'encoder in più valori radice: è una scelta dell'applicazione, non del formato.

### 7.1 Livello 4: colonne ed entropia *[PROVVISORIO]*

Con il bit 3 dell'header attivo, il campo **dati** di ogni blocco è in forma *impacchettata*; "lunghezza dati" e CRC si riferiscono ai byte impacchettati. Spacchettando si ottengono esattamente i byte dei dati di §6, che si decodificano come sempre. Header, indice e trailer non cambiano; la legenda può usare gli stessi flussi (§5.7).

**Colonne.** I byte dei dati si ripartiscono in flussi percorrendo la grammatica di §6:
- il flusso `0` riceve tutto ciò che non sta dentro un campo di un oggetto con forma;
- per un oggetto con forma `s` (tag `9`), i byte del valore del campo `i` vanno nel flusso `c(s, i)`, compresi i valori annidati; il tag `9` stesso resta nel flusso corrente;
- un oggetto con forma annidato manda i suoi campi nelle proprie colonne;
- `c(s, i)` vale `1, 2, 3…` nell'ordine in cui la coppia `(s, i)` compare per la prima volta nella percorsa.

Ogni byte (tag, varint, payload) va nel flusso corrente al momento in cui viene letto. Chi spacchetta ripercorre la stessa grammatica leggendo dal flusso corrente, quindi le colonne non hanno bisogno di separatori. Per conoscere il numero di campi di una forma serve la legenda (globale + Δ del blocco).

**Numeri: delta e piani di byte.** Durante la percorsa, in qualsiasi flusso `S`:
- un **int** (tag `1x`/`2x`) il cui valore `v` sta in un i64 si scrive in `S` come marcatore `D0`, seguito da `zvarint(v − prec_int[S])` (sottrazione i64 modulare); poi `prec_int[S] = v`. Gli int fuori dall'intervallo i64 restano con i byte originali.
- una **date istante UTC** (tag `B0`) si scrive come marcatore `D1`, seguito da `zvarint(µs − prec_date[S])` (modulare); poi `prec_date[S] = µs`.
- `prec_int[S]` e `prec_date[S]` partono da `0` in ogni blocco.
- un **float decimale** (tag `32`): tag e scala restano in `S`; la mantissa `m` si scrive come `zvarint(m − prec_dec[S])` (modulare), poi `prec_dec[S] = m`; `prec_dec[S]` parte da `0` in ogni blocco.
- i byte del **varint di delta** dopo `D0`/`D1`, della **mantissa delta** di un float decimale e del **payload di un float** (tag `30`/`31`) non vanno in `S`: il byte di posizione `k` (da `0`) va nel flusso *piano* `p(S, k)`. Il marcatore o il tag restano in `S`.
- i flussi piano ricevono il numero successivo libero alla loro prima comparsa, come le colonne.

Chi spacchetta, letto `D0`/`D1` in `S`, legge il varint dai piani di `S`, ricostruisce il valore e riscrive la codifica di §6 nella forma minima (parametro diretto fino a 14). Per questo, con il livello 4, l'encoder deve usare per int e date `B0` la codifica minima. I marcatori `D0` e `D1` esistono solo nei flussi impacchettati: nei dati di §6 il tipo `D` resta riservato.

**Scelte dell'encoder con il livello 4 (non normativo).** Con il livello 4 l'encoder non usa riferimenti a valori né token: le colonne e l'LZ con storia condivisa trovano le stesse ripetizioni, e i riferimenti le spezzerebbero. Il formato non cambia: un decoder accetta anche messaggi con riferimenti e token insieme al livello 4.

**Limiti del decoder.** Un decoder rifiuta un blocco in cui la somma delle lunghezze originali dei flussi supera 2²⁸ byte e un annidamento oltre 512 livelli (`list`, `map`, oggetti con forma). Rifiuta anche un sotto-flusso del modo 3 (letterali, lunghezze, codici) più lungo del flusso che lo contiene. Un encoder conforme spezza ai confini fra radici i blocchi che supererebbero il limite; una singola radice oltre il limite non è codificabile al livello 4.

**Formato impacchettato.**

| Campo | Contenuto |
|---|---|
| intestazione | varint `L·2 + u`: `L` = flussi logici (colonne e piani di §7.1), `u` = 1 se alcuni sono uniti |
| mappa di unione | solo se `u = 1`: `⌈L/8⌉` byte, bit `i` (bit `i mod 8` del byte `i div 8`) = 1 se il flusso logico `i` è unito; almeno un bit a 1, bit oltre `L` a 0 |
| per ogni flusso fisico | lunghezza originale (varint) · modo (1 byte) · corpo |

Senza unione i flussi fisici sono i flussi logici, nello stesso ordine. Con l'unione i flussi fisici sono i logici non uniti, nel loro ordine, seguiti da un solo flusso *comune*: tutti i byte dei flussi uniti vanno nel comune, nell'ordine in cui la percorsa li scrive (quindi interfogliati). Chi spacchetta legge ogni flusso unito dal comune, nello stesso ordine. L'encoder unisce i flussi piccoli, dove la tabella Huffman e l'intestazione pesano più dei dati (non normativo).

| Modo | Corpo |
|---|---|
| `0` grezzo | i byte così come sono |
| `1` Huffman | tabella delle lunghezze (vedi *Tabella Huffman*) · lunghezza in byte del flusso di bit (varint) · bit |
| `2` costante | 1 byte, ripetuto per la lunghezza originale |
| `3` LZ | numero di sequenze (varint) · 4 sotto-flussi nel formato di questa tabella, solo modi `0–2`: *letterali*, *codici L*, *codici M*, *codici C* · bit extra (vedi *Modo LZ*) |

**Modo LZ.** Il flusso è una serie di sequenze `(L, M, C)`: copia i prossimi `L` byte dal sotto-flusso *letterali*, poi copia `M + 4` byte a partire da `D` byte prima della posizione corrente (le copie possono sovrapporsi, come in LZ77). Dopo l'ultima sequenza si copiano i letterali rimasti.

*Codici con bit extra.* Ogni valore `v` fra `L`, `M`, `C` si scrive come un byte di *codice* nel proprio sotto-flusso più alcuni *bit extra*: `v < 16` → codice `v`, nessun bit extra; altrimenti, con `n` = posizione del bit più alto di `v` (`n ≥ 4`) e `t` = il bit sotto di esso, codice `16 + 2·(n − 4) + t` e bit extra = gli `n − 1` bit bassi di `v`. I bit extra di tutte le sequenze stanno in un solo sotto-flusso di bit, nell'ordine delle sequenze e, per ogni sequenza, `L`, `M`, `C`; ogni valore dal bit meno significativo, i byte riempiti dal bit meno significativo. Codici oltre `16 + 2·59 + 1 = 135` sono errati.

Corpo del modo `3`: numero di sequenze (varint) · sotto-flussi *letterali*, *codici L*, *codici M*, *codici C* (ciascuno con lunghezza originale, modo `0–2` e corpo) · lunghezza in byte dei bit extra (varint) · bit extra. Il decoder rifiuta bit extra non consumati, salvo il riempimento dell'ultimo byte, che deve essere zero.

*Storia condivisa.* La posizione corrente si conta sulla concatenazione dei byte originali di tutti i flussi del blocco già decodificati (in ordine di id, qualunque sia il loro modo) seguita dal flusso in corso: `D` può risalire dentro i flussi precedenti. I sotto-flussi del modo LZ non fanno parte della storia.

*Distanze ripetute.* Ogni flusso in modo LZ parte con `rep = [1, 4, 8]`. Il codice `C` vale: `0`, `1`, `2` → `D = rep[C]`, e quel valore si sposta in testa a `rep`; `C ≥ 3` → `D = C − 2`, inserito in testa a `rep` (l'ultimo esce).

Il decoder rifiuta una distanza oltre i byte di storia già prodotti, sotto-flussi non consumati del tutto e un totale diverso dalla lunghezza originale. Come trovare i match è una scelta dell'encoder.

**Tabella Huffman.** Inizia con un varint `n`:

| `n` | Tabella |
|---|---|
| `1–256` | *coppie*: `n` coppie *(simbolo, lunghezza del codice 1–12)*, 2 byte ciascuna, simboli distinti |
| `0` | *intervallo*: `lo`, `hi` (1 byte ciascuno, `lo ≤ hi`), poi `⌈(hi − lo + 1)/2⌉` byte con un nibble per ogni simbolo da `lo` a `hi`: lunghezza del codice `1–12`, `0` = simbolo assente. Il simbolo `lo + i` sta nel byte `i div 2`, nibble basso se `i` è pari |

Nella forma a intervallo `lo` e `hi` hanno lunghezza non nulla, i nibble `13–15` sono errati e il nibble di riempimento dell'ultimo byte è `0`. Le due forme descrivono lo stesso codice; l'encoder sceglie la più corta (non normativo). In entrambe il decoder rifiuta lunghezze che violano la disuguaglianza di Kraft.

**Huffman canonico.** I codici si assegnano ordinando i simboli per (lunghezza, valore del byte) crescenti, a partire dal codice `0`, come in deflate. Bit scritti dal più significativo, ultimo byte completato con zeri. Lunghezza massima del codice 12 bit. Un flusso con un solo simbolo usa il modo `2`.

L'encoder sceglie il modo per ogni flusso (di norma il più corto). Il decoder accetta tutti e quattro.

---

## 8. Indice blocchi e trailer *[PROVVISORIO]*

**Indice:** numero di blocchi (varint), poi per ogni blocco `offset dall'inizio del messaggio (varint)` + `numero di valori radice (varint)`.

**Trailer:** 8 byte fissi alla fine del messaggio = offset dell'indice (u64 little-endian). Il lettore che vuole l'accesso casuale legge gli ultimi 8 byte, poi l'indice, poi la legenda globale, poi salta al blocco.

---

## 9. Esempio

Dati:
```
[ {id: 1, nome: "Mario", stato: "attivo"},
  {id: 2, nome: "Luca",  stato: "attivo"} ]
```

Legenda globale:
- chiavi: `#0 "id"`, `#1 "nome"`, `#2 "stato"` → 15 byte
- forme: `F0 = {#0, #1, #2}` → 5 byte
- valori: `V0 "attivo"` → 8 byte
- token: nessuno → 1 byte

Corpo:
```
0x72              list di 2
  0x90            oggetto, forma F0
    0x11          id = 1
    0x45 "Mario"  string da 5
    0xA0          riferimento V0
  0x90
    0x12
    0x44 "Luca"
    0xA0
```
Corpo = 18 byte. Totale con header e blocco ≈ 57 byte, contro 82 del JSON compatto. Il vantaggio cresce con il numero di record, perché la legenda si paga una volta sola.

---

## 10. Regola di convenienza (encoder, non normativa)

Una voce entra nella legenda solo se:

```
occorrenze × (costo_letterale − costo_riferimento) > costo_voce_in_legenda
```

Una voce entra nella legenda globale se è usata in più blocchi, altrimenti nella Δlegenda del blocco.

---

## 11. Accelerazione hardware (encoder, non normativa)

Base garantita: **SSE2** (x86-64) e **NEON** (ARMv8).
- Hash dei frammenti: `CRC32C` (SSE4.2 / ARMv8 CRC) oppure moltiplicazione 64×64.
- Tabelle di conteggio: Swiss Table dimensionata su L1/L2.
- Confronto ed estensione delle corrispondenze: `PCMPEQB`+`PMOVMSKB` / `CMEQ`+`SHRN`, poi `TZCNT` / `RBIT`+`CLZ`.
- Facoltativi, scelti a runtime: AVX2, AVX-512 (`VPCONFLICT`), SVE2 (`MATCH`, `HISTCNT`).

---

## 12. Conformità

- **Vettori:** in `conformance/` (formato e regole in `conformance/README.md`), generati dal core Rust con `cargo run --release --example conformance`. `conformance/all.sh` li esegue su Rust, Python, Node, WebAssembly e C.
- **Decoder:** suite di file di riferimento `byte → dati attesi`, compresi i messaggi da rifiutare. Oggi i messaggi da rifiutare sono troncamenti e byte alterati; mancano ancora casi mirati per bit riservati, indici fuori legenda, UTF-8 non valido e CRC errato.
- **Encoder:** verificato sul round-trip, `dati → byte → dati` identici. Per un'altra implementazione i byte prodotti non sono vincolanti: l'encoder è libero di ottimizzare. I binding di riferimento verificano comunque i byte identici dove i valori si rappresentano senza perdita.
- **Codifica canonica:** rimandata alla v1.

---

## 13. Decisioni rimandate

| Tema | Destinazione | Nota |
|---|---|---|
| Codifica canonica | v1 | richiede di normare l'intero algoritmo dell'encoder |
| Algoritmo di scelta dei token | encoder, non normativo | prototipo: confini naturali + prefisso comune tra stringhe ordinate; BPE appreso come opzione futura |
