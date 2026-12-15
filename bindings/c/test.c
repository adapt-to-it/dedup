/* C interface test: event-based writing, reading back, JSON input, errors, corrupt input. */
#include <assert.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "dedup.h"

#define OK(x) assert((x) == DD_OK)
#define S(w, lit) dd_str((w), (lit), strlen(lit))
#define K(w, lit) dd_key((w), (lit), strlen(lit))

static void next(dd_reader *r, dd_event *ev, dd_event_type t) {
    int rc = dd_next(r, ev);
    if (rc != 1 || ev->type != t) {
        fprintf(stderr, "expected event %d, got rc=%d type=%d\n", t, rc, rc == 1 ? ev->type : 0);
        abort();
    }
}

static void next_text(dd_reader *r, dd_event_type t, const char *lit) {
    dd_event ev;
    next(r, &ev, t);
    assert(ev.len == strlen(lit) && memcmp(ev.data, lit, ev.len) == 0);
}

/* {"name":"Ada è","n":-7,"x":1.5,"ok":true,"z":null,"b":<00 ff>,"l":[1,[2]],"t":...,"dec":-1/1000} */
static void write_sample(dd_writer *w) {
    static const uint8_t raw[] = {0x00, 0xff};
    OK(dd_map_begin(w));
    OK(K(w, "name")); OK(S(w, "Ada è"));
    OK(K(w, "n")); OK(dd_int(w, -7));
    OK(K(w, "x")); OK(dd_float(w, 1.5));
    OK(K(w, "ok")); OK(dd_bool(w, 1));
    OK(K(w, "z")); OK(dd_null(w));
    OK(K(w, "b")); OK(dd_bytes(w, raw, 2));
    OK(K(w, "l")); OK(dd_list_begin(w)); OK(dd_int(w, 1)); OK(dd_list_begin(w)); OK(dd_int(w, 2));
    OK(dd_list_end(w)); OK(dd_list_end(w));
    OK(K(w, "ts")); OK(dd_timestamp(w, 1764930600123456LL));
    OK(K(w, "tz")); OK(dd_timestamp_tz(w, 1764930600000000LL, 90));
    OK(K(w, "d")); OK(dd_day(w, 20427));
    OK(K(w, "h")); OK(dd_time(w, 37801000005ULL));
    OK(K(w, "dec")); OK(dd_decimal(w, -1, UINT64_MAX, 3)); /* mantissa -1 */
    OK(K(w, "big")); OK(dd_int(w, INT64_MIN));
    OK(dd_map_end(w));
}

static void read_sample(dd_reader *r) {
    dd_event ev;
    next(r, &ev, DD_EV_MAP_BEGIN); assert(ev.len == 13);
    next_text(r, DD_EV_KEY, "name"); next_text(r, DD_EV_STR, "Ada è");
    next_text(r, DD_EV_KEY, "n"); next(r, &ev, DD_EV_INT); assert(ev.i == -7);
    next_text(r, DD_EV_KEY, "x"); next(r, &ev, DD_EV_FLOAT); assert(ev.f == 1.5);
    next_text(r, DD_EV_KEY, "ok"); next(r, &ev, DD_EV_BOOL); assert(ev.i == 1);
    next_text(r, DD_EV_KEY, "z"); next(r, &ev, DD_EV_NULL);
    next_text(r, DD_EV_KEY, "b"); next(r, &ev, DD_EV_BYTES);
    assert(ev.len == 2 && ev.data[0] == 0x00 && ev.data[1] == 0xff);
    next_text(r, DD_EV_KEY, "l");
    next(r, &ev, DD_EV_LIST_BEGIN); assert(ev.len == 2);
    next(r, &ev, DD_EV_INT); assert(ev.i == 1);
    next(r, &ev, DD_EV_LIST_BEGIN); assert(ev.len == 1);
    next(r, &ev, DD_EV_INT); assert(ev.i == 2);
    next(r, &ev, DD_EV_LIST_END); next(r, &ev, DD_EV_LIST_END);
    next_text(r, DD_EV_KEY, "ts"); next(r, &ev, DD_EV_TIMESTAMP); assert(ev.i == 1764930600123456LL);
    next_text(r, DD_EV_KEY, "tz"); next(r, &ev, DD_EV_TIMESTAMP_TZ);
    assert(ev.i == 1764930600000000LL && ev.n == 90);
    next_text(r, DD_EV_KEY, "d"); next(r, &ev, DD_EV_DAY); assert(ev.i == 20427);
    next_text(r, DD_EV_KEY, "h"); next(r, &ev, DD_EV_TIME); assert(ev.i == 37801000005LL);
    next_text(r, DD_EV_KEY, "dec"); next(r, &ev, DD_EV_DECIMAL);
    assert(ev.i == -1 && ev.u == UINT64_MAX && ev.n == 3);
    next_text(r, DD_EV_KEY, "big"); next(r, &ev, DD_EV_INT); assert(ev.i == INT64_MIN);
    next(r, &ev, DD_EV_MAP_END);
}

static void roundtrip(int level4) {
    dd_writer *w = dd_writer_new();
    assert(w);
    write_sample(w);
    OK(dd_int(w, 42));          /* second root */
    OK(S(w, "third"));          /* third root */
    uint8_t *buf = NULL;
    size_t len = 0;
    OK(dd_writer_finish(w, level4, &buf, &len));
    assert(buf && len > 4 && memcmp(buf, "DDUP", 4) == 0);

    /* The writer is left empty and reusable. */
    OK(dd_null(w));
    uint8_t *buf2 = NULL;
    size_t len2 = 0;
    OK(dd_writer_finish(w, level4, &buf2, &len2));
    dd_buf_free(buf2, len2);
    dd_writer_free(w);

    dd_reader *r = NULL;
    OK(dd_reader_new(buf, len, &r));
    dd_buf_free(buf, len); /* the input bytes are no longer needed */
    read_sample(r);
    dd_event ev;
    next(r, &ev, DD_EV_INT); assert(ev.i == 42);
    next_text(r, DD_EV_STR, "third");
    assert(dd_next(r, &ev) == 0);
    assert(dd_next(r, &ev) == 0); /* stays at the end */
    dd_reader_free(r);
}

static void float_specials(void) {
    dd_writer *w = dd_writer_new();
    OK(dd_list_begin(w)); OK(dd_float(w, NAN)); OK(dd_float(w, -0.0)); OK(dd_float(w, INFINITY));
    OK(dd_list_end(w));
    uint8_t *buf; size_t len;
    OK(dd_writer_finish(w, 1, &buf, &len));
    dd_writer_free(w);
    dd_reader *r;
    OK(dd_reader_new(buf, len, &r));
    dd_buf_free(buf, len);
    dd_event ev;
    next(r, &ev, DD_EV_LIST_BEGIN);
    next(r, &ev, DD_EV_FLOAT); assert(isnan(ev.f));
    next(r, &ev, DD_EV_FLOAT); assert(ev.f == 0.0 && signbit(ev.f));
    next(r, &ev, DD_EV_FLOAT); assert(isinf(ev.f) && ev.f > 0);
    next(r, &ev, DD_EV_LIST_END);
    dd_reader_free(r);
}

static void errors(void) {
    uint8_t *buf = NULL; size_t len = 0;
    dd_writer *w = dd_writer_new();
    assert(dd_list_end(w) == DD_ERR_STATE);              /* end without a begin */
    OK(dd_map_begin(w));
    assert(dd_int(w, 1) == DD_ERR_STATE);                /* value without a key */
    assert(dd_list_end(w) == DD_ERR_STATE);              /* end of the wrong kind */
    OK(K(w, "a"));
    assert(K(w, "b") == DD_ERR_STATE);                   /* two keys in a row */
    assert(dd_map_end(w) == DD_ERR_STATE);               /* pending key */
    assert(dd_writer_finish(w, 1, &buf, &len) == DD_ERR_STATE && buf == NULL);
    OK(dd_int(w, 1));
    assert(dd_key(w, "\xff", 1) == DD_ERR_UTF8);
    assert(dd_str(w, "x", 1) == DD_ERR_STATE);
    OK(dd_map_end(w));
    assert(dd_key(w, "k", 1) == DD_ERR_STATE);           /* key outside a map */
    assert(dd_str(w, "\xc3", 1) == DD_ERR_UTF8);
    assert(dd_str(w, NULL, 3) == DD_ERR_ARG);
    OK(dd_str(w, NULL, 0));                               /* empty string */
    OK(dd_writer_finish(w, 0, &buf, &len));
    dd_buf_free(buf, len);
    dd_writer_free(w);

    assert(dd_int(NULL, 1) == DD_ERR_ARG);
    assert(dd_writer_finish(NULL, 1, &buf, &len) == DD_ERR_ARG);
    dd_writer_free(NULL);
    dd_buf_free(NULL, 0);
    dd_reader_free(NULL);

    dd_reader *r = (dd_reader *)1;
    const uint8_t junk[] = {1, 2, 3};
    assert(dd_reader_new(junk, 3, &r) == DD_ERR_DECODE && r == NULL);
    assert(dd_reader_new(NULL, 3, &r) == DD_ERR_ARG);
    assert(dd_next(NULL, NULL) == DD_ERR_ARG);
    assert(dd_error_message(DD_ERR_STATE) != NULL && dd_error_message(12345) != NULL);
}

/* Memory budget for untrusted input: these 12 bytes are 52 million nulls (about 1.7 GB). */
static void limit(void) {
    const uint8_t bomb[] = {0x44, 0x44, 0x55, 0x50, 0x01, 0x80, 0xae, 0xcc, 0xfe, 0x18, 0x02, 0x00};
    dd_reader *r = (dd_reader *)1;
    assert(dd_reader_new_limit(bomb, sizeof bomb, 1 << 20, &r) == DD_ERR_LIMIT && r == NULL);
    assert(dd_error_message(DD_ERR_LIMIT) != NULL);
    dd_writer *w = dd_writer_new();
    write_sample(w);
    uint8_t *buf; size_t len;
    OK(dd_writer_finish(w, 1, &buf, &len));
    dd_writer_free(w);
    OK(dd_reader_new_limit(buf, len, 1 << 20, &r));
    dd_reader_free(r);
    assert(dd_reader_new_limit(buf, len, 0, &r) == DD_ERR_LIMIT && r == NULL);
    dd_buf_free(buf, len);
}

/* dd_encode_json writes the same message as the equivalent events. */
static void json(void) {
    const char *doc = "{\"z\":[1,2.5,\"x \\u00e8\",null,true],\"a\":{\"c\":-3},"
                      "\"n\":[18446744073709551615,9223372036854775807]}";
    for (int level4 = 0; level4 <= 1; level4++) {
        dd_writer *w = dd_writer_new();
        OK(dd_map_begin(w));
        OK(K(w, "z")); OK(dd_list_begin(w));
        OK(dd_int(w, 1)); OK(dd_float(w, 2.5)); OK(S(w, "x \xc3\xa8")); OK(dd_null(w)); OK(dd_bool(w, 1));
        OK(dd_list_end(w));
        OK(K(w, "a")); OK(dd_map_begin(w)); OK(K(w, "c")); OK(dd_int(w, -3)); OK(dd_map_end(w));
        OK(K(w, "n")); OK(dd_list_begin(w));
        OK(dd_float(w, 18446744073709551616.0)); OK(dd_int(w, INT64_MAX));   /* over int64_t: float */
        OK(dd_list_end(w));
        OK(dd_map_end(w));
        uint8_t *want, *got; size_t want_len, got_len;
        OK(dd_writer_finish(w, level4, &want, &want_len));
        dd_writer_free(w);
        OK(dd_encode_json(doc, strlen(doc), level4, &got, &got_len));
        assert(got_len == want_len && memcmp(got, want, got_len) == 0);
        dd_buf_free(want, want_len);
        dd_buf_free(got, got_len);
    }

    char deep[400];
    memset(deep, '[', 200); memset(deep + 200, ']', 200);
    const char *bad[] = {"", "{\"a\":", "1 2", "\"\xff\"", "{\"a\":1e999}", "nul"};
    uint8_t *buf = (uint8_t *)1; size_t len = 1;
    for (size_t i = 0; i < sizeof bad / sizeof *bad; i++) {
        assert(dd_encode_json(bad[i], strlen(bad[i]), 1, &buf, &len) == DD_ERR_JSON && buf == NULL && len == 0);
    }
    assert(dd_encode_json(deep, sizeof deep, 1, &buf, &len) == DD_ERR_JSON && buf == NULL);
    assert(dd_encode_json(NULL, 3, 1, &buf, &len) == DD_ERR_ARG);
    assert(dd_encode_json("1", 1, 1, NULL, &len) == DD_ERR_ARG);
    assert(dd_encode_json("1", 1, 1, &buf, NULL) == DD_ERR_ARG);
    assert(dd_error_message(DD_ERR_JSON) != NULL);
}

/* Roots are at depth 0; a value at depth 512 is written and read back, one deeper is refused
   at once (the decoder would reject it) and the writer stays usable. */
static void depth(void) {
    dd_writer *w = dd_writer_new();
    uint8_t *buf; size_t len;
    for (int scalar = 0; scalar < 2; scalar++) {
        int lists = scalar ? 512 : 513; /* innermost: a null at depth 512, or an empty list there */
        for (int i = 0; i < lists; i++) OK(dd_list_begin(w));
        if (scalar) {
            OK(dd_null(w));
        } else {
            assert(dd_list_begin(w) == DD_ERR_DEPTH);
            assert(dd_map_begin(w) == DD_ERR_DEPTH);
            assert(dd_int(w, 1) == DD_ERR_DEPTH);
        }
        for (int i = 0; i < lists; i++) OK(dd_list_end(w));
        OK(dd_writer_finish(w, 1, &buf, &len));
        dd_reader *r;
        OK(dd_reader_new(buf, len, &r));
        dd_event ev;
        int n = 0;
        while (dd_next(r, &ev) == 1) n++;
        assert(n == 2 * lists + scalar);
        dd_reader_free(r);
        dd_buf_free(buf, len);
    }
    dd_writer_free(w);
    assert(strcmp(dd_error_message(DD_ERR_DEPTH), "nesting deeper than 512 levels") == 0);
}

static void corrupted(void) {
    dd_writer *w = dd_writer_new();
    write_sample(w);
    uint8_t *buf; size_t len;
    OK(dd_writer_finish(w, 1, &buf, &len));
    dd_writer_free(w);
    for (size_t i = 0; i < len; i++) {
        for (int mask = 1; mask < 256; mask <<= 3) {
            buf[i] ^= (uint8_t)mask;
            dd_reader *r = NULL;
            if (dd_reader_new(buf, len, &r) == DD_OK) {
                dd_event ev;
                while (dd_next(r, &ev) == 1) {}
                dd_reader_free(r);
            }
            buf[i] ^= (uint8_t)mask;
        }
    }
    for (size_t cut = 0; cut < len; cut++) {
        dd_reader *r = NULL;
        if (dd_reader_new(buf, cut, &r) == DD_OK) dd_reader_free(r);
    }
    dd_buf_free(buf, len);
}

int main(void) {
    roundtrip(2);   /* level 4 with optimal parsing */
    roundtrip(1);
    roundtrip(0);
    float_specials();
    errors();
    limit();
    json();
    depth();
    corrupted();
    puts("c: ok");
    return 0;
}
