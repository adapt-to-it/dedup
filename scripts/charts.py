#!/usr/bin/env python3
"""Generate the README charts (docs/charts/*.svg) from bench_corpus.md.

Usage: python3 scripts/charts.py
Static SVG: no scripts, light/dark via prefers-color-scheme, transparent background.
"""
import math
import os
from collections import defaultdict

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "docs", "charts")

# Series in fixed order -> categorical slots 1..4 (validated palette).
SERIES = ["deDUP L4", "JSON+zstd", "JSON+gzip", "MessagePack"]
SHORT = {"semanticscholar-corpus": "semanticscholar"}

STYLE = """
.root { --text-primary:#191919; --text-secondary:#666666; --grid:#e5e5e5; --axis:#bdbdbd; --surface:#ffffff;
  --s1:#257de0; --s2:#f47230; --s3:#00b894; --s4:#f2a600; }
@media (prefers-color-scheme: dark) {
  .root { --text-primary:#efefef; --text-secondary:#9c9c9c; --grid:#333333; --axis:#555555; --surface:#0d1117;
    --s1:#338ced; --s2:#e76624; --s3:#00a888; --s4:#d28e05; }
}
text { font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif; fill: var(--text-primary); }
.t { font-size: 17px; font-weight: 600; }
.sub, .tick, .lab2 { font-size: 12px; fill: var(--text-secondary); }
.lab { font-size: 13px; }
.lab.total { font-weight: 600; }
.val { font-size: 11px; fill: var(--text-secondary); }
.leg { font-size: 13px; }
.grid { stroke: var(--grid); stroke-width: 1; }
.axis { stroke: var(--axis); stroke-width: 1; }
.sep { stroke: var(--axis); stroke-width: 1; stroke-dasharray: 3 3; }
"""


def load():
    rows = defaultdict(dict)
    for line in open(os.path.join(ROOT, "bench_corpus.md"), encoding="utf-8"):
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


def legend(x, y):
    out, cx = [], x
    for i, s in enumerate(SERIES):
        out.append(f'<rect x="{cx}" y="{y - 10}" width="12" height="12" rx="3" fill="var(--s{i + 1})"/>')
        out.append(f'<text class="leg" x="{cx + 18}" y="{y}">{s}</text>')
        cx += 18 + len(s) * 7.6 + 22
    return out


def svg(w, h, body, title):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}" '
            f'role="img" aria-label="{title}"><title>{title}</title><style>{STYLE}</style>'
            f'<g class="root">{"".join(body)}</g></svg>\n')


BAR, GAP, PAD = 7, 2, 14
GROUP = len(SERIES) * BAR + (len(SERIES) - 1) * GAP + PAD


def size_chart(rows, total, order):
    w, left, right, top = 900, 170, 60, 96
    plot = w - left - right
    groups = order + ["whole corpus"]
    h = top + GROUP * len(groups) + 8 + 46
    sx = lambda v: v / 100 * plot
    b = [f'<text class="t" x="0" y="22">Size relative to compact JSON (lower is better)</text>',
         f'<text class="sub" x="0" y="42">simdjson-data corpus, 14 documents · bars show % of the compact JSON size</text>']
    b += legend(0, 72)
    bottom = h - 46
    for v in range(0, 101, 20):
        x = left + sx(v)
        b.append(f'<line class="grid" x1="{x:.1f}" y1="{top - 6}" x2="{x:.1f}" y2="{bottom}"/>')
        b.append(f'<text class="tick" x="{x:.1f}" y="{bottom + 18}" text-anchor="middle">{v}%</text>')
    y = top
    for g in groups:
        if g == "whole corpus":
            y += 8
            b.append(f'<line class="sep" x1="0" y1="{y - PAD / 2 - 4:.1f}" x2="{w}" y2="{y - PAD / 2 - 4:.1f}"/>')
        data = total if g == "whole corpus" else rows[g]
        js = data["JSON"]["bytes"]
        cls = "lab total" if g == "whole corpus" else "lab"
        b.append(f'<text class="{cls}" x="{left - 10}" y="{y + GROUP / 2 - PAD / 2 + 4:.1f}" text-anchor="end">{SHORT.get(g, g)}</text>')
        for i, s in enumerate(SERIES):
            pct = 100 * data[s]["bytes"] / js
            by = y + i * (BAR + GAP)
            b.append(bar(left, by, sx(pct), BAR, f"s{i + 1}"))
            if i == 0:
                b.append(f'<text class="val" x="{left + sx(pct) + 5:.1f}" y="{by + BAR - 0.5:.1f}">{pct:.1f}%</text>')
        y += GROUP
    b.append(f'<line class="axis" x1="{left}" y1="{top - 6}" x2="{left}" y2="{bottom}"/>')
    b.append(f'<text class="sub" x="{w}" y="{h - 4}" text-anchor="end">Labels: deDUP L4. Full table in README §3.</text>')
    return svg(w, h, b, "Size relative to compact JSON per document: deDUP L4, JSON+zstd, JSON+gzip, MessagePack")


def time_chart(rows, total, order):
    w, left, gap_mid, right, top = 1000, 150, 56, 24, 112
    panel = (w - left - gap_mid - right) / 2
    groups = order + ["whole corpus"]
    h = top + GROUP * len(groups) + 8 + 46
    lo, hi = 0.01, 1000.0
    sx = lambda v: (math.log10(max(v, lo)) - math.log10(lo)) / (math.log10(hi) - math.log10(lo)) * panel
    b = ['<text class="t" x="0" y="22">Encode and decode time per document (lower is better)</text>',
         '<text class="sub" x="0" y="42">Milliseconds (ms), logarithmic scale · median of 5 runs · single thread, Apple M-series</text>']
    b += legend(0, 72)
    bottom = h - 46
    for p, (key, name) in enumerate((("enc", "encode"), ("dec", "decode"))):
        x0 = left + p * (panel + gap_mid)
        b.append(f'<text class="lab total" x="{x0}" y="{top - 14}">{name}</text>')
        for v in (0.01, 0.1, 1, 10, 100, 1000):
            x = x0 + sx(v)
            lab = f"{v:g}"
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
            for i, s in enumerate(SERIES):
                b.append(bar(x0, y + i * (BAR + GAP), sx(data[s][key]), BAR, f"s{i + 1}"))
            y += GROUP
        b.append(f'<line class="axis" x1="{x0}" y1="{top - 6}" x2="{x0}" y2="{bottom}"/>')
    b.append(f'<text class="sub" x="{w}" y="{h - 4}" text-anchor="end">Raw timings in bench_corpus.md.</text>')
    return svg(w, h, b, "Encode and decode time per document, log scale: deDUP L4, JSON+zstd, JSON+gzip, MessagePack")


def main():
    rows, total = load()
    order = sorted(rows, key=lambda d: rows[d]["deDUP L4"]["bytes"] / rows[d]["JSON"]["bytes"])
    os.makedirs(OUT, exist_ok=True)
    for name, text in (("size.svg", size_chart(rows, total, order)), ("time.svg", time_chart(rows, total, order))):
        with open(os.path.join(OUT, name), "w", encoding="utf-8") as f:
            f.write(text)
        print(os.path.join("docs", "charts", name))


if __name__ == "__main__":
    main()
