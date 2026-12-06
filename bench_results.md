# deDUP benchmark

N = 10000 records per dataset, timings are the median of 5 run(s).

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| users | JSON | 2016046 | 100.0% | 2.33 | 14.96 |
| users | JSON+gzip | 248553 | 12.3% | 21.57 | 17.71 |
| users | JSON+zstd | 319195 | 15.8% | 6.05 | 16.84 |
| users | MessagePack | 1634816 | 81.1% | 1.88 | 13.12 |
| users | deDUP | 405080 | 20.1% | 14.45 | 6.48 |
| users | deDUP+zstd | 213194 | 10.6% | 16.88 | 7.07 |
| users | deDUP L4 | 174713 | 8.7% | 12.20 | 7.61 |
| users | deDUP L4+zstd | 174725 | 8.7% | 12.71 | 7.58 |
| orders | JSON | 3917112 | 100.0% | 5.63 | 36.02 |
| orders | JSON+gzip | 590999 | 15.1% | 56.22 | 42.60 |
| orders | JSON+zstd | 679880 | 17.4% | 14.14 | 39.41 |
| orders | MessagePack | 3227701 | 82.4% | 4.30 | 32.49 |
| orders | deDUP | 827444 | 21.1% | 28.40 | 13.13 |
| orders | deDUP+zstd | 544959 | 13.9% | 34.27 | 14.21 |
| orders | deDUP L4 | 375179 | 9.6% | 25.27 | 16.37 |
| orders | deDUP L4+zstd | 375194 | 9.6% | 27.99 | 17.09 |
| logs | JSON | 1065231 | 100.0% | 1.20 | 7.32 |
| logs | JSON+gzip | 158861 | 14.9% | 14.09 | 9.32 |
| logs | JSON+zstd | 182188 | 17.1% | 3.44 | 8.32 |
| logs | MessagePack | 898628 | 84.4% | 0.90 | 6.72 |
| logs | deDUP | 281254 | 26.4% | 14.48 | 3.48 |
| logs | deDUP+zstd | 141474 | 13.3% | 16.17 | 3.91 |
| logs | deDUP L4 | 127059 | 11.9% | 7.09 | 3.64 |
| logs | deDUP L4+zstd | 127068 | 11.9% | 7.35 | 3.76 |
