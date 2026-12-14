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

$x = 1;
$refs = [&$x, 2];
check(dedup_encode($refs) === dedup_encode([1, 2]), 'references');

$deep = [];
for ($i = 0; $i < 100; $i++) {
    $deep = [$deep];
}
check(dedup_decode(dedup_encode($deep)) === $deep, 'depth 100');
for ($i = 0; $i < 500; $i++) {
    $deep = [$deep];
}
check(throws(fn() => dedup_encode($deep), RuntimeException::class), 'depth 600');
$loop = new stdClass();
$loop->self = $loop;
check(throws(fn() => dedup_encode($loop), RuntimeException::class), 'cycle');

check(throws(fn() => dedup_encode("\xc3"), RuntimeException::class), 'string not UTF-8');
check(throws(fn() => dedup_encode(["\xff" => 1]), RuntimeException::class), 'key not UTF-8');
check(throws(fn() => dedup_encode([1, STDIN]), TypeError::class), 'resource');
check(dedup_encode([1, 2]) === dedup_encode([1, 2]), 'usable after errors');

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

// Messages written through the C API: bytes, a day, two roots, no roots.
check(dedup_decode(hex2bin('444455500100000001046300ff01')) === "\x00\xff\x01", 'bytes');
check(throws(fn() => dedup_decode(hex2bin('44445550010000000104b2f0a802')), RuntimeException::class), 'day');
check(throws(fn() => dedup_decode(hex2bin('444455500100000002021112')), RuntimeException::class), 'two roots');
check(throws(fn() => dedup_decode(hex2bin('44445550010000')), RuntimeException::class), 'no roots');

echo "php: ok\n";
