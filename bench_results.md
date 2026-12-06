# deDUP benchmark

N = 10000 records per dataset, timings are the median of 5 run(s).

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| users | JSON | 2016046 | 100.0% | 2.40 | 15.20 |
| users | JSON+gzip | 248553 | 12.3% | 22.15 | 17.75 |
| users | JSON+zstd | 319195 | 15.8% | 6.48 | 16.67 |
| users | MessagePack | 1634816 | 81.1% | 1.88 | 13.31 |
| users | deDUP | 405080 | 20.1% | 15.10 | 6.58 |
| users | deDUP+zstd | 213194 | 10.6% | 16.63 | 7.10 |
| users | deDUP L4 | 174713 | 8.7% | 12.12 | 7.23 |
| users | deDUP L4+zstd | 174725 | 8.7% | 12.20 | 7.72 |
| orders | JSON | 3917112 | 100.0% | 6.05 | 37.41 |
| orders | JSON+gzip | 590999 | 15.1% | 59.10 | 45.37 |
| orders | JSON+zstd | 679880 | 17.4% | 15.00 | 41.48 |
| orders | MessagePack | 3227701 | 82.4% | 4.48 | 33.64 |
| orders | deDUP | 827444 | 21.1% | 30.58 | 13.07 |
| orders | deDUP+zstd | 544959 | 13.9% | 30.82 | 13.83 |
| orders | deDUP L4 | 375179 | 9.6% | 23.64 | 15.93 |
| orders | deDUP L4+zstd | 375194 | 9.6% | 24.13 | 16.04 |
| logs | JSON | 1065231 | 100.0% | 1.28 | 7.42 |
| logs | JSON+gzip | 158861 | 14.9% | 13.67 | 9.29 |
| logs | JSON+zstd | 182188 | 17.1% | 3.44 | 8.21 |
| logs | MessagePack | 898628 | 84.4% | 0.91 | 6.48 |
| logs | deDUP | 281254 | 26.4% | 14.56 | 3.44 |
| logs | deDUP+zstd | 141474 | 13.3% | 15.97 | 4.02 |
| logs | deDUP L4 | 127059 | 11.9% | 6.60 | 3.51 |
| logs | deDUP L4+zstd | 127068 | 11.9% | 6.80 | 3.73 |
