# deDUP benchmark

N = 10000 records per dataset, timings are the median of 5 run(s).

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| users | JSON | 2016046 | 100.0% | 2.32 | 15.02 |
| users | JSON+gzip | 248553 | 12.3% | 21.60 | 17.59 |
| users | JSON+zstd | 319195 | 15.8% | 6.16 | 16.13 |
| users | MessagePack | 1634816 | 81.1% | 1.79 | 13.16 |
| users | deDUP | 405080 | 20.1% | 15.04 | 4.12 |
| users | deDUP+zstd | 213194 | 10.6% | 16.77 | 4.63 |
| users | deDUP L4 | 169300 | 8.4% | 12.55 | 5.33 |
| users | deDUP L4+zstd | 169312 | 8.4% | 13.10 | 5.38 |
| orders | JSON | 3917112 | 100.0% | 5.80 | 36.92 |
| orders | JSON+gzip | 590999 | 15.1% | 58.55 | 44.19 |
| orders | JSON+zstd | 679880 | 17.4% | 14.96 | 41.00 |
| orders | MessagePack | 3227701 | 82.4% | 4.15 | 33.31 |
| orders | deDUP | 827444 | 21.1% | 28.28 | 8.01 |
| orders | deDUP+zstd | 544959 | 13.9% | 38.99 | 9.79 |
| orders | deDUP L4 | 375900 | 9.6% | 25.87 | 13.60 |
| orders | deDUP L4+zstd | 375915 | 9.6% | 32.04 | 13.25 |
| logs | JSON | 1065231 | 100.0% | 1.12 | 7.69 |
| logs | JSON+gzip | 158861 | 14.9% | 13.93 | 9.40 |
| logs | JSON+zstd | 182188 | 17.1% | 3.59 | 8.69 |
| logs | MessagePack | 898628 | 84.4% | 0.95 | 7.08 |
| logs | deDUP | 281254 | 26.4% | 20.12 | 2.63 |
| logs | deDUP+zstd | 141474 | 13.3% | 15.85 | 2.96 |
| logs | deDUP L4 | 126175 | 11.8% | 7.41 | 3.24 |
| logs | deDUP L4+zstd | 126184 | 11.8% | 7.65 | 3.31 |
