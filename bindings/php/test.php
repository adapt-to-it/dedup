<?php
// PHP extension test: round trips, keys, levels, errors, corrupt input.
function check(bool $ok, string $what): void {
    if (!$ok) {
        fwrite(STDERR, "php: FAILED $what\n");
        exit(1);
    }
}
function throws(callable $f, string $class): bool {
    try {
        $f();
    } catch (Throwable $e) {
        return get_class($e) === $class;
    }
    return false;
}

$json = '{"z":[1,2.5,"x è",null,true,false],"a":{"c":-3,"e":{}},"l":[],'
    . '"n":[9223372036854775807,-9223372036854775808,1.0,-0.0],"5":"five"}';
$doc = json_decode($json);
$same = fn($a, $b) => serialize($a) === serialize($b);

foreach ([[false, false], [true, false], [true, true]] as [$level4, $optimal]) {
    $bin = dedup_encode($doc, $level4, $optimal);
    check(substr($bin, 0, 4) === 'DDUP', 'magic');
    check($same(dedup_decode($bin), $doc), 'round trip as objects');
    check(dedup_decode($bin, true) === json_decode($json, true), 'round trip as arrays');
}
check(dedup_encode($doc) === dedup_encode($doc, true, false), 'default level');
check(dedup_encode(json_decode($json, true)) !== '', 'arrays in');

foreach ([null, true, false, 0, -1, PHP_INT_MIN, 1.5, NAN, INF, '', 'ciao'] as $v) {
    check($same(dedup_decode(dedup_encode($v)), $v), 'scalar ' . var_export($v, true));
}

// Arrays and objects with the same pairs write the same bytes; integer keys become text.
$pairs = ['a' => 1, 7 => [1, 2], 'b' => ['x' => null]];
check(dedup_encode($pairs) === dedup_encode((object) ['a' => 1, '7' => [1, 2], 'b' => (object) ['x' => null]]), 'array = object');
check(dedup_decode(dedup_encode($pairs), true) === $pairs, 'integer keys');
check($same(dedup_decode(dedup_encode([1 => 'a'])), (object) ['1' => 'a']), 'non-list array is a map');

final class Point {
    public int $x = 1;
    protected int $y = 2;
    private int $z = 3;
}
check(dedup_decode(dedup_encode(new Point()), true) === ['x' => 1], 'public properties only');

// Objects as json_encode sees them: backed enums by value, ArrayObject by its storage.
enum Suit: string {
    case Hearts = 'H';
}
enum Plain {
    case One;
}
check(dedup_decode(dedup_encode(['s' => Suit::Hearts]), true) === ['s' => 'H'], 'backed enum');
check(throws(fn() => dedup_encode(Plain::One), TypeError::class), 'non-backed enum');
check(dedup_decode(dedup_encode(new ArrayObject(['a' => 1, 'b' => [2]])), true) === ['a' => 1, 'b' => [2]], 'ArrayObject');
if (PHP_VERSION_ID >= 80400) {
    $lazy = (new ReflectionClass(Point::class))->newLazyGhost(function () {
        throw new LogicException('init');
    });
    check(throws(fn() => dedup_encode($lazy), LogicException::class), 'lazy object that throws');
}

$x = 1;
$refs = [&$x, 2];
check(dedup_encode($refs) === dedup_encode([1, 2]), 'references');

// Nesting: a value at depth 512 (roots at depth 0) round-trips both ways, one deeper is refused
// by the encoder (no decoder would read it), with the C binding's message. (Beyond some 10^5
// levels PHP itself overflows the stack freeing the array, so the deep case is 5000.)
$nest = function (int $n, $inner) {
    for ($i = 0; $i < $n; $i++) {
        $inner = [$inner];
    }
    return $inner;
};
foreach ([true, false] as $l4) {
    foreach ([$nest(512, 1), $nest(512, []), $nest(511, ['k' => 1])] as $v) {
        check(dedup_decode(dedup_encode($v, $l4), true) === $v, 'depth 512');
    }
    foreach ([$nest(513, 1), $nest(512, [[]]), $nest(512, ['k' => 1]), $nest(5000, 1)] as $v) {
        try {
            dedup_encode($v, $l4);
            check(false, 'depth 513');
        } catch (RuntimeException $e) {
            check($e->getMessage() === 'nesting deeper than 512 levels', 'depth 513');
        }
    }
}
$loop = new stdClass();
$loop->self = $loop;
check(throws(fn() => dedup_encode($loop), RuntimeException::class), 'cycle');

check(throws(fn() => dedup_encode("\xc3"), RuntimeException::class), 'string not UTF-8');
check(throws(fn() => dedup_encode(["\xff" => 1]), RuntimeException::class), 'key not UTF-8');
check(throws(fn() => dedup_encode([1, STDIN]), TypeError::class), 'resource');
check(dedup_encode([1, 2]) === dedup_encode([1, 2]), 'usable after errors');

// Empty containers, and map keys shared by many maps, beyond the 256 slots of the key cache
// and evicted while a nested map is decoded.
check(dedup_decode(dedup_encode([])) === [], 'empty list');
check($same(dedup_decode(dedup_encode(new stdClass())), new stdClass()), 'empty map');
check(dedup_decode(dedup_encode((object) []), true) === [], 'empty map as array');
$rows = [];
for ($i = 0; $i < 300; $i++) {
    $row = [];
    for ($k = 0; $k < 300; $k += 7) {
        $row["k$k"] = ($k % 3) ? $i : ['k' . ($k + 1) => ["k$i" => $k], "k$k" => []];
    }
    $rows[] = $row;
}
$back = dedup_decode(dedup_encode($rows));
check($same($back, json_decode(json_encode($rows))), 'many shared keys as objects');
check(dedup_decode(dedup_encode($rows), true) === $rows, 'many shared keys as arrays');

// A key starting with NUL is no property name, as for json_decode.
$nul = dedup_encode(["\0a" => 1]);
check(dedup_decode($nul, true) === ["\0a" => 1], 'NUL key as array');
check(throws(fn() => dedup_decode($nul), RuntimeException::class), 'NUL key as object');
check(throws(fn() => dedup_decode(dedup_encode([[["\0a" => [1, 2]]]])), RuntimeException::class), 'nested NUL key');

check(throws(fn() => dedup_decode('garbage'), RuntimeException::class), 'garbage');
check(throws(fn() => dedup_decode(''), RuntimeException::class), 'empty');
$big = dedup_encode(range(1, 10000));
check(dedup_decode($big, false, 1 << 20) === range(1, 10000), 'within the limit');
check(throws(fn() => dedup_decode($big, false, 16), RuntimeException::class), 'over the limit');
check(throws(fn() => dedup_decode($big, false, -1), ValueError::class), 'negative limit');
for ($i = 0; $i < strlen($big); $i += 97) {
    $bad = $big;
    $bad[$i] = chr(ord($bad[$i]) ^ 0x55);
    try {
        dedup_decode($bad, false, 1 << 20);
    } catch (RuntimeException $e) {
    }
}

// The error paths free what they built: memory stays flat over repeated failures.
$cases = [fn() => dedup_decode($nul), fn() => dedup_encode([1, ['a' => [2, "\xff"]]]),
    fn() => dedup_encode(['a' => [1, Plain::One]]), fn() => dedup_decode(substr($big, 0, -3))];
for ($round = 0; $round < 2; $round++) {
    $before = memory_get_usage();
    for ($i = 0; $i < 2000; $i++) {
        foreach ($cases as $f) {
            try {
                $f();
            } catch (Throwable $e) {
            }
        }
    }
    unset($e);
}
check(memory_get_usage() === $before, 'no leak on error paths');
check(phpversion('dedup') === '0.4.0', 'module version');

// Messages written through the C API: bytes, a day, two roots, no roots.
check(dedup_decode(hex2bin('444455500100000001046300ff01')) === "\x00\xff\x01", 'bytes');
check(throws(fn() => dedup_decode(hex2bin('444455500100000002021112')), RuntimeException::class), 'two roots');
// Two roots, the first a list: the list is built, then freed; the result is unused.
try {
    dedup_decode(hex2bin('44445550010000000203711112'));
    check(false, 'list then int');
} catch (RuntimeException $e) {
    check($e->getMessage() === 'expected exactly one value', 'list then int');
}
check(throws(fn() => dedup_decode(hex2bin('44445550010000')), RuntimeException::class), 'no roots');

// Typed values. Messages written by the Python binding (level 4 off) or, at the edges, by the C
// API: decode gives DateTimeImmutable (UTC, or the fixed offset), int microseconds for a time of
// day, a string for a decimal.
$iso = fn($d) => $d instanceof DateTimeImmutable ? $d->format('Y-m-d\TH:i:s.uP') : $d;
$typed = [
    'ts' => ['44445550010000000109b08086aceab4aab106', '2026-12-15T10:30:45.123456+00:00'],
    'ts_neg' => ['44445550010000000104b0bf843d', '1969-12-31T23:59:59.500000+00:00'],
    'tstz' => ['4444555001000000010bb18086aceab4aab106f001', '2026-12-15T12:30:45.123456+02:00'],
    'tstz_neg' => ['4444555001000000010bb180e8a7bfb4aab1069305', '2026-12-15T05:00:00.000000-05:30'],
    'day' => ['44445550010000000104b284c502', '2026-12-15T00:00:00.000000+00:00'],
    'day_old' => ['44445550010000000104b2f3e457', '0001-01-01T00:00:00.000000+00:00'],
    'time' => ['44445550010000000107b3ffbfddeec102', 86399999999],
    'dec' => ['44445550010000000104c0c41302', '12.50'],
    'dec_neg' => ['44445550010000000103c00902', '-0.05'],
    'dec_int' => ['44445550010000000104c0c41300', '1250'],
    'dec_min' => ['44445550010000000113c1108000000000000000000000000000000000', '-170141183460469231731687303715884105728'],
    'dec_small' => ['44445550010000000103c0022e', '0.' . str_repeat('0', 45) . '1'],
    'dec_scale_1024' => ['44445550010000000104c0028008', '0.' . str_repeat('0', 1023) . '1'],
    'ts_max' => ['4444555001000000010bb0feffffffffffffffff01', '294247-01-10T04:00:54.775807+00:00'],
    'ts_min' => ['4444555001000000010bb0ffffffffffffffffff01', '-290308-12-21T19:59:05.224192+00:00'],
    'day_min' => ['44445550010000000106b2ffffffff0f', '-5877641-06-23T00:00:00.000000+00:00'],
    'tz_max' => ['44445550010000000104b100de5d', '1970-01-05T03:59:00.000000+99:59'],
    'tz_min' => ['44445550010000000104b100dd5d', '1969-12-27T20:01:00.000000-99:59'],
];
foreach ($typed as $name => [$hex, $want]) {
    $got = dedup_decode(hex2bin($hex));
    check($iso($got) === $want, "decode $name");
    check($iso(dedup_decode(hex2bin($hex), true)) === $want, "decode $name assoc");
    if ($name === 'day_min') {
        // Read back, but as a timestamp its microseconds do not fit in 64 bits: refused.
        check(throws(fn() => dedup_encode($got), RuntimeException::class), "encode $name");
        continue;
    }
    check($iso(dedup_decode(dedup_encode([$got]))[0]) === $want, "round trip $name");
}
// Outside what PHP can hold: a time of day past 24 h, an offset beyond DateTimeZone's +-99:59, a
// decimal scale over 1024 (its string would be as long as the scale).
foreach (['44445550010000000107b380c0ddeec102', '44445550010000000104b100e05d', '44445550010000000104c0028108'] as $hex) {
    check(throws(fn() => dedup_decode(hex2bin($hex)), RuntimeException::class), "decode edge $hex");
}

// Encode: any DateTimeInterface, offset 0 -> timestamp, otherwise timestamp with offset; the same
// bytes the Python binding writes.
$utc = new DateTimeZone('UTC');
check(dedup_encode(new DateTimeImmutable('2026-12-15 10:30:45.123456', $utc), false) === hex2bin($typed['ts'][0]), 'encode ts');
check(dedup_encode(new DateTime('1969-12-31 23:59:59.5', $utc), false) === hex2bin($typed['ts_neg'][0]), 'encode mutable');
check(dedup_encode(new DateTimeImmutable('2026-12-15 12:30:45.123456+02:00'), false) === hex2bin($typed['tstz'][0]), 'encode tstz');
check(dedup_encode(new DateTimeImmutable('2026-12-15 05:00:00-05:30'), false) === hex2bin($typed['tstz_neg'][0]), 'encode tstz negative');
check(dedup_encode(new DateTimeImmutable('2026-12-15 10:30:45.123456', new DateTimeZone('Europe/London')), false) === hex2bin($typed['ts'][0]), 'named zone at offset 0');
final class Stamp extends DateTimeImmutable {
}
check(dedup_encode(new Stamp('2026-12-15 10:30:45.123456', $utc), false) === hex2bin($typed['ts'][0]), 'subclass');
$rome = new DateTimeImmutable('2026-12-15 12:00:00', new DateTimeZone('Europe/Rome'));
$back = dedup_decode(dedup_encode(['at' => $rome]));
check($back->at->format('c') === '2026-12-15T12:00:00+01:00' && $back->at == $rome, 'named zone keeps the offset');
check(throws(fn() => dedup_encode(new DateTimeImmutable('1900-01-01', new DateTimeZone('Europe/Amsterdam'))), RuntimeException::class), 'offset with seconds');
check(throws(fn() => dedup_encode(new DateTimeImmutable('@9223372036855')), RuntimeException::class), 'beyond int64 microseconds');
check(dedup_decode(dedup_encode(new DateTimeImmutable('@9223372036854')))->getTimestamp() === 9223372036854, 'last whole second');
check(dedup_decode(dedup_encode(new DateTimeImmutable('@-9223372036854')))->getTimestamp() === -9223372036854, 'first whole second');

echo "php: ok\n";
