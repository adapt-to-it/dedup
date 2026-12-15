/*
 * deDUP PHP extension: dedup_encode and dedup_decode on top of the C event API (dedup.h).
 * Signatures and behaviour: dedup.stub.php. Built by config.m4 (phpize) or by test.sh.
 */
#ifdef HAVE_CONFIG_H
# include "config.h"
#endif
#include "php.h"
#include "ext/standard/info.h"
#include "ext/date/php_date.h"
#include "zend_enum.h"
#include "zend_exceptions.h"
#include "zend_execute.h"
#include "ext/spl/spl_exceptions.h"
#include "dedup.h"

#define PHP_DEDUP_VERSION "0.3.0"

/* Containers nested deeper than this are refused (encode and decode). */
#define DEDUP_MAX_DEPTH 512

/* Largest UTC offset DateTimeZone accepts, in minutes (+-99:59). */
#define DEDUP_MAX_OFFSET_MIN 5999

/* Largest decimal scale decoded. */
#define DEDUP_MAX_SCALE 1024

static void throw_runtime(const char *msg)
{
	zend_throw_exception(spl_ce_RuntimeException, msg, 0);
}

/* Maps a dd_* result to a PHP exception: SUCCESS for rc >= 0. */
static zend_result dd_check(int rc)
{
	if (rc < 0) {
		throw_runtime(dd_error_message(rc));
		return FAILURE;
	}
	return SUCCESS;
}

/* A container at `depth` (roots at 0): the format's limit is a value at depth > 512, the message
   of the C binding's DD_ERR_DEPTH. Checked before recursing, so the C stack stays bounded. */
static zend_result check_depth(unsigned depth)
{
	if (depth > DEDUP_MAX_DEPTH) {
		throw_runtime("nesting deeper than 512 levels");
		return FAILURE;
	}
	return SUCCESS;
}

/* ---- Calls into the date classes ---- */

/* Calls a method of ce on self (NULL for a static method) with argc arguments. On success *ret is
   set; on an exception it is not, and the caller frees nothing. */
static zend_result call_method(zend_object *self, zend_class_entry *ce, const char *name, size_t len,
	uint32_t argc, zval *argv, zval *ret)
{
	zend_function *fn = zend_hash_str_find_ptr(&ce->function_table, name, len);

	ZVAL_NULL(ret);
	zend_call_known_function(fn, self, ce, ret, argc, argv, NULL);
	return EG(exception) ? FAILURE : SUCCESS;
}

/* A new object of ce built with one string argument (its constructor). */
static zend_result new_obj(zval *obj, zend_class_entry *ce, const char *arg)
{
	zval a;
	zval ret;
	zend_result rc;

	object_init_ex(obj, ce);
	ZVAL_STRING(&a, arg);
	rc = call_method(Z_OBJ_P(obj), ce, "__construct", sizeof("__construct") - 1, 1, &a, &ret);
	zval_ptr_dtor(&a);
	if (rc == FAILURE) {
		zval_ptr_dtor(obj);
		return FAILURE;
	}
	zval_ptr_dtor(&ret);
	return SUCCESS;
}

/* The integer result of a method of the date object v. */
static zend_result call_long(zval *v, const char *name, size_t len, int64_t *res)
{
	zval ret;

	if (call_method(Z_OBJ_P(v), Z_OBJCE_P(v), name, len, 0, NULL, &ret) == FAILURE) {
		return FAILURE;
	}
	if (Z_TYPE(ret) != IS_LONG) {
		zval_ptr_dtor(&ret);
		throw_runtime("date out of range");
		return FAILURE;
	}
	*res = Z_LVAL(ret);
	zval_ptr_dtor(&ret);
	return SUCCESS;
}

/* (int) of format('u') of the date object v: the microseconds. */
static zend_result call_us(zval *v, int64_t *res)
{
	zval arg;
	zval ret;
	zend_result rc;

	ZVAL_STRING(&arg, "u");
	rc = call_method(Z_OBJ_P(v), Z_OBJCE_P(v), "format", sizeof("format") - 1, 1, &arg, &ret);
	zval_ptr_dtor(&arg);
	if (rc == FAILURE) {
		return FAILURE;
	}
	if (Z_TYPE(ret) != IS_STRING) {
		zval_ptr_dtor(&ret);
		throw_runtime("date out of range");
		return FAILURE;
	}
	*res = zval_get_long(&ret);
	zval_ptr_dtor(&ret);
	return SUCCESS;
}

/* ---- Encode ---- */

static zend_result enc_zval(dd_writer *w, zval *v, unsigned depth);
static zend_result enc_object(dd_writer *w, zval *v, unsigned depth);

/* Writes the pairs of a table as a map. Object tables skip mangled (protected/private)
   names and IS_UNDEF slots. */
static zend_result enc_map(dd_writer *w, HashTable *ht, bool object, unsigned depth)
{
	zend_ulong idx;
	zend_string *key;
	zval *val;
	char buf[32];

	if (check_depth(depth) == FAILURE) {
		return FAILURE;
	}
	if (dd_check(dd_map_begin(w)) == FAILURE) {
		return FAILURE;
	}
	ZEND_HASH_FOREACH_KEY_VAL_IND(ht, idx, key, val) {
		if (object && key && ZSTR_LEN(key) > 0 && ZSTR_VAL(key)[0] == '\0') {
			continue;
		}
		if (key) {
			if (dd_check(dd_key(w, ZSTR_VAL(key), ZSTR_LEN(key))) == FAILURE) {
				return FAILURE;
			}
		} else {
			int n = snprintf(buf, sizeof(buf), ZEND_LONG_FMT, (zend_long) idx);
			if (dd_check(dd_key(w, buf, (size_t) n)) == FAILURE) {
				return FAILURE;
			}
		}
		if (enc_zval(w, val, depth + 1) == FAILURE) {
			return FAILURE;
		}
	} ZEND_HASH_FOREACH_END();
	return dd_check(dd_map_end(w));
}

static zend_result enc_array(dd_writer *w, HashTable *ht, unsigned depth)
{
	zval *val;

	if (!zend_array_is_list(ht)) {
		return enc_map(w, ht, false, depth);
	}
	if (check_depth(depth) == FAILURE) {
		return FAILURE;
	}
	if (dd_check(dd_list_begin(w)) == FAILURE) {
		return FAILURE;
	}
	ZEND_HASH_FOREACH_VAL(ht, val) {
		if (enc_zval(w, val, depth + 1) == FAILURE) {
			return FAILURE;
		}
	} ZEND_HASH_FOREACH_END();
	return dd_check(dd_list_end(w));
}

/* A DateTimeInterface (subclasses included): its instant as a timestamp, with its offset when that
   is not 0. Offsets with seconds, and instants beyond int64 microseconds, are refused. */
static zend_result enc_datetime(dd_writer *w, zval *v)
{
	int64_t ts;
	int64_t us;
	int64_t off;
	int64_t micros;

	if (call_long(v, "gettimestamp", sizeof("gettimestamp") - 1, &ts) == FAILURE
		|| call_us(v, &us) == FAILURE
		|| call_long(v, "getoffset", sizeof("getoffset") - 1, &off) == FAILURE) {
		return FAILURE;
	}
	if (off % 60 != 0) {
		throw_runtime("an offset with seconds cannot be encoded");
		return FAILURE;
	}
	if (off / 60 > DEDUP_MAX_OFFSET_MIN || off / 60 < -DEDUP_MAX_OFFSET_MIN) {
		throw_runtime("offset beyond +-99:59");
		return FAILURE;
	}
	/* ts * 1e6 + us must stay within int64. The low limit's quotient is one below
	   ZEND_LONG_MIN / 1e6 and only the part of us above its remainder fits there. */
	if (ts > (ZEND_LONG_MAX - us) / 1000000
		|| ts < ZEND_LONG_MIN / 1000000 - 1
		|| (ts == ZEND_LONG_MIN / 1000000 - 1 && us < 1000000 + ZEND_LONG_MIN % 1000000)) {
		throw_runtime("timestamp beyond int64 microseconds");
		return FAILURE;
	}
	/* Unsigned arithmetic avoids signed overflow at the limits; the checks above show the result fits. */
	micros = (int64_t) ((uint64_t) ts * 1000000u + (uint64_t) us);
	if (off == 0) {
		return dd_check(dd_timestamp(w, micros));
	}
	return dd_check(dd_timestamp_tz(w, micros, (int32_t) (off / 60)));
}

/* An object as json_encode sees it: a backed enum is its value, any other object the map of its
   public properties (get_properties_for, so ArrayObject gives its storage). */
static zend_result enc_object(dd_writer *w, zval *v, unsigned depth)
{
	zend_class_entry *ce = Z_OBJCE_P(v);
	HashTable *props;
	zend_result rc;

	/* Date objects, subclasses included, before enums and properties. */
	if (instanceof_function(ce, php_date_get_interface_ce())) {
		return enc_datetime(w, v);
	}
	if (ce->ce_flags & ZEND_ACC_ENUM) {
		if (ce->enum_backing_type == IS_UNDEF) {
			zend_type_error("dedup_encode(): non-backed enum %s cannot be encoded", ZSTR_VAL(ce->name));
			return FAILURE;
		}
		return enc_zval(w, zend_enum_fetch_case_value(Z_OBJ_P(v)), depth);
	}
	/* May initialise a lazy object (PHP 8.4), which runs user code that can throw. */
	props = zend_get_properties_for(v, ZEND_PROP_PURPOSE_JSON);
	if (EG(exception)) {
		rc = FAILURE;
	} else {
		rc = enc_map(w, props ? props : (HashTable *) &zend_empty_array, true, depth);
	}
	zend_release_properties(props);
	return rc;
}

static zend_result enc_zval(dd_writer *w, zval *v, unsigned depth)
{
	ZVAL_DEREF(v);
	switch (Z_TYPE_P(v)) {
	case IS_NULL:
		return dd_check(dd_null(w));
	case IS_FALSE:
		return dd_check(dd_bool(w, 0));
	case IS_TRUE:
		return dd_check(dd_bool(w, 1));
	case IS_LONG:
		return dd_check(dd_int(w, Z_LVAL_P(v)));
	case IS_DOUBLE:
		return dd_check(dd_float(w, Z_DVAL_P(v)));
	case IS_STRING:
		return dd_check(dd_str(w, Z_STRVAL_P(v), Z_STRLEN_P(v)));
	case IS_ARRAY:
		return enc_array(w, Z_ARRVAL_P(v), depth);
	case IS_OBJECT:
		return enc_object(w, v, depth);
	default:
		zend_type_error("dedup_encode(): cannot encode a value of type %s", zend_zval_type_name(v));
		return FAILURE;
	}
}

PHP_FUNCTION(dedup_encode)
{
	zval *value;
	bool level4 = true;
	bool optimal = false;
	dd_writer *w;
	uint8_t *out = NULL;
	size_t out_len = 0;
	int level;
	int rc;

	ZEND_PARSE_PARAMETERS_START(1, 3)
		Z_PARAM_ZVAL(value)
		Z_PARAM_OPTIONAL
		Z_PARAM_BOOL(level4)
		Z_PARAM_BOOL(optimal)
	ZEND_PARSE_PARAMETERS_END();

	w = dd_writer_new();
	if (w == NULL) {
		throw_runtime(dd_error_message(DD_ERR_INTERNAL));
		RETURN_THROWS();
	}
	if (enc_zval(w, value, 0) == FAILURE) {
		dd_writer_free(w);
		RETURN_THROWS();
	}

	level = level4 ? (optimal ? 2 : 1) : 0;
	rc = dd_writer_finish(w, level, &out, &out_len);
	dd_writer_free(w);
	if (dd_check(rc) == FAILURE) {
		RETURN_THROWS();
	}
	RETVAL_STR(zend_string_init((const char *) out, out_len, 0));
	dd_buf_free(out, out_len);
}

/* ---- Decode ---- */

/* Slots of the key cache: a power of two. */
#define KEY_CACHE 256

typedef struct {
	dd_reader *r;
	bool assoc;
	/* Map keys by the address of their bytes in the reader, where a key repeated in the message
	   is a single allocation: a repeated key becomes one shared zend_string, hashed once.
	   Two live keys at the same address and length have the same bytes, so a hit is always
	   right; a collision only replaces the slot. Each slot holds one reference. */
	struct {
		const uint8_t *data;
		zend_string *str;
	} keys[KEY_CACHE];
} dec_ctx;

/* Copies the bytes of the current event before the next dd_next call. */
static zend_string *ev_string(const dd_event *ev)
{
	if (ev->len == 0) {
		return ZSTR_EMPTY_ALLOC();
	}
	return zend_string_init((const char *) ev->data, ev->len, 0);
}

/* The key of the current event, borrowed from the cache: valid until the slot is replaced,
   which decoding a nested map can do. */
static zend_string *ev_key(dec_ctx *c, const dd_event *ev)
{
	uintptr_t a = (uintptr_t) ev->data;
	unsigned i = (unsigned) ((a >> 3) ^ (a >> 11)) & (KEY_CACHE - 1);

	if (c->keys[i].str == NULL || c->keys[i].data != ev->data || ZSTR_LEN(c->keys[i].str) != ev->len) {
		if (c->keys[i].str != NULL) {
			zend_string_release(c->keys[i].str);
		}
		c->keys[i].data = ev->data;
		c->keys[i].str = ev_string(ev);
	}
	return c->keys[i].str;
}

/* Container size hint from ev->len (the exact count), capped to the largest PHP table. */
static uint32_t ev_count(const dd_event *ev)
{
	return ev->len > HT_MAX_SIZE ? HT_MAX_SIZE : (uint32_t) ev->len;
}

static zend_result dec_next(dec_ctx *c, dd_event *ev)
{
	int rc = dd_next(c->r, ev);
	if (rc == 0) {
		throw_runtime(dd_error_message(DD_ERR_DECODE));
		return FAILURE;
	}
	return dd_check(rc);
}

/* For an empty container: the next event must be its end. */
static zend_result dec_end(dec_ctx *c, dd_event *ev, dd_event_type end)
{
	if (dec_next(c, ev) == FAILURE) {
		return FAILURE;
	}
	if (ev->type != end) {
		throw_runtime(dd_error_message(DD_ERR_STATE));
		return FAILURE;
	}
	return SUCCESS;
}

/*
 * Builds the value that starts with the event *ev. On success *ev is the last event of the
 * value (the caller advances from there). On failure nothing is left to free and *out is
 * not set.
 */
static zend_result dec_value(dec_ctx *c, dd_event *ev, unsigned depth, zval *out);

static zend_result dec_list(dec_ctx *c, dd_event *ev, unsigned depth, zval *out)
{
	zval elem;
	HashTable *ht;

	if (check_depth(depth) == FAILURE) {
		return FAILURE;
	}
	if (ev->len == 0) {
		if (dec_end(c, ev, DD_EV_LIST_END) == FAILURE) {
			return FAILURE;
		}
		ZVAL_EMPTY_ARRAY(out);
		return SUCCESS;
	}
	ht = zend_new_array(ev_count(ev));
	zend_hash_real_init_packed(ht);
	for (;;) {
		if (dec_next(c, ev) == FAILURE) {
			break;
		}
		if (ev->type == DD_EV_LIST_END) {
			ZVAL_ARR(out, ht);
			return SUCCESS;
		}
		if (dec_value(c, ev, depth + 1, &elem) == FAILURE) {
			break;
		}
		zend_hash_next_index_insert_new(ht, &elem);
	}
	zend_array_destroy(ht);
	return FAILURE;
}

/* A map: an array with assoc, else a stdClass whose property table is built the same way. */
static zend_result dec_map(dec_ctx *c, dd_event *ev, unsigned depth, zval *out)
{
	zval val;
	zend_string *key;
	HashTable *ht;

	if (check_depth(depth) == FAILURE) {
		return FAILURE;
	}
	if (ev->len == 0) {
		if (dec_end(c, ev, DD_EV_MAP_END) == FAILURE) {
			return FAILURE;
		}
		if (c->assoc) {
			ZVAL_EMPTY_ARRAY(out);
		} else {
			object_init(out);
		}
		return SUCCESS;
	}
	ht = zend_new_array(ev_count(ev));
	for (;;) {
		if (dec_next(c, ev) == FAILURE) {
			break;
		}
		if (ev->type == DD_EV_MAP_END) {
			if (c->assoc) {
				ZVAL_ARR(out, ht);
			} else {
				object_and_properties_init(out, zend_standard_class_def, ht);
			}
			return SUCCESS;
		}
		if (ev->type != DD_EV_KEY) {
			throw_runtime(dd_error_message(DD_ERR_STATE));
			break;
		}
		key = ev_key(c, ev);
		if (!c->assoc && ZSTR_LEN(key) > 0 && ZSTR_VAL(key)[0] == '\0') {
			/* As json_decode: such a name would read as a private or protected property. */
			throw_runtime("a key starting with \"\\0\" cannot be a property name (decode with $assoc)");
			break;
		}
		key = zend_string_copy(key);
		if (dec_next(c, ev) == FAILURE || dec_value(c, ev, depth + 1, &val) == FAILURE) {
			zend_string_release(key);
			break;
		}
		if (c->assoc) {
			zend_symtable_update(ht, key, &val);
		} else {
			zend_hash_update(ht, key, &val);
		}
		zend_string_release(key);
	}
	zend_array_destroy(ht);
	return FAILURE;
}

/* A DateTimeImmutable (UTC) from "SEC.UUUUUU" built with createFromFormat('U.u', ..., UTC). */
static zend_result dt_utc(zval *out, int64_t sec, int64_t us)
{
	char buf[64];
	zval args[3];
	zval ret;
	zend_class_entry *ce = php_date_get_immutable_ce();
	zend_result rc;

	snprintf(buf, sizeof(buf), "%lld.%06lld", (long long) sec, (long long) us);
	if (new_obj(&args[2], php_date_get_timezone_ce(), "UTC") == FAILURE) {
		return FAILURE;
	}
	ZVAL_STRING(&args[0], "U.u");
	ZVAL_STRING(&args[1], buf);
	rc = call_method(NULL, ce, "createfromformat", sizeof("createfromformat") - 1, 3, args, &ret);
	zval_ptr_dtor(&args[0]);
	zval_ptr_dtor(&args[1]);
	zval_ptr_dtor(&args[2]);
	if (rc == FAILURE) {
		return FAILURE;
	}
	if (Z_TYPE(ret) != IS_OBJECT) {
		zval_ptr_dtor(&ret);
		throw_runtime("date out of range");
		return FAILURE;
	}
	ZVAL_COPY_VALUE(out, &ret);
	return SUCCESS;
}

/* Timestamp: micros since the epoch, split as floor(micros / 1e6) seconds and the rest. */
static zend_result dec_timestamp(int64_t micros, zval *out)
{
	int64_t sec = micros / 1000000;
	int64_t us = micros % 1000000;

	if (us < 0) {
		sec--;
		us += 1000000;
	}
	return dt_utc(out, sec, us);
}

/* Day: days since 1970-01-01, as the midnight UTC of that day. */
static zend_result dec_day(int64_t days, zval *out)
{
	return dt_utc(out, days * 86400, 0);
}

/* Timestamp with offset: the UTC instant, then setTimezone to the fixed offset. */
static zend_result dec_timestamp_tz(const dd_event *ev, zval *out)
{
	char buf[16];
	zval dt;
	zval tz;
	zval ret;
	int32_t n = ev->n;
	int32_t a;
	zend_result rc;

	if (n > DEDUP_MAX_OFFSET_MIN || n < -DEDUP_MAX_OFFSET_MIN) {
		throw_runtime("offset beyond +-99:59");
		return FAILURE;
	}
	if (dec_timestamp(ev->i, &dt) == FAILURE) {
		return FAILURE;
	}
	a = n < 0 ? -n : n;
	snprintf(buf, sizeof(buf), "%c%02d:%02d", n < 0 ? '-' : '+', a / 60, a % 60);
	if (new_obj(&tz, php_date_get_timezone_ce(), buf) == FAILURE) {
		zval_ptr_dtor(&dt);
		return FAILURE;
	}
	rc = call_method(Z_OBJ_P(&dt), Z_OBJCE_P(&dt), "settimezone", sizeof("settimezone") - 1, 1, &tz, &ret);
	zval_ptr_dtor(&tz);
	zval_ptr_dtor(&dt);
	if (rc == FAILURE) {
		return FAILURE;
	}
	ZVAL_COPY_VALUE(out, &ret);
	return SUCCESS;
}

/* Decimal: the i128 mantissa (hi, lo, two's complement) with scale n, as plain notation. */
static zend_result dec_decimal(const dd_event *ev, zval *out)
{
	uint32_t limb[4];
	char digits[40];
	size_t nd = 0;
	size_t lead = 0;
	size_t total;
	size_t len;
	int32_t s = ev->n;
	uint64_t mh = (uint64_t) ev->i;
	uint64_t ml = ev->u;
	bool neg = ev->i < 0;
	zend_string *str;
	char *p;

	if (s < 0 || s > DEDUP_MAX_SCALE) {
		throw_runtime("decimal scale beyond 1024");
		return FAILURE;
	}
	if (neg) {
		/* Two's complement negation of the 128-bit mantissa; the carry goes up when ml is 0. */
		uint64_t carry = ml == 0 ? 1 : 0;
		ml = ~ml + 1;
		mh = ~mh + carry;
	}
	limb[0] = (uint32_t) (mh >> 32);
	limb[1] = (uint32_t) mh;
	limb[2] = (uint32_t) (ml >> 32);
	limb[3] = (uint32_t) ml;
	/* Decimal digits of the magnitude, least significant first. */
	do {
		uint64_t rem = 0;
		for (int k = 0; k < 4; k++) {
			uint64_t cur = (rem << 32) | limb[k];
			limb[k] = (uint32_t) (cur / 10);
			rem = cur % 10;
		}
		digits[nd++] = (char) ('0' + rem);
	} while (limb[0] | limb[1] | limb[2] | limb[3]);

	/* At least one digit before the point: "0.05" for 5 at scale 2. */
	if (s > 0 && nd <= (size_t) s) {
		lead = (size_t) s + 1 - nd;
	}
	total = nd + lead;
	len = (neg ? 1 : 0) + total + (s > 0 ? 1 : 0);
	str = zend_string_alloc(len, 0);
	p = ZSTR_VAL(str);
	if (neg) {
		*p++ = '-';
	}
	for (size_t i = 0; i < total; i++) {
		*p++ = i < lead ? '0' : digits[nd - 1 - (i - lead)];
		if (s > 0 && i + 1 == total - (size_t) s) {
			*p++ = '.';
		}
	}
	*p = '\0';
	ZVAL_NEW_STR(out, str);
	return SUCCESS;
}

static zend_result dec_value(dec_ctx *c, dd_event *ev, unsigned depth, zval *out)
{
	switch (ev->type) {
	case DD_EV_NULL:
		ZVAL_NULL(out);
		return SUCCESS;
	case DD_EV_BOOL:
		ZVAL_BOOL(out, ev->i != 0);
		return SUCCESS;
	case DD_EV_INT:
		ZVAL_LONG(out, ev->i);
		return SUCCESS;
	case DD_EV_FLOAT:
		ZVAL_DOUBLE(out, ev->f);
		return SUCCESS;
	case DD_EV_STR:
	case DD_EV_BYTES:
		ZVAL_STR(out, ev_string(ev));
		return SUCCESS;
	case DD_EV_LIST_BEGIN:
		return dec_list(c, ev, depth, out);
	case DD_EV_MAP_BEGIN:
		return dec_map(c, ev, depth, out);
	case DD_EV_TIMESTAMP:
		return dec_timestamp(ev->i, out);
	case DD_EV_TIMESTAMP_TZ:
		return dec_timestamp_tz(ev, out);
	case DD_EV_DAY:
		return dec_day(ev->i, out);
	case DD_EV_TIME:
		if ((uint64_t) ev->i >= 86400000000ULL) {
			throw_runtime("time of day beyond 24 hours");
			return FAILURE;
		}
		ZVAL_LONG(out, ev->i);
		return SUCCESS;
	case DD_EV_DECIMAL:
		return dec_decimal(ev, out);
	default:
		throw_runtime(dd_error_message(DD_ERR_STATE));
		return FAILURE;
	}
}

/* Reads the single root value: exactly one value must be left in the message. */
static zend_result dec_root(dec_ctx *c, zval *out)
{
	dd_event ev;
	int rc = dd_next(c->r, &ev);

	if (rc == 0) {
		throw_runtime("expected exactly one value");
		return FAILURE;
	}
	if (dd_check(rc) == FAILURE || dec_value(c, &ev, 0, out) == FAILURE) {
		return FAILURE;
	}
	rc = dd_next(c->r, &ev);
	if (rc == 0) {
		return SUCCESS;
	}
	zval_ptr_dtor(out);
	ZVAL_NULL(out); /* out may be return_value, which the engine destroys again if unused */
	if (rc > 0) {
		throw_runtime("expected exactly one value");
	} else {
		dd_check(rc);
	}
	return FAILURE;
}

PHP_FUNCTION(dedup_decode)
{
	zend_string *data;
	bool assoc = false;
	zend_long max_bytes = 0;
	bool max_bytes_is_null = true;
	dd_reader *r = NULL;
	dec_ctx *c;
	zend_result status;
	int rc;

	ZEND_PARSE_PARAMETERS_START(1, 3)
		Z_PARAM_STR(data)
		Z_PARAM_OPTIONAL
		Z_PARAM_BOOL(assoc)
		Z_PARAM_LONG_OR_NULL(max_bytes, max_bytes_is_null)
	ZEND_PARSE_PARAMETERS_END();

	if (!max_bytes_is_null && max_bytes < 0) {
		zend_argument_value_error(3, "must be greater than or equal to 0");
		RETURN_THROWS();
	}
	if (max_bytes_is_null) {
		rc = dd_reader_new((const uint8_t *) ZSTR_VAL(data), ZSTR_LEN(data), &r);
	} else {
		rc = dd_reader_new_limit((const uint8_t *) ZSTR_VAL(data), ZSTR_LEN(data),
			(uint64_t) max_bytes, &r);
	}
	if (dd_check(rc) == FAILURE) {
		RETURN_THROWS();
	}

	c = ecalloc(1, sizeof(*c));
	c->r = r;
	c->assoc = assoc;
	status = dec_root(c, return_value);
	for (unsigned i = 0; i < KEY_CACHE; i++) {
		if (c->keys[i].str != NULL) {
			zend_string_release(c->keys[i].str);
		}
	}
	efree(c);
	dd_reader_free(r);
	if (status == FAILURE) {
		RETURN_THROWS();
	}
}

/* Arginfo written from dedup.stub.php. */
ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_dedup_encode, 0, 1, IS_STRING, 0)
	ZEND_ARG_TYPE_INFO(0, value, IS_MIXED, 0)
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, level4, _IS_BOOL, 0, "true")
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, optimal, _IS_BOOL, 0, "false")
ZEND_END_ARG_INFO()

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_dedup_decode, 0, 1, IS_MIXED, 0)
	ZEND_ARG_TYPE_INFO(0, data, IS_STRING, 0)
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, assoc, _IS_BOOL, 0, "false")
	ZEND_ARG_TYPE_INFO_WITH_DEFAULT_VALUE(0, max_bytes, IS_LONG, 1, "null")
ZEND_END_ARG_INFO()

static const zend_function_entry dedup_functions[] = {
	ZEND_FE(dedup_encode, arginfo_dedup_encode)
	ZEND_FE(dedup_decode, arginfo_dedup_decode)
	ZEND_FE_END
};

PHP_RINIT_FUNCTION(dedup)
{
#if defined(ZTS) && defined(COMPILE_DL_DEDUP)
	ZEND_TSRMLS_CACHE_UPDATE();
#endif
	return SUCCESS;
}

PHP_MINFO_FUNCTION(dedup)
{
	php_info_print_table_start();
	php_info_print_table_row(2, "dedup support", "enabled");
	php_info_print_table_row(2, "Version", PHP_DEDUP_VERSION);
	php_info_print_table_end();
}

zend_module_entry dedup_module_entry = {
	STANDARD_MODULE_HEADER,
	"dedup",
	dedup_functions,
	NULL,
	NULL,
	PHP_RINIT(dedup),
	NULL,
	PHP_MINFO(dedup),
	PHP_DEDUP_VERSION,
	STANDARD_MODULE_PROPERTIES
};

#ifdef COMPILE_DL_DEDUP
# ifdef ZTS
ZEND_TSRMLS_CACHE_DEFINE()
# endif
ZEND_GET_MODULE(dedup)
#endif
