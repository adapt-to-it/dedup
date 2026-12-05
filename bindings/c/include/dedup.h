/*
 * deDUP — interfaccia C (SPEC.md).
 *
 * Scrittura a eventi: si apre un dd_writer, si emettono valori, liste e mappe
 * annidate; ogni valore completo al livello più esterno è una radice.
 * Lettura a eventi: dd_reader restituisce un evento alla volta, nello stesso ordine.
 *
 * Convenzioni:
 * - le funzioni int restituiscono DD_OK (0) o un codice DD_ERR_* negativo;
 * - stringhe e chiavi sono UTF-8 con lunghezza esplicita, senza terminatore;
 * - i puntatori in dd_event restano validi fino a dd_reader_free;
 * - il buffer di dd_writer_finish si libera con dd_buf_free;
 * - nessuna funzione lascia propagare un panic: diventa DD_ERR_INTERNAL.
 */
#ifndef DEDUP_H
#define DEDUP_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

enum {
    DD_OK = 0,
    DD_ERR_ARG = -1,      /* puntatore nullo o argomento non valido */
    DD_ERR_STATE = -2,    /* evento fuori posto: valore in mappa senza chiave, fine sbagliata, contenitori aperti */
    DD_ERR_UTF8 = -3,     /* stringa o chiave non UTF-8 */
    DD_ERR_DECODE = -4,   /* messaggio non valido */
    DD_ERR_INTERNAL = -5  /* errore interno (panic intercettato) */
};

/* Testo statico che descrive un codice. Mai NULL. */
const char *dd_error_message(int code);

/* ---- Scrittura ---- */

typedef struct dd_writer dd_writer;

dd_writer *dd_writer_new(void);
void dd_writer_free(dd_writer *w); /* accetta NULL */

int dd_null(dd_writer *w);
int dd_bool(dd_writer *w, int value);                 /* 0 = false, altro = true */
int dd_int(dd_writer *w, int64_t value);
int dd_float(dd_writer *w, double value);
int dd_str(dd_writer *w, const char *s, size_t len);
int dd_bytes(dd_writer *w, const uint8_t *data, size_t len);
int dd_timestamp(dd_writer *w, int64_t micros);       /* microsecondi UTC dall'epoch */
int dd_timestamp_tz(dd_writer *w, int64_t micros, int32_t offset_min);
int dd_day(dd_writer *w, int32_t days);               /* giorni dal 1970-01-01 */
int dd_time(dd_writer *w, uint64_t micros);           /* microsecondi dalla mezzanotte */
/* Decimale mantissa · 10^-scale; mantissa i128 in complemento a due: (hi << 64) | lo. */
int dd_decimal(dd_writer *w, int64_t hi, uint64_t lo, uint32_t scale);

int dd_list_begin(dd_writer *w);
int dd_list_end(dd_writer *w);
int dd_map_begin(dd_writer *w);
int dd_key(dd_writer *w, const char *k, size_t len);  /* obbligatoria prima di ogni valore in mappa */
int dd_map_end(dd_writer *w);

/*
 * Codifica le radici emesse finora. level4 != 0 attiva il livello 4.
 * In caso di successo *out e *out_len descrivono un buffer da liberare con dd_buf_free,
 * e il writer torna vuoto, riutilizzabile. Con contenitori aperti o chiave pendente:
 * DD_ERR_STATE e nessun buffer.
 */
int dd_writer_finish(dd_writer *w, int level4, uint8_t **out, size_t *out_len);
void dd_buf_free(uint8_t *buf, size_t len); /* accetta NULL */

/* ---- Lettura ---- */

typedef enum {
    DD_EV_NULL = 1,
    DD_EV_BOOL,          /* i: 0 o 1 */
    DD_EV_INT,           /* i */
    DD_EV_FLOAT,         /* f */
    DD_EV_STR,           /* data, len */
    DD_EV_BYTES,         /* data, len */
    DD_EV_LIST_BEGIN,    /* len: numero di elementi */
    DD_EV_LIST_END,
    DD_EV_MAP_BEGIN,     /* len: numero di coppie */
    DD_EV_KEY,           /* data, len */
    DD_EV_MAP_END,
    DD_EV_TIMESTAMP,     /* i: microsecondi UTC */
    DD_EV_TIMESTAMP_TZ,  /* i: microsecondi UTC, n: offset in minuti */
    DD_EV_DAY,           /* i: giorni */
    DD_EV_TIME,          /* i: microsecondi dalla mezzanotte */
    DD_EV_DECIMAL        /* i: hi, u: lo, n: scale */
} dd_event_type;

typedef struct {
    dd_event_type type;
    int64_t i;
    uint64_t u;
    double f;
    int32_t n;
    const uint8_t *data;
    size_t len;
} dd_event;

typedef struct dd_reader dd_reader;

/* Decodifica tutto il messaggio; i byte di ingresso non servono più dopo la chiamata. */
int dd_reader_new(const uint8_t *data, size_t len, dd_reader **out);
void dd_reader_free(dd_reader *r); /* accetta NULL */

/* Prossimo evento: 1 = *ev riempito, 0 = fine delle radici, < 0 = errore. */
int dd_next(dd_reader *r, dd_event *ev);

#ifdef __cplusplus
}
#endif

#endif /* DEDUP_H */
