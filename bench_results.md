# deDUP benchmark

N = 10000 records per dataset, timings are the median of 5 run(s).

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| users | JSON | 2016046 | 100.0% | 2.60 | 15.47 |
| users | JSON+gzip | 248553 | 12.3% | 22.51 | 17.79 |
| users | JSON+zstd | 319195 | 15.8% | 6.27 | 16.50 |
| users | MessagePack | 1634816 | 81.1% | 1.87 | 13.40 |
| users | deDUP | 405080 | 20.1% | 15.62 | 6.62 |
| users | deDUP+zstd | 213195 | 10.6% | 16.66 | 7.23 |
| users | deDUP L4 | 174713 | 8.7% | 12.42 | 8.31 |
| users | deDUP L4+zstd | 174725 | 8.7% | 12.52 | 8.71 |
| orders | JSON | 3917112 | 100.0% | 5.64 | 37.09 |
| orders | JSON+gzip | 590999 | 15.1% | 59.52 | 42.92 |
| orders | JSON+zstd | 679880 | 17.4% | 15.92 | 39.06 |
| orders | MessagePack | 3227701 | 82.4% | 8.73 | 32.76 |
| orders | deDUP | 827444 | 21.1% | 29.46 | 13.15 |
| orders | deDUP+zstd | 544959 | 13.9% | 33.52 | 14.04 |
| orders | deDUP L4 | 375179 | 9.6% | 24.78 | 17.29 |
| orders | deDUP L4+zstd | 375194 | 9.6% | 26.17 | 18.08 |
| logs | JSON | 1065231 | 100.0% | 1.15 | 7.45 |
| logs | JSON+gzip | 158861 | 14.9% | 13.87 | 9.29 |
| logs | JSON+zstd | 182188 | 17.1% | 3.34 | 8.00 |
| logs | MessagePack | 898628 | 84.4% | 0.88 | 6.45 |
| logs | deDUP | 281254 | 26.4% | 14.15 | 3.56 |
| logs | deDUP+zstd | 141474 | 13.3% | 16.37 | 4.24 |
| logs | deDUP L4 | 127059 | 11.9% | 7.28 | 4.19 |
| logs | deDUP L4+zstd | 127068 | 11.9% | 7.36 | 4.30 |
