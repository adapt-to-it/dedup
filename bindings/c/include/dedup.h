/*
 * deDUP — C interface (SPEC.md).
 *
 * Event-based writing: open a dd_writer and emit values, lists and nested
 * maps; every complete value at the outermost level is a root.
 * Event-based reading: dd_reader returns one event at a time, in the same order.
 *
 * Conventions:
 * - int functions return DD_OK (0) or a negative DD_ERR_* code;
 * - strings and keys are UTF-8 with an explicit length, no terminator;
 * - pointers in dd_event stay valid until dd_reader_free;
 * - the buffer from dd_writer_finish is freed with dd_buf_free;
 * - no function lets a panic propagate: it becomes DD_ERR_INTERNAL.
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
    DD_ERR_ARG = -1,      /* null pointer or invalid argument */
    DD_ERR_STATE = -2,    /* event out of place: map value without a key, wrong end, open containers */
    DD_ERR_UTF8 = -3,     /* string or key is not UTF-8 */
    DD_ERR_DECODE = -4,   /* invalid message */
    DD_ERR_INTERNAL = -5, /* internal error (panic caught) */
    DD_ERR_LIMIT = -6,    /* the decoded data would exceed max_bytes (dd_reader_new_limit) */
    DD_ERR_JSON = -7,     /* invalid JSON (dd_encode_json) */
    DD_ERR_DEPTH = -8     /* a value inside more than 512 containers: no decoder would accept it */
};

/* Static text describing a code. Never NULL. */
const char *dd_error_message(int code);

/* ---- Writing ---- */

typedef struct dd_writer dd_writer;

dd_writer *dd_writer_new(void);
void dd_writer_free(dd_writer *w); /* accepts NULL */

int dd_null(dd_writer *w);
int dd_bool(dd_writer *w, int value);                 /* 0 = false, anything else = true */
int dd_int(dd_writer *w, int64_t value);
int dd_float(dd_writer *w, double value);
int dd_str(dd_writer *w, const char *s, size_t len);
int dd_bytes(dd_writer *w, const uint8_t *data, size_t len);
int dd_timestamp(dd_writer *w, int64_t micros);       /* UTC microseconds since the epoch */
int dd_timestamp_tz(dd_writer *w, int64_t micros, int32_t offset_min);
int dd_day(dd_writer *w, int32_t days);               /* days since 1970-01-01 */
int dd_time(dd_writer *w, uint64_t micros);           /* microseconds since midnight */
/* Decimal mantissa · 10^-scale; the i128 mantissa in two's complement: (hi << 64) | lo. */
int dd_decimal(dd_writer *w, int64_t hi, uint64_t lo, uint32_t scale);

/* A value, container or not, inside more than 512 open containers is refused with DD_ERR_DEPTH
   and the writer is unchanged: the decoder accepts no deeper nesting. */
int dd_list_begin(dd_writer *w);
int dd_list_end(dd_writer *w);
int dd_map_begin(dd_writer *w);
int dd_key(dd_writer *w, const char *k, size_t len);  /* required before every value in a map */
int dd_map_end(dd_writer *w);

/*
 * Encode the roots emitted so far. level4 != 0 enables level 4; level4 >= 2 adds optimal
 * LZ parsing (smaller output, much slower to write).
 * On success *out and *out_len describe a buffer to free with dd_buf_free,
 * and the writer is left empty, ready for reuse. With open containers or a pending key:
 * DD_ERR_STATE and no buffer.
 */
int dd_writer_finish(dd_writer *w, int level4, uint8_t **out, size_t *out_len);
void dd_buf_free(uint8_t *buf, size_t len); /* accepts NULL */

/*
 * Encode one JSON document (UTF-8, explicit length) as a single root, in one call: for callers
 * where every event costs a foreign call. Integers that fit an int64_t become ints, the other
 * numbers floats; strings stay strings; objects keep their key order. level4, *out and *out_len
 * as in dd_writer_finish. Invalid JSON, or nesting deeper than 128 levels: DD_ERR_JSON and no buffer.
 */
int dd_encode_json(const char *json, size_t len, int level4, uint8_t **out, size_t *out_len);

/* ---- Reading ---- */

typedef enum {
    DD_EV_NULL = 1,
    DD_EV_BOOL,          /* i: 0 or 1 */
    DD_EV_INT,           /* i */
    DD_EV_FLOAT,         /* f */
    DD_EV_STR,           /* data, len */
    DD_EV_BYTES,         /* data, len */
    DD_EV_LIST_BEGIN,    /* len: number of elements */
    DD_EV_LIST_END,
    DD_EV_MAP_BEGIN,     /* len: number of pairs */
    DD_EV_KEY,           /* data, len */
    DD_EV_MAP_END,
    DD_EV_TIMESTAMP,     /* i: UTC microseconds */
    DD_EV_TIMESTAMP_TZ,  /* i: UTC microseconds, n: offset in minutes */
    DD_EV_DAY,           /* i: days */
    DD_EV_TIME,          /* i: microseconds since midnight */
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

/* Decode the whole message; the input bytes are no longer needed after the call. */
int dd_reader_new(const uint8_t *data, size_t len, dd_reader **out);
/* Like dd_reader_new, for untrusted input: a few bytes of a compressed message can expand to
   gigabytes. Fails with DD_ERR_LIMIT before the decoded values would take more than about
   max_bytes of memory; the reader adds only a small stack for the open containers. */
int dd_reader_new_limit(const uint8_t *data, size_t len, uint64_t max_bytes, dd_reader **out);
void dd_reader_free(dd_reader *r); /* accepts NULL */

/* Next event: 1 = *ev filled, 0 = end of roots, < 0 = error. */
int dd_next(dd_reader *r, dd_event *ev);

#ifdef __cplusplus
}
#endif

#endif /* DEDUP_H */
