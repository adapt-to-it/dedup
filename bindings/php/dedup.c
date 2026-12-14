/*
 * deDUP PHP extension: dedup_encode and dedup_decode on top of the C event API (dedup.h).
 * Signatures and behaviour: dedup.stub.php. Built by test.sh, without phpize.
 */
#include "php.h"
#include "zend_exceptions.h"
#include "ext/spl/spl_exceptions.h"
#include "dedup.h"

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

static zend_result check_depth(unsigned depth)
{
	if (depth >= DEDUP_MAX_DEPTH) {
		throw_runtime("nesting too deep");
		return FAILURE;
	}
	return SUCCESS;
}

/* ---- Encode ---- */

static zend_result enc_zval(dd_writer *w, zval *v, unsigned depth);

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
		return enc_map(w, Z_OBJPROP_P(v), true, depth);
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

/* Copies the bytes of the current event before the next dd_next call. */
static zend_string *ev_string(const dd_event *ev)
{
	if (ev->len == 0) {
		return ZSTR_EMPTY_ALLOC();
	}
	return zend_string_init((const char *) ev->data, ev->len, 0);
}

/* Container size hint from ev->len, capped to the largest PHP table. */
static uint32_t ev_count(const dd_event *ev)
{
	return ev->len > HT_MAX_SIZE ? HT_MAX_SIZE : (uint32_t) ev->len;
}

static zend_result dec_next(dd_reader *r, dd_event *ev)
{
	int rc = dd_next(r, ev);
	if (rc == 0) {
		throw_runtime(dd_error_message(DD_ERR_DECODE));
		return FAILURE;
	}
	return dd_check(rc);
}

/*
 * Builds the value that starts with the event *ev. On success *ev is the last event of the
 * value (the caller advances from there). On failure nothing is left to free and *out is
 * not set.
 */
static zend_result dec_value(dd_reader *r, dd_event *ev, bool assoc, unsigned depth, zval *out);

static zend_result dec_list(dd_reader *r, dd_event *ev, bool assoc, unsigned depth, zval *out)
{
	zval elem;

	if (check_depth(depth) == FAILURE) {
		return FAILURE;
	}
	array_init_size(out, ev_count(ev));
	zend_hash_real_init_packed(Z_ARRVAL_P(out));
	for (;;) {
		if (dec_next(r, ev) == FAILURE) {
			zval_ptr_dtor(out);
			return FAILURE;
		}
		if (ev->type == DD_EV_LIST_END) {
			return SUCCESS;
		}
		if (dec_value(r, ev, assoc, depth + 1, &elem) == FAILURE) {
			zval_ptr_dtor(out);
			return FAILURE;
		}
		if (zend_hash_next_index_insert(Z_ARRVAL_P(out), &elem) == NULL) {
			zval_ptr_dtor(&elem);
			zval_ptr_dtor(out);
			throw_runtime(dd_error_message(DD_ERR_INTERNAL));
			return FAILURE;
		}
	}
}

static zend_result dec_map(dd_reader *r, dd_event *ev, bool assoc, unsigned depth, zval *out)
{
	zval val;
	zend_string *key;
	zend_result rc;

	if (check_depth(depth) == FAILURE) {
		return FAILURE;
	}
	if (assoc) {
		array_init_size(out, ev_count(ev));
	} else {
		object_init(out);
	}
	for (;;) {
		if (dec_next(r, ev) == FAILURE) {
			zval_ptr_dtor(out);
			return FAILURE;
		}
		if (ev->type == DD_EV_MAP_END) {
			return SUCCESS;
		}
		if (ev->type != DD_EV_KEY) {
			throw_runtime(dd_error_message(DD_ERR_STATE));
			zval_ptr_dtor(out);
			return FAILURE;
		}
		key = ev_string(ev);
		rc = dec_next(r, ev);
		if (rc == SUCCESS) {
			rc = dec_value(r, ev, assoc, depth + 1, &val);
		}
		if (rc == FAILURE) {
			zend_string_release(key);
			zval_ptr_dtor(out);
			return FAILURE;
		}
		if (assoc) {
			zend_symtable_update(Z_ARRVAL_P(out), key, &val);
		} else {
			zend_hash_update(Z_OBJPROP_P(out), key, &val);
		}
		zend_string_release(key);
	}
}

static zend_result dec_value(dd_reader *r, dd_event *ev, bool assoc, unsigned depth, zval *out)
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
		return dec_list(r, ev, assoc, depth, out);
	case DD_EV_MAP_BEGIN:
		return dec_map(r, ev, assoc, depth, out);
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
static zend_result dec_root(dd_reader *r, bool assoc, zval *out)
{
	dd_event ev;
	int rc = dd_next(r, &ev);

	if (rc == 0) {
		throw_runtime("expected exactly one value");
		return FAILURE;
	}
	if (dd_check(rc) == FAILURE || dec_value(r, &ev, assoc, 0, out) == FAILURE) {
		return FAILURE;
	}
	rc = dd_next(r, &ev);
	if (rc == 0) {
		return SUCCESS;
	}
	zval_ptr_dtor(out);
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
	zval result;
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

	zend_result status = dec_root(r, assoc, &result);
	dd_reader_free(r);
	if (status == FAILURE) {
		RETURN_THROWS();
	}
	ZVAL_COPY_VALUE(return_value, &result);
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

zend_module_entry dedup_module_entry = {
	STANDARD_MODULE_HEADER,
	"dedup",
	dedup_functions,
	NULL,
	NULL,
	NULL,
	NULL,
	NULL,
	"0.3.0",
	STANDARD_MODULE_PROPERTIES
};

ZEND_GET_MODULE(dedup)
