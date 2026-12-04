# deDUP benchmark

N = 10000 records per dataset, timings are the median of 5 run(s).

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| users | JSON | 2016046 | 100.0% | 2.60 | 22.55 |
| users | JSON+gzip | 248553 | 12.3% | 79.08 | 26.30 |
| users | JSON+zstd | 319195 | 15.8% | 7.15 | 24.50 |
| users | MessagePack | 1634816 | 81.1% | 2.06 | 20.39 |
| users | deDUP | 435061 | 21.6% | 23.12 | 6.74 |
| users | deDUP+zstd | 217002 | 10.8% | 37.75 | 16.59 |
| orders | JSON | 3917112 | 100.0% | 6.26 | 58.43 |
| orders | JSON+gzip | 590999 | 15.1% | 159.58 | 66.00 |
| orders | JSON+zstd | 679880 | 17.4% | 15.77 | 68.25 |
| orders | MessagePack | 3227701 | 82.4% | 4.62 | 171.74 |
| orders | deDUP | 928528 | 23.7% | 103.85 | 42.85 |
| orders | deDUP+zstd | 561439 | 14.3% | 97.43 | 41.54 |
| logs | JSON | 1065231 | 100.0% | 1.30 | 16.31 |
| logs | JSON+gzip | 158861 | 14.9% | 40.80 | 13.88 |
| logs | JSON+zstd | 182188 | 17.1% | 6.64 | 15.10 |
| logs | MessagePack | 898628 | 84.4% | 1.90 | 10.21 |
| logs | deDUP | 281254 | 26.4% | 45.57 | 31.94 |
| logs | deDUP+zstd | 141474 | 13.3% | 43.20 | 4.66 |
