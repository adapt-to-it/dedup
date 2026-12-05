/* Conformità dell'interfaccia C: vettori di conformance/vectors.txt (forma piatta). */
#include <ctype.h>
#include <errno.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "dedup.h"

_Static_assert(sizeof(double) == sizeof(uint64_t), "double a 64 bit");

typedef struct {
    dd_event_type type;
    int64_t i;      /* bool, int, timestamp, day, time, decimal hi */
    uint64_t u;     /* decimal lo */
    uint64_t bits;  /* float, confronto bit per bit */
    int32_t n;      /* offset tz in minuti, scala decimale */
    uint8_t *data;  /* str, bytes, key */
    size_t len;
} expect_t;

typedef struct {
    uint8_t *bytes;
    size_t len;
    int encodable;  /* flag 1 1 1 x 0 0 0 0 */
    int level4;     /* flag x */
    size_t line;
} enc_t;

typedef struct {
    char *name;
    size_t line;
    expect_t *evs;
    size_t nevs, capevs;
    enc_t *encs;
    size_t nencs, capencs;
} case_t;

typedef struct {
    char *name;
    size_t line;
    uint8_t *bytes;
    size_t len;
} invalid_t;

typedef struct {
    case_t *cases;
    size_t ncases, capcases;
    invalid_t *invalids;
    size_t ninvalid, capinvalid;
} suite_t;

static void oom(void) {
    fputs("memoria esaurita\n", stderr);
    exit(1);
}

static void *xmalloc(size_t n) {
    void *p = malloc(n);
    if (!p) oom();
    return p;
}

static void *xgrow(void *p, size_t *cap, size_t elem) {
    size_t n = *cap ? *cap * 2 : 16;
    void *q = realloc(p, n * elem);
    if (!q) oom();
    *cap = n;
    return q;
}

static char *copy_str(const char *s) {
    size_t n = strlen(s);
    char *p = xmalloc(n + 1);
    memcpy(p, s, n + 1);
    return p;
}

/* Legge una riga di qualunque lunghezza, senza il fine riga. Restituisce 1, 0 a fine file, -1 se errore. */
static int read_line(FILE *f, char **buf, size_t *cap) {
    if (!*buf) {
        *cap = 1 << 16;
        *buf = xmalloc(*cap);
    }
    size_t n = 0;
    for (;;) {
        if (!fgets(*buf + n, (int)(*cap - n), f)) {
            if (ferror(f)) return -1;
            break;
        }
        n += strlen(*buf + n);
        if (n > 0 && (*buf)[n - 1] == '\n') break;
        if (*cap - n < 2) {
            char *p = realloc(*buf, *cap * 2);
            if (!p) oom();
            *buf = p;
            *cap *= 2;
        }
    }
    if (n == 0) return 0;
    while (n > 0 && ((*buf)[n - 1] == '\n' || (*buf)[n - 1] == '\r')) (*buf)[--n] = '\0';
    return 1;
}

/* Divide la riga in token separati da spazi. Restituisce il numero di token, -1 se troppi. */
static int tokens(char *s, char **tok, int max) {
    int n = 0;
    for (;;) {
        while (*s == ' ' || *s == '\t') s++;
        if (*s == '\0') return n;
        if (n == max) return -1;
        tok[n++] = s;
        while (*s != '\0' && *s != ' ' && *s != '\t') s++;
        if (*s != '\0') *s++ = '\0';
    }
}

static int parse_i64(const char *s, int64_t *out) {
    char *end = NULL;
    errno = 0;
    long long v = strtoll(s, &end, 10);
    if (errno || end == s || *end != '\0') return 0;
    *out = (int64_t)v;
    return 1;
}

static int parse_u64(const char *s, uint64_t *out, int base) {
    char *end = NULL;
    if (!isxdigit((unsigned char)s[0])) return 0;
    errno = 0;
    unsigned long long v = strtoull(s, &end, base);
    if (errno || end == s || *end != '\0') return 0;
    *out = (uint64_t)v;
    return 1;
}

static int fits_i32(int64_t v) {
    return v >= INT32_MIN && v <= INT32_MAX;
}

static int hex_val(char c) {
    if (c >= '0' && c <= '9') return c - '0';
    if (c >= 'a' && c <= 'f') return c - 'a' + 10;
    if (c >= 'A' && c <= 'F') return c - 'A' + 10;
    return -1;
}

/* Esadecimale in byte. "-" indica una sequenza vuota. Il risultato non è mai NULL. */
static int hex_bytes(const char *s, uint8_t **out, size_t *len) {
    size_t n = strcmp(s, "-") == 0 ? 0 : strlen(s);
    if (n % 2) return 0;
    uint8_t *b = xmalloc(n / 2 + 1);
    for (size_t k = 0; k < n / 2; k++) {
        int hi = hex_val(s[2 * k]);
        int lo = hex_val(s[2 * k + 1]);
        if (hi < 0 || lo < 0) {
            free(b);
            return 0;
        }
        b[k] = (uint8_t)(hi * 16 + lo);
    }
    *out = b;
    *len = n / 2;
    return 1;
}

static int parse_event(char **tok, int nt, expect_t *e) {
    const char *k = tok[0];
    int64_t v = 0;
    memset(e, 0, sizeof *e);
    if (nt == 1) {
        if (!strcmp(k, "null")) e->type = DD_EV_NULL;
        else if (!strcmp(k, "list_begin")) e->type = DD_EV_LIST_BEGIN;
        else if (!strcmp(k, "list_end")) e->type = DD_EV_LIST_END;
        else if (!strcmp(k, "map_begin")) e->type = DD_EV_MAP_BEGIN;
        else if (!strcmp(k, "map_end")) e->type = DD_EV_MAP_END;
        else return 0;
        return 1;
    }
    if (nt == 2) {
        if (!strcmp(k, "bool")) {
            if (!parse_i64(tok[1], &v) || (v != 0 && v != 1)) return 0;
            e->type = DD_EV_BOOL;
            e->i = v;
        } else if (!strcmp(k, "int")) {
            if (!parse_i64(tok[1], &e->i)) return 0;
            e->type = DD_EV_INT;
        } else if (!strcmp(k, "float")) {
            if (strlen(tok[1]) != 16 || !parse_u64(tok[1], &e->bits, 16)) return 0;
            e->type = DD_EV_FLOAT;
        } else if (!strcmp(k, "str")) {
            if (!hex_bytes(tok[1], &e->data, &e->len)) return 0;
            e->type = DD_EV_STR;
        } else if (!strcmp(k, "bytes")) {
            if (!hex_bytes(tok[1], &e->data, &e->len)) return 0;
            e->type = DD_EV_BYTES;
        } else if (!strcmp(k, "key")) {
            if (!hex_bytes(tok[1], &e->data, &e->len)) return 0;
            e->type = DD_EV_KEY;
        } else if (!strcmp(k, "ts")) {
            if (!parse_i64(tok[1], &e->i)) return 0;
            e->type = DD_EV_TIMESTAMP;
        } else if (!strcmp(k, "day")) {
            if (!parse_i64(tok[1], &e->i) || !fits_i32(e->i)) return 0;
            e->type = DD_EV_DAY;
        } else if (!strcmp(k, "time")) {
            if (!parse_i64(tok[1], &e->i)) return 0;
            e->type = DD_EV_TIME;
        } else {
            return 0;
        }
        return 1;
    }
    if (nt == 3 && !strcmp(k, "tstz")) {
        if (!parse_i64(tok[1], &e->i) || !parse_i64(tok[2], &v) || !fits_i32(v)) return 0;
        e->n = (int32_t)v;
        e->type = DD_EV_TIMESTAMP_TZ;
        return 1;
    }
    if (nt == 4 && !strcmp(k, "dec")) {
        if (!parse_i64(tok[1], &e->i) || !parse_u64(tok[2], &e->u, 10) ||
            !parse_i64(tok[3], &v) || !fits_i32(v))
            return 0;
        e->n = (int32_t)v;
        e->type = DD_EV_DECIMAL;
        return 1;
    }
    return 0;
}

static expect_t *push_ev(case_t *c) {
    if (c->nevs == c->capevs) c->evs = xgrow(c->evs, &c->capevs, sizeof *c->evs);
    return &c->evs[c->nevs++];
}

/* enc <8 flag> <hex>: si registra la riga; codificabile solo con flag 1 1 1 x 0 0 0 0. */
static int parse_enc(char **tok, int nt, case_t *c, size_t line) {
    int64_t fl[8];
    uint8_t *bytes = NULL;
    size_t len = 0;
    if (nt != 10) return 0;
    for (int k = 0; k < 8; k++) {
        if (!parse_i64(tok[k + 1], &fl[k])) return 0;
    }
    if (!hex_bytes(tok[9], &bytes, &len)) return 0;
    if (c->nencs == c->capencs) c->encs = xgrow(c->encs, &c->capencs, sizeof *c->encs);
    enc_t *en = &c->encs[c->nencs++];
    en->bytes = bytes;
    en->len = len;
    en->line = line;
    en->encodable = fl[0] == 1 && fl[1] == 1 && fl[2] == 1 && (fl[3] == 0 || fl[3] == 1) &&
                    fl[4] == 0 && fl[5] == 0 && fl[6] == 0 && fl[7] == 0;
    en->level4 = (int)fl[3];
    return 1;
}

static int load(FILE *f, suite_t *s, const char *path) {
    char *buf = NULL, *tok[12];
    size_t cap = 0, line = 0;
    case_t *cur = NULL;
    int err = 0;
    for (;;) {
        int got = read_line(f, &buf, &cap);
        if (got < 0) {
            fprintf(stderr, "%s: errore di lettura\n", path);
            err = 1;
            break;
        }
        if (got == 0) break;
        line++;
        int nt = tokens(buf, tok, 12);
        if (nt == 0) continue;
        int ok = 1;
        if (nt < 0) {
            ok = 0;
        } else if (!strcmp(tok[0], "case") && nt == 2 && !cur) {
            if (s->ncases == s->capcases) s->cases = xgrow(s->cases, &s->capcases, sizeof *s->cases);
            cur = &s->cases[s->ncases++];
            memset(cur, 0, sizeof *cur);
            cur->name = copy_str(tok[1]);
            cur->line = line;
        } else if (!strcmp(tok[0], "end") && nt == 1 && cur) {
            cur = NULL;
        } else if (!strcmp(tok[0], "enc") && cur) {
            ok = parse_enc(tok, nt, cur, line);
        } else if (!strcmp(tok[0], "invalid") && nt == 3 && !cur) {
            if (s->ninvalid == s->capinvalid) s->invalids = xgrow(s->invalids, &s->capinvalid, sizeof *s->invalids);
            invalid_t *v = &s->invalids[s->ninvalid++];
            memset(v, 0, sizeof *v);
            v->name = copy_str(tok[1]);
            v->line = line;
            ok = hex_bytes(tok[2], &v->bytes, &v->len);
        } else if (cur) {
            ok = parse_event(tok, nt, push_ev(cur));
        } else {
            ok = 0;
        }
        if (!ok) {
            fprintf(stderr, "%s:%zu: riga non valida\n", path, line);
            err = 1;
            break;
        }
    }
    if (!err && cur) {
        fprintf(stderr, "%s: caso '%s' senza end\n", path, cur->name);
        err = 1;
    }
    free(buf);
    return !err;
}

static int same_event(const expect_t *e, const dd_event *ev) {
    uint64_t b;
    if (e->type != ev->type) return 0;
    switch (e->type) {
    case DD_EV_NULL:
    case DD_EV_LIST_BEGIN:
    case DD_EV_LIST_END:
    case DD_EV_MAP_BEGIN:
    case DD_EV_MAP_END:
        return 1;
    case DD_EV_BOOL:
    case DD_EV_INT:
    case DD_EV_TIMESTAMP:
    case DD_EV_DAY:
    case DD_EV_TIME:
        return e->i == ev->i;
    case DD_EV_FLOAT:
        memcpy(&b, &ev->f, sizeof b);
        return b == e->bits;
    case DD_EV_STR:
    case DD_EV_BYTES:
    case DD_EV_KEY:
        return e->len == ev->len && (e->len == 0 || memcmp(e->data, ev->data, e->len) == 0);
    case DD_EV_TIMESTAMP_TZ:
        return e->i == ev->i && e->n == ev->n;
    case DD_EV_DECIMAL:
        return e->i == ev->i && e->u == ev->u && e->n == ev->n;
    }
    return 0;
}

static int check_decode(const case_t *c, const enc_t *en) {
    dd_reader *r = NULL;
    dd_event ev;
    int rc = dd_reader_new(en->bytes, en->len, &r);
    if (rc != DD_OK) {
        fprintf(stderr, "caso %s (riga %zu): dd_reader_new %d\n", c->name, en->line, rc);
        return 0;
    }
    for (size_t k = 0; k < c->nevs; k++) {
        rc = dd_next(r, &ev);
        if (rc != 1 || !same_event(&c->evs[k], &ev)) {
            fprintf(stderr, "caso %s (riga %zu): evento %zu diverso (rc %d)\n", c->name, en->line, k, rc);
            dd_reader_free(r);
            return 0;
        }
    }
    rc = dd_next(r, &ev);
    dd_reader_free(r);
    if (rc != 0) {
        fprintf(stderr, "caso %s (riga %zu): eventi in eccesso (rc %d)\n", c->name, en->line, rc);
        return 0;
    }
    return 1;
}

static int write_event(dd_writer *w, const expect_t *e) {
    double d;
    switch (e->type) {
    case DD_EV_NULL: return dd_null(w);
    case DD_EV_BOOL: return dd_bool(w, e->i != 0);
    case DD_EV_INT: return dd_int(w, e->i);
    case DD_EV_FLOAT:
        memcpy(&d, &e->bits, sizeof d);
        return dd_float(w, d);
    case DD_EV_STR: return dd_str(w, (const char *)e->data, e->len);
    case DD_EV_BYTES: return dd_bytes(w, e->data, e->len);
    case DD_EV_LIST_BEGIN: return dd_list_begin(w);
    case DD_EV_LIST_END: return dd_list_end(w);
    case DD_EV_MAP_BEGIN: return dd_map_begin(w);
    case DD_EV_KEY: return dd_key(w, (const char *)e->data, e->len);
    case DD_EV_MAP_END: return dd_map_end(w);
    case DD_EV_TIMESTAMP: return dd_timestamp(w, e->i);
    case DD_EV_TIMESTAMP_TZ: return dd_timestamp_tz(w, e->i, e->n);
    case DD_EV_DAY: return dd_day(w, (int32_t)e->i);
    case DD_EV_TIME: return dd_time(w, (uint64_t)e->i);
    case DD_EV_DECIMAL: return dd_decimal(w, e->i, e->u, (uint32_t)e->n);
    }
    return DD_ERR_ARG;
}

static int check_encode(const case_t *c, const enc_t *en) {
    uint8_t *out = NULL;
    size_t outlen = 0;
    dd_writer *w = dd_writer_new();
    if (!w) {
        fprintf(stderr, "caso %s: dd_writer_new fallito\n", c->name);
        return 0;
    }
    for (size_t k = 0; k < c->nevs; k++) {
        if (write_event(w, &c->evs[k]) != DD_OK) {
            fprintf(stderr, "caso %s (riga %zu): scrittura evento %zu fallita\n", c->name, en->line, k);
            dd_writer_free(w);
            return 0;
        }
    }
    int rc = dd_writer_finish(w, en->level4, &out, &outlen);
    dd_writer_free(w);
    if (rc != DD_OK) {
        fprintf(stderr, "caso %s (riga %zu): dd_writer_finish %d\n", c->name, en->line, rc);
        return 0;
    }
    int same = outlen == en->len && (outlen == 0 || memcmp(out, en->bytes, outlen) == 0);
    if (!same) fprintf(stderr, "caso %s (riga %zu): codifica diversa\n", c->name, en->line);
    dd_buf_free(out, outlen);
    return same;
}

/* Un ingresso non valido deve essere rifiutato da dd_reader_new o da un dd_next. */
static int check_invalid(const invalid_t *v) {
    dd_reader *r = NULL;
    dd_event ev;
    int rc = dd_reader_new(v->bytes, v->len, &r);
    if (rc < 0) return 1;
    if (rc != DD_OK) return 0;
    while ((rc = dd_next(r, &ev)) == 1) {}
    dd_reader_free(r);
    return rc < 0;
}

static int run(const suite_t *s) {
    size_t ndec = 0, nenc = 0;
    for (size_t ci = 0; ci < s->ncases; ci++) {
        const case_t *c = &s->cases[ci];
        for (size_t k = 0; k < c->nencs; k++) {
            const enc_t *en = &c->encs[k];
            if (!check_decode(c, en)) return 0;
            ndec++;
            if (en->encodable) {
                if (!check_encode(c, en)) return 0;
                nenc++;
            }
        }
    }
    for (size_t k = 0; k < s->ninvalid; k++) {
        const invalid_t *v = &s->invalids[k];
        if (!check_invalid(v)) {
            fprintf(stderr, "invalido accettato: %s (riga %zu)\n", v->name, v->line);
            return 0;
        }
    }
    printf("casi %zu, decodifiche %zu, codifiche %zu, invalidi %zu\n",
           s->ncases, ndec, nenc, s->ninvalid);
    puts("c conformance: ok");
    return 1;
}

static void free_suite(suite_t *s) {
    for (size_t ci = 0; ci < s->ncases; ci++) {
        case_t *c = &s->cases[ci];
        for (size_t k = 0; k < c->nevs; k++) free(c->evs[k].data);
        for (size_t k = 0; k < c->nencs; k++) free(c->encs[k].bytes);
        free(c->evs);
        free(c->encs);
        free(c->name);
    }
    free(s->cases);
    for (size_t k = 0; k < s->ninvalid; k++) {
        free(s->invalids[k].name);
        free(s->invalids[k].bytes);
    }
    free(s->invalids);
}

int main(int argc, char **argv) {
    if (argc != 2) {
        fprintf(stderr, "uso: %s conformance/vectors.txt\n", argv[0]);
        return 1;
    }
    FILE *f = fopen(argv[1], "rb");
    if (!f) {
        perror(argv[1]);
        return 1;
    }
    suite_t s;
    memset(&s, 0, sizeof s);
    int ok = load(f, &s, argv[1]) && run(&s);
    fclose(f);
    free_suite(&s);
    return ok ? 0 : 1;
}
