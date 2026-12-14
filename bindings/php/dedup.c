/*
 * deDUP PHP extension: dedup_encode and dedup_decode on top of the C event API (dedup.h).
 * Signatures and behaviour: dedup.stub.php. Built by config.m4 (phpize) or by test.sh.
 */
#ifdef HAVE_CONFIG_H
# include "config.h"
#endif
#include "php.h"
#include "ext/standard/info.h"
#include "zend_enum.h"
#include "zend_exceptions.h"
#include "ext/spl/spl_exceptions.h"
#include "dedup.h"

#define PHP_DEDUP_VERSION "0.3.0"

/* Containers nested deeper than this are refused (encode and decode). */
#define DEDUP_MAX_DEPTH 512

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

/* An object as json_encode sees it: a backed enum is its value, any other object the map of its
   public properties (get_properties_for, so ArrayObject gives its storage). */
static zend_result enc_object(dd_writer *w, zval *v, unsigned depth)
{
	zend_class_entry *ce = Z_OBJCE_P(v);
	HashTable *props;
	zend_result rc;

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
	case DD_EV_TIMESTAMP_TZ:
	case DD_EV_DAY:
	case DD_EV_TIME:
	case DD_EV_DECIMAL:
		throw_runtime("type not supported yet");
		return FAILURE;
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
