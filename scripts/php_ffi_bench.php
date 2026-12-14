<?php
// Benchmark: PHP values in memory -> deDUP L4 through FFI on the C binding: one call per event,
// or json_encode plus one dd_encode_json call. With the native extension loaded
// (php -d extension=target/phpext/dedup.so) it also times dedup_encode and dedup_decode.
// All paths must write the same bytes.
// Usage: php scripts/php_ffi_bench.php <libdedup_c> <corpus dir> [runs]
ini_set('memory_limit', '-1');
[$lib, $dir, $runs] = [$argv[1], $argv[2], (int)($argv[3] ?? 5)];

const CDEF = <<<'C'
typedef struct dd_writer dd_writer;
typedef struct dd_reader dd_reader;
dd_writer *dd_writer_new(void);
void dd_writer_free(dd_writer *w);
int dd_null(dd_writer *w);
int dd_bool(dd_writer *w, int value);
int dd_int(dd_writer *w, int64_t value);
int dd_float(dd_writer *w, double value);
int dd_str(dd_writer *w, const char *s, size_t len);
int dd_list_begin(dd_writer *w);
int dd_list_end(dd_writer *w);
int dd_map_begin(dd_writer *w);
int dd_key(dd_writer *w, const char *k, size_t len);
int dd_map_end(dd_writer *w);
int dd_writer_finish(dd_writer *w, int level4, uint8_t **out, size_t *out_len);
void dd_buf_free(uint8_t *buf, size_t len);
int dd_encode_json(const char *json, size_t len, int level4, uint8_t **out, size_t *out_len);
int dd_reader_new(const uint8_t *data, size_t len, dd_reader **out);
void dd_reader_free(dd_reader *r);
C;

$t = hrtime(true);
$ffi = FFI::cdef(CDEF, $lib);
$cdefMs = (hrtime(true) - $t) / 1e6;

// Emits one value as events; returns the OR of the return codes (0 = all DD_OK).
function emit(FFI $f, $w, $v): int {
    if (is_string($v)) return $f->dd_str($w, $v, strlen($v));
    if (is_int($v)) return $f->dd_int($w, $v);
    if (is_float($v)) return $f->dd_float($w, $v);
    if (is_bool($v)) return $f->dd_bool($w, $v ? 1 : 0);
    if ($v === null) return $f->dd_null($w);
    if (is_array($v)) {
        $e = $f->dd_list_begin($w);
        foreach ($v as $x) $e |= emit($f, $w, $x);
        return $e | $f->dd_list_end($w);
    }
    $e = $f->dd_map_begin($w);
    foreach ($v as $k => $x) { $k = (string)$k; $e |= $f->dd_key($w, $k, strlen($k)) | emit($f, $w, $x); }
    return $e | $f->dd_map_end($w);
}

// Same traversal without FFI: returns the number of calls emit() makes.
function walk($v): int {
    if (is_string($v) || is_int($v) || is_float($v) || is_bool($v) || $v === null) return 1;
    $n = 2;
    if (is_array($v)) { foreach ($v as $x) $n += walk($x); return $n; }
    foreach ($v as $k => $x) { $k = (string)$k; $n += 1 + walk($x); }
    return $n;
}

function median(array $a): float { sort($a); return $a[intdiv(count($a), 2)]; }

echo "FFI::cdef: " . number_format($cdefMs, 2) . " ms\n\n";
echo "| dataset | chiamate FFI | json_encode ms | visita PHP ms | eventi FFI ms | finish L4 ms | totale eventi ms | × | json_encode + dd_encode_json ms | × | byte L4 |\n|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|\n";
$sum = array_fill(0, 7, 0);
$ext = function_exists('dedup_encode');
$extRows = [];
foreach (glob("$dir/*json") as $path) {
    $raw = file_get_contents($path);
    $data = str_ends_with($path, '.ndjson')
        ? array_map('json_decode', array_filter(explode("\n", $raw), 'strlen'))
        : json_decode($raw);
    $calls = walk($data);
    $tj = $tw = $te = $tf = $tb = $tx = $txd = $tjd = [];
    for ($i = 0; $i < $runs; $i++) {
        $t = hrtime(true); json_encode($data, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE); $tj[] = hrtime(true) - $t;
        $t = hrtime(true); walk($data); $tw[] = hrtime(true) - $t;
        $w = $ffi->dd_writer_new();
        $out = $ffi->new('uint8_t*'); $len = $ffi->new('size_t');
        $t = hrtime(true); $rc = emit($ffi, $w, $data); $te[] = hrtime(true) - $t;
        $t = hrtime(true); $rc |= $ffi->dd_writer_finish($w, 1, FFI::addr($out), FFI::addr($len)); $tf[] = hrtime(true) - $t;
        if ($rc !== 0) { fwrite(STDERR, basename($path) . ": error $rc\n"); exit(1); }
        $bytes = $len->cdata;
        $out2 = $ffi->new('uint8_t*'); $len2 = $ffi->new('size_t');
        $t = hrtime(true);
        $js = json_encode($data, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_PRESERVE_ZERO_FRACTION);
        $rc = $ffi->dd_encode_json($js, strlen($js), 1, FFI::addr($out2), FFI::addr($len2));
        $tb[] = hrtime(true) - $t;
        if ($rc !== 0 || FFI::string($out2, $len2->cdata) !== FFI::string($out, $bytes)) { fwrite(STDERR, basename($path) . ": dd_encode_json differs ($rc)\n"); exit(1); }
        $ffi->dd_buf_free($out2, $len2->cdata);
        if ($ext) {
            $t = hrtime(true); $bin = dedup_encode($data, true, false); $tx[] = hrtime(true) - $t;
            if ($bin !== FFI::string($out, $bytes)) { fwrite(STDERR, basename($path) . ": dedup_encode differs\n"); exit(1); }
            $t = hrtime(true); $back = dedup_decode($bin); $txd[] = hrtime(true) - $t;
            $t = hrtime(true); $jback = json_decode($js); $tjd[] = hrtime(true) - $t;
            if (serialize($back) !== serialize($jback)) { fwrite(STDERR, basename($path) . ": dedup_decode differs\n"); exit(1); }
            unset($back, $jback);
        }
        $r = $ffi->new('dd_reader*');
        if ($ffi->dd_reader_new($out, $bytes, FFI::addr($r)) !== 0) { fwrite(STDERR, basename($path) . ": output does not decode\n"); exit(1); }
        $ffi->dd_reader_free($r); $ffi->dd_buf_free($out, $bytes); $ffi->dd_writer_free($w);
    }
    $row = [$calls, median($tj) / 1e6, median($tw) / 1e6, median($te) / 1e6, median($tf) / 1e6, $bytes, median($tb) / 1e6];
    foreach ($row as $i => $x) $sum[$i] += $x;
    $p = fn(array $r, string $n) => printf("| %s | %d | %.2f | %.2f | %.2f | %.2f | %.2f | %.1f | %.2f | %.1f | %d |\n",
        $n, $r[0], $r[1], $r[2], $r[3], $r[4], $r[3] + $r[4], ($r[3] + $r[4]) / $r[1], $r[6], $r[6] / $r[1], $r[5]);
    $p($row, pathinfo($path, PATHINFO_FILENAME));
    if ($ext) $extRows[pathinfo($path, PATHINFO_FILENAME)] = [$row[1], $row[3] + $row[4], $row[6], median($tx) / 1e6, median($tjd) / 1e6, median($txd) / 1e6];
}
$p($sum, '**totale**');
if ($ext) {
    echo "\n| dataset | json_encode ms | eventi FFI ms | dd_encode_json ms | dedup_encode ms | × json_encode | json_decode ms | dedup_decode ms | × json_decode |\n|---|--:|--:|--:|--:|--:|--:|--:|--:|\n";
    $tot = array_fill(0, 6, 0);
    $q = fn(array $r, string $n) => printf("| %s | %.2f | %.2f | %.2f | %.2f | %.1f | %.2f | %.2f | %.1f |\n", $n, $r[0], $r[1], $r[2], $r[3], $r[3] / $r[0], $r[4], $r[5], $r[5] / $r[4]);
    foreach ($extRows as $n => $r) { $q($r, $n); foreach ($r as $i => $x) $tot[$i] += $x; }
    $q($tot, '**totale**');
}
