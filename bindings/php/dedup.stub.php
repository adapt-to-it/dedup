<?php
// Signatures of the functions the extension defines (bindings/php/dedup.c).

/**
 * Encode one value as a deDUP message.
 *
 * null, bool, int, float and string map to the same deDUP types; strings must be UTF-8.
 * An array that is a list (array_is_list) becomes a list, any other array a map whose
 * integer keys are written in decimal. Objects follow json_encode: a backed enum is its
 * value, any other object the map of its public properties (an ArrayObject its storage);
 * JsonSerializable is not called. References are followed. A DateTimeInterface is a timestamp,
 * with its UTC offset in minutes when that is not 0; microseconds are kept.
 *
 * @throws TypeError        for a value with no deDUP type (a resource, a non-backed enum)
 * @throws RuntimeException for a string or key that is not UTF-8, a date beyond int64
 *                          microseconds or with an offset in seconds, or a value inside more than 512
 *                          containers ("nesting deeper than 512 levels"): no decoder would read it
 */
function dedup_encode(mixed $value, bool $level4 = true, bool $optimal = false): string {}

/**
 * Decode a message holding exactly one value.
 *
 * Lists become arrays. Maps become stdClass objects, or arrays with $assoc (numeric keys
 * are normalised as PHP does for array keys). Bytes become a string. A timestamp becomes a
 * DateTimeImmutable in UTC, or at its fixed offset; a day a DateTimeImmutable at midnight UTC;
 * a time of day an int of microseconds since midnight; a decimal an exact string ("12.50").
 * $max_bytes bounds the memory of the decoded data, for untrusted input; null = no limit.
 *
 * @throws ValueError       for a negative $max_bytes
 * @throws RuntimeException for an invalid message, data over $max_bytes, a message with zero or
 *                          several values, an offset beyond +-99:59 (DateTimeZone's limit), a
 *                          time of day past 24 h, a decimal with more than 1024 decimal places,
 *                          or without $assoc a key starting with "\0" (as json_decode, such a
 *                          name cannot be a property)
 */
function dedup_decode(string $data, bool $assoc = false, ?int $max_bytes = null): mixed {}
