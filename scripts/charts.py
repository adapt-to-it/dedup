#!/usr/bin/env python3
"""Generate the README charts (docs/charts/*.svg) from bench_corpus.md, bench_corpus_small.md and
bench_jsonl.md.

Usage: python3 scripts/charts.py
Static SVG: no scripts, light/dark via prefers-color-scheme, transparent background.
"""
import math
import os
from collections import defaultdict

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "docs", "charts")

# Series -> categorical slot (validated palette). A format keeps its slot in every chart; the order
# of each list is the order of the bars, validated on adjacent pairs in both modes.
SERIES = [("deDUP L4", 1), ("JSON+zstd", 2), ("JSON+gzip", 3), ("MessagePack", 4),
          ("JSON+zstd-19", 5), ("JSON+brotli-11", 6), ("MessagePack+zstd-19", 7)]
SMALL = [("MessagePack", 4), ("JSON+zstd-19", 5), ("JSON+brotli-11", 6), ("deDUP L4", 1),
         ("JSON+zstd-19+dict", 8)]
JSONL = [("deDUP L4", 1), ("deDUP max", 8), ("zstd-3", 2), ("zstd-19 long", 5), ("brotli-11", 6),
         ("xz -9e", 3), ("Aqueous -9", 7)]
SHORT = {"semanticscholar-corpus": "semanticscholar", "gharchive": "GH Archive",
         "amazon_reviews": "Amazon reviews", "amazon_meta": "Amazon products"}

STYLE = """
.root { --text-primary:#191919; --text-secondary:#666666; --grid:#e5e5e5; --axis:#bdbdbd; --surface:#ffffff;
  --s1:#257de0; --s2:#f47230; --s3:#00b894; --s4:#f2a600; --s5:#ee7fac; --s6:#008a17; --s7:#6a4ce2; --s8:#ec4647; }
@media (prefers-color-scheme: dark) {
  .root { --text-primary:#efefef; --text-secondary:#9c9c9c; --grid:#333333; --axis:#555555; --surface:#0d1117;
    --s1:#338ced; --s2:#e76624; --s3:#00a888; --s4:#d28e05; --s5:#e24d8b; --s6:#0aac23; --s7:#9887ef; --s8:#eb6263; }
}
text { font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif; fill: var(--text-primary); }
.t { font-size: 17px; font-weight: 600; }
.sub, .tick, .lab2 { font-size: 12px; fill: var(--text-secondary); }
.lab { font-size: 13px; }
.lab.total { font-weight: 600; }
.val { font-size: 10px; fill: var(--text-secondary); paint-order: stroke; stroke: var(--surface); stroke-width: 3px; }
.val.own { font-weight: 600; fill: var(--text-primary); }
.leg { font-size: 13px; }
.grid { stroke: var(--grid); stroke-width: 1; }
.axis { stroke: var(--axis); stroke-width: 1; }
.sep { stroke: var(--axis); stroke-width: 1; stroke-dasharray: 3 3; }
"""


def load(name):
    rows = defaultdict(dict)
    for line in open(os.path.join(ROOT, name), encoding="utf-8"):
        if not line.startswith("| ") or "dataset" in line:
            continue
        c = [x.strip() for x in line.strip().strip("|").split("|")]
        rows[c[0]][c[1]] = {"bytes": int(c[2]), "enc": float(c[4]), "dec": float(c[5])}
    total = {}
    for fmt in rows[next(iter(rows))]:
        total[fmt] = {k: sum(r[fmt][k] for r in rows.values()) for k in ("bytes", "enc", "dec")}
    return rows, total


def bar(x0, y, length, h, cls):
    """Horizontal bar anchored at x0, rounded (r=3) only at the data end."""
    if length <= 0:
        return ""
    r = min(3, h / 2, length)
    x1 = x0 + length
    return (f'<path fill="var(--{cls})" d="M{x0:.1f},{y:.1f}H{x1 - r:.1f}'
            f'Q{x1:.1f},{y:.1f} {x1:.1f},{y + r:.1f}V{y + h - r:.1f}'
            f'Q{x1:.1f},{y + h:.1f} {x1 - r:.1f},{y + h:.1f}H{x0:.1f}Z"/>')


LEG_ROW = 22


def legend(x, y, series, w):
    """Legend entries from (x, y), wrapped at width `w`; returns the elements and the row count."""
    out, cx, n = [], x, 1
    for s, slot in series:
        width = 18 + len(s) * 7.6 + 22
        if cx > x and cx + width - 22 > w:
            cx, y, n = x, y + LEG_ROW, n + 1
        out.append(f'<rect x="{cx}" y="{y - 10}" width="12" height="12" rx="3" fill="var(--s{slot})"/>')
        out.append(f'<text class="leg" x="{cx + 18}" y="{y}">{s}</text>')
        cx += width
    return out, n


def svg(w, h, body, title):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}" '
            f'role="img" aria-label="{title}"><title>{title}</title><style>{STYLE}</style>'
            f'<g class="root">{"".join(body)}</g></svg>\n')


BAR, GAP, PAD = 9, 3, 14


def val(x, y, s, text):
    """Small label after a bar: value and format name; deDUP in bold."""
    cls = "val own" if s.startswith("deDUP") else "val"
    return f'<text class="{cls}" x="{x + 5:.1f}" y="{y + BAR - 1:.1f}">{text} {s}</text>'


def size_chart(rows, total, order, series, last, sub, note, title):
    """Bars in % of the compact JSON size: one group per dataset, then the group `last` with the totals."""
    w, left, right = 960, 170, 150
    plot = w - left - right
    GROUP = len(series) * BAR + (len(series) - 1) * GAP + PAD
    groups = order + [last]
    leg, nleg = legend(0, 72, series, w)
    top = 96 + LEG_ROW * (nleg - 1)
    h = top + GROUP * len(groups) + 8 + 46
    sx = lambda v: v / 100 * plot
    b = [f'<text class="t" x="0" y="22">Size relative to compact JSON (lower is better)</text>',
         f'<text class="sub" x="0" y="42">{sub}</text>']
    b += leg
    bottom = h - 46
    for v in range(0, 101, 20):
        x = left + sx(v)
        b.append(f'<line class="grid" x1="{x:.1f}" y1="{top - 6}" x2="{x:.1f}" y2="{bottom}"/>')
        b.append(f'<text class="tick" x="{x:.1f}" y="{bottom + 18}" text-anchor="middle">{v}%</text>')
    y = top
    for g in groups:
        if g == last:
            y += 8
            b.append(f'<line class="sep" x1="0" y1="{y - PAD / 2 - 4:.1f}" x2="{w}" y2="{y - PAD / 2 - 4:.1f}"/>')
        data = total if g == last else rows[g]
        js = data["JSON"]["bytes"]
        cls = "lab total" if g == last else "lab"
        b.append(f'<text class="{cls}" x="{left - 10}" y="{y + GROUP / 2 - PAD / 2 + 4:.1f}" text-anchor="end">{SHORT.get(g, g)}</text>')
        pcts = sorted((100 * data[s]["bytes"] / js, s, slot) for s, slot in series)
        for i, (pct, s, slot) in enumerate(pcts):
            by = y + i * (BAR + GAP)
            b.append(bar(left, by, sx(pct), BAR, f"s{slot}"))
            b.append(val(left + sx(pct), by, s, f"{pct:.1f}%"))
        y += GROUP
    b.append(f'<line class="axis" x1="{left}" y1="{top - 6}" x2="{left}" y2="{bottom}"/>')
    b.append(f'<text class="sub" x="{w}" y="{h - 4}" text-anchor="end">{note}</text>')
    return svg(w, h, b, title + ": " + ", ".join(s for s, _ in series))


def ms(v):
    """Milliseconds with the precision the bar can carry: 0.42, 3.7, 158."""
    return f"{v:.2f} ms" if v < 1 else f"{v:.1f} ms" if v < 100 else f"{v:.0f} ms"


def time_chart(rows, total, order, series):
    w, left, gap_mid, right = 1100, 150, 130, 24
    panel = (w - left - gap_mid - right) / 2
    GROUP = len(series) * BAR + (len(series) - 1) * GAP + PAD
    groups = order + ["whole corpus"]
    leg, nleg = legend(0, 72, series, w)
    top = 112 + LEG_ROW * (nleg - 1)
    h = top + GROUP * len(groups) + 8 + 46
    lo, hi = 0.01, 100000.0
    sx = lambda v: (math.log10(max(v, lo)) - math.log10(lo)) / (math.log10(hi) - math.log10(lo)) * panel
    b = ['<text class="t" x="0" y="22">Encode and decode time per document (lower is better)</text>',
         '<text class="sub" x="0" y="42">Milliseconds (ms), logarithmic scale · median of 5 runs · single thread, Apple M-series</text>']
    b += leg
    bottom = h - 46
    for p, (key, name) in enumerate((("enc", "encode"), ("dec", "decode"))):
        x0 = left + p * (panel + gap_mid)
        b.append(f'<text class="lab total" x="{x0}" y="{top - 14}">{name}</text>')
        for v in (0.01, 0.1, 1, 10, 100, 1000, 10000, 100000):
            x = x0 + sx(v)
            lab = f"{v:g}" if v < 10000 else f"{v // 1000:g}k"
            b.append(f'<line class="grid" x1="{x:.1f}" y1="{top - 6}" x2="{x:.1f}" y2="{bottom}"/>')
            b.append(f'<text class="tick" x="{x:.1f}" y="{bottom + 18}" text-anchor="middle">{lab}</text>')
        y = top
        for g in groups:
            if g == "whole corpus":
                y += 8
                if p == 0:
                    b.append(f'<line class="sep" x1="0" y1="{y - PAD / 2 - 4:.1f}" x2="{w}" y2="{y - PAD / 2 - 4:.1f}"/>')
            data = total if g == "whole corpus" else rows[g]
            if p == 0:
                cls = "lab total" if g == "whole corpus" else "lab"
                b.append(f'<text class="{cls}" x="{left - 10}" y="{y + GROUP / 2 - PAD / 2 + 4:.1f}" text-anchor="end">{SHORT.get(g, g)}</text>')
            for i, (t, s, slot) in enumerate(sorted((data[s][key], s, slot) for s, slot in series)):
                by = y + i * (BAR + GAP)
                b.append(bar(x0, by, sx(t), BAR, f"s{slot}"))
                b.append(val(x0 + sx(t), by, s, ms(t)))
            y += GROUP
        b.append(f'<line class="axis" x1="{x0}" y1="{top - 6}" x2="{x0}" y2="{bottom}"/>')
    b.append(f'<text class="sub" x="{w}" y="{h - 4}" text-anchor="end">Bars sorted from fastest to slowest in each group. Raw timings in bench_corpus.md.</text>')
    return svg(w, h, b, "Encode and decode time per document, log scale: " + ", ".join(s for s, _ in series))


def load_jsonl(name):
    """bench_jsonl.md: per dataset, the JSON size in MB and per tool (% of it, encode seconds)."""
    rows, head = {}, None
    for line in open(os.path.join(ROOT, name), encoding="utf-8"):
        c = [x.strip().replace("**", "") for x in line.strip().strip("|").split("|")]
        if c[0] == "dataset":
            head = c
        elif head and line.startswith("| ") and not c[0].startswith("-"):
            rows[c[0]] = {"JSON": float(c[1].split()[0])}
            for tool, cell in zip(head[2:], c[2:]):
                pct, sec = cell.split()
                rows[c[0]][tool] = (float(pct.rstrip("%")), float(sec.strip("()")))
    return rows


def jsonl_chart(rows, order, series):
    """Two panels per dataset: size in % of the compact text (linear) and encode time (log)."""
    w, left, gap_mid, right = 1100, 150, 130, 24
    panel = (w - left - gap_mid - right) / 2
    GROUP = len(series) * BAR + (len(series) - 1) * GAP + PAD
    leg, nleg = legend(0, 72, series, w)
    top = 112 + LEG_ROW * (nleg - 1)
    h = top + GROUP * len(order) + 46
    lo, hi = 0.1, 10000.0
    scales = (
        ("size, % of the compact JSON Lines text", 0, lambda v: v / 35 * panel,
         [(v, f"{v}%") for v in range(0, 36, 5)], lambda v: f"{v:.2f}%"),
        ("encode time, seconds (log scale)", 1,
         lambda v: (math.log10(max(v, lo)) - math.log10(lo)) / (math.log10(hi) - math.log10(lo)) * panel,
         [(v, f"{v:g}") for v in (0.1, 1, 10, 100, 1000, 10000)], lambda v: f"{v:.1f} s" if v < 100 else f"{v:.0f} s"),
    )
    b = ['<text class="t" x="0" y="22">Large JSON Lines files: size and encode time (lower is better)</text>',
         '<text class="sub" x="0" y="42">Three files of 200–310 MB · single thread, Apple M-series · '
         'deDUP max = level 4 with optimal LZ parsing, same format and decoder</text>']
    b += leg
    bottom = h - 46
    for name, k, sx, ticks, fmt in scales:
        x0 = left + k * (panel + gap_mid)
        b.append(f'<text class="lab total" x="{x0}" y="{top - 14}">{name}</text>')
        for v, lab in ticks:
            x = x0 + sx(v)
            b.append(f'<line class="grid" x1="{x:.1f}" y1="{top - 6}" x2="{x:.1f}" y2="{bottom}"/>')
            b.append(f'<text class="tick" x="{x:.1f}" y="{bottom + 18}" text-anchor="middle">{lab}</text>')
        y = top
        for g in order:
            if k == 0:
                b.append(f'<text class="lab" x="{left - 10}" y="{y + GROUP / 2 - PAD / 2 - 4:.1f}" text-anchor="end">{SHORT.get(g, g)}</text>')
                b.append(f'<text class="lab2" x="{left - 10}" y="{y + GROUP / 2 - PAD / 2 + 12:.1f}" text-anchor="end">{rows[g]["JSON"]:.0f} MB</text>')
            for i, (v, s, slot) in enumerate(sorted((rows[g][s][k], s, slot) for s, slot in series)):
                by = y + i * (BAR + GAP)
                b.append(bar(x0, by, sx(v), BAR, f"s{slot}"))
                b.append(val(x0 + sx(v), by, s, fmt(v)))
            y += GROUP
        b.append(f'<line class="axis" x1="{x0}" y1="{top - 6}" x2="{x0}" y2="{bottom}"/>')
    b.append(f'<text class="sub" x="{w}" y="{h - 4}" text-anchor="end">Bars sorted from smallest to largest in each group. '
             'Full table, with zstd-19, brotli and Aqueous defaults, in bench_jsonl.md.</text>')
    return svg(w, h, b, "Size and encode time on large JSON Lines files: " + ", ".join(s for s, _ in series))


def main():
    ratio = lambda rows: lambda d: rows[d]["deDUP L4"]["bytes"] / rows[d]["JSON"]["bytes"]
    rows, total = load("bench_corpus.md")
    order = sorted(rows, key=ratio(rows))
    small, small_total = load("bench_corpus_small.md")
    jsonl = load_jsonl("bench_jsonl.md")
    charts = (
        ("size.svg", size_chart(
            rows, total, order, SERIES, "whole corpus",
            "simdjson-data corpus, 14 documents · bars show % of the compact JSON size",
            "Bars sorted from smallest to largest in each group. Full table in README §3.", "Size relative to compact JSON per document")),
        ("time.svg", time_chart(rows, total, sorted(rows, key=lambda d: rows[d]["deDUP L4"]["enc"]), SERIES)),
        ("small.svg", size_chart(
            small, small_total, sorted(small, key=ratio(small)), SMALL, "all records",
            "One record per message, six datasets · bars show % of the compact JSON size · "
            "+dict needs a dictionary shared in advance",
            "Bars sorted from smallest to largest in each group. Full table in README §3.", "Size of single-record messages relative to compact JSON")),
        ("jsonl.svg", jsonl_chart(jsonl, sorted(jsonl, key=lambda d: jsonl[d]["deDUP L4"][0]), JSONL)),
    )
    os.makedirs(OUT, exist_ok=True)
    for name, text in charts:
        with open(os.path.join(OUT, name), "w", encoding="utf-8") as f:
            f.write(text)
        print(os.path.join("docs", "charts", name))


if __name__ == "__main__":
    main()
