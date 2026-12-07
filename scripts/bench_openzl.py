#!/usr/bin/env python3
"""OpenZL on the simdjson-data corpus, on the same compact JSON as bench_corpus.md. Writes bench_openzl.md.

Usage: python3 scripts/bench_openzl.py ZLI DUMP
  ZLI:  the OpenZL CLI (zli), built from a release tag
  DUMP: output of `cargo run --release --example bench -- --corpus corpus --dump-json DUMP`
OpenZL has no JSON parser, so JSON goes through its generic graph (profile "serial"), untrained or
trained. Times come from `zli benchmark` (mean of ITERS iterations) plus the serde_json serialize and
parse times of the JSON row of bench_corpus.md / bench_corpus_small.md, as for the other JSON baselines.
"""
import csv, os, re, subprocess, sys, tempfile, time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ITERS = 5

def rows(md):  # {(dataset, format): (bytes, encode ms, decode ms)}
    out = {}
    for line in open(os.path.join(ROOT, md)):
        c = [x.strip() for x in line.strip().strip("|").split("|")]
        if len(c) == 6 and c[2].isdigit():
            out[(c[0], c[1])] = (int(c[2]), float(c[4]), float(c[5]))
    return out

def zli(*args):
    subprocess.run([ZLI, *args], check=True, capture_output=True)

def bench(target, *compressor):  # (compressed bytes, compress ms, decompress ms), summed over files
    with tempfile.NamedTemporaryFile(suffix=".csv") as f:
        zli("benchmark", *compressor, "-n", str(ITERS), "--output-csv", f.name, target)
        lines = list(csv.DictReader(open(f.name)))
    return (sum(int(r["compressedSize"]) for r in lines), sum(float(r["ctimeMs"]) for r in lines) / ITERS,
            sum(float(r["dtimeMs"]) for r in lines) / ITERS)

def train(target, out):  # seconds
    t = time.monotonic()
    zli("train", "--profile", "serial", target, "-o", out, "-f")
    return time.monotonic() - t

def line(*cells):
    return "| " + " | ".join(str(c) for c in cells) + " |\n"

def pct(b, base):
    return f"{100 * b / base:.1f}%"

ZLI, DUMP = sys.argv[1], sys.argv[2]
version = subprocess.run([ZLI, "--version"], capture_output=True, text=True).stdout.strip() or "unknown"
corpus, small = rows("bench_corpus.md"), rows("bench_corpus_small.md")
md = ("# OpenZL on the simdjson-data corpus\n\n"
      f"OpenZL CLI `{version}`, mean of {ITERS} iterations; encode and decode include serde_json, as for the other "
      "JSON rows of [bench_corpus.md](bench_corpus.md), from which the JSON, Brotli-11 and deDUP L4 columns are copied. "
      "OpenZL has no JSON parser: JSON goes through its generic graph (profile `serial`). *Trained* is trained on the "
      "document itself, which favours OpenZL; the training time is not in the encode time.\n\n")
md += line("document", "JSON", "OpenZL", "OpenZL trained", "Brotli-11", "deDUP L4", "smaller (bytes)",
           "OpenZL trained enc ms", "dec ms", "training s", "deDUP L4 enc ms", "dec ms")
md += line(*["---"] + ["--:"] * 5 + ["---"] + ["--:"] * 5)
tot = [0] * 10
wins = 0
with tempfile.TemporaryDirectory() as tmp:
    corpus_names = sorted(x for x in os.listdir(DUMP) if x.endswith(".json"))
    for f in corpus_names:
        name, path = f[:-5], os.path.join(DUMP, f)
        j, je, jd = corpus[(name, "JSON")]
        plain = bench(path, "--profile", "serial")
        model = os.path.join(tmp, name + ".zli")
        secs = train(path, model)
        tr = bench(path, "--compressor", model)
        br, dd = corpus[(name, "JSON+brotli-11")][0], corpus[(name, "deDUP L4")]
        vals = [j, plain[0], tr[0], br, dd[0], je + tr[1], jd + tr[2], secs, dd[1], dd[2]]
        wins += dd[0] < tr[0]
        smaller = f"deDUP L4 ({dd[0]} < {tr[0]})" if dd[0] < tr[0] else f"OpenZL ({tr[0]} <= {dd[0]})"
        md += line(name, j, pct(plain[0], j), pct(tr[0], j), pct(br, j), pct(dd[0], j), smaller,
                   f"{vals[5]:.1f}", f"{vals[6]:.1f}", f"{secs:.1f}", dd[1], dd[2])
        tot = [a + b for a, b in zip(tot, vals)]
    md += line("**whole corpus**", tot[0], pct(tot[1], tot[0]), pct(tot[2], tot[0]), pct(tot[3], tot[0]),
               pct(tot[4], tot[0]), f"deDUP L4 on {wins} of {len(corpus_names)}", f"{tot[5]:.1f}", f"{tot[6]:.1f}", f"{tot[7]:.1f}", f"{tot[8]:.1f}", f"{tot[9]:.1f}")

    md += ("\n## Small messages\n\nSame split as [bench_corpus_small.md](bench_corpus_small.md): OpenZL is trained on "
           "the even records and measured on the odd ones, like the zstd dictionary; the trained compressor is not counted.\n\n")
    md += line("dataset", "JSON", "OpenZL", "OpenZL trained", "JSON+zstd-19+dict", "deDUP L4", "OpenZL trained enc ms", "dec ms")
    md += line(*["---"] + ["--:"] * 7)
    for name in sorted(os.listdir(os.path.join(DUMP, "small"))):
        d = os.path.join(DUMP, "small", name)
        j, je, jd = small[(name, "JSON")]
        plain = bench(os.path.join(d, "test"), "--profile", "serial")
        model = os.path.join(tmp, name + "-small.zli")
        train(os.path.join(d, "train"), model)
        tr = bench(os.path.join(d, "test"), "--compressor", model)
        md += line(name, j, pct(plain[0], j), pct(tr[0], j), pct(small[(name, "JSON+zstd-19+dict")][0], j),
                   pct(small[(name, "deDUP L4")][0], j), f"{je + tr[1]:.1f}", f"{jd + tr[2]:.1f}")

open(os.path.join(ROOT, "bench_openzl.md"), "w").write(md)
print(md)
