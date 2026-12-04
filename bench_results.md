# deDUP benchmark

N = 10000 records per dataset, timings are the median of 5 run(s).

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| users | JSON | 2016046 | 100.0% | 2.56 | 17.50 |
| users | JSON+gzip | 248553 | 12.3% | 23.44 | 19.41 |
| users | JSON+zstd | 319195 | 15.8% | 6.82 | 17.70 |
| users | MessagePack | 1634816 | 81.1% | 2.05 | 14.13 |
| users | deDUP | 435061 | 21.6% | 29.50 | 8.88 |
| users | deDUP+zstd | 217002 | 10.8% | 22.64 | 7.55 |
| users | deDUP L4 | 181336 | 9.0% | 30.72 | 11.58 |
| users | deDUP L4+zstd | 166585 | 8.3% | 28.71 | 11.51 |
| orders | JSON | 3917112 | 100.0% | 6.11 | 38.85 |
| orders | JSON+gzip | 590999 | 15.1% | 62.41 | 45.46 |
| orders | JSON+zstd | 679880 | 17.4% | 16.02 | 42.31 |
| orders | MessagePack | 3227701 | 82.4% | 4.51 | 35.55 |
| orders | deDUP | 928528 | 23.7% | 37.31 | 14.47 |
| orders | deDUP+zstd | 561439 | 14.3% | 38.46 | 16.05 |
| orders | deDUP L4 | 541763 | 13.8% | 51.42 | 25.14 |
| orders | deDUP L4+zstd | 470535 | 12.0% | 51.68 | 25.49 |
| logs | JSON | 1065231 | 100.0% | 1.19 | 7.76 |
| logs | JSON+gzip | 158861 | 14.9% | 14.40 | 9.74 |
| logs | JSON+zstd | 182188 | 17.1% | 3.56 | 8.82 |
| logs | MessagePack | 898628 | 84.4% | 0.98 | 15.15 |
| logs | deDUP | 281254 | 26.4% | 19.18 | 7.30 |
| logs | deDUP+zstd | 141474 | 13.3% | 24.54 | 6.20 |
| logs | deDUP L4 | 128318 | 12.0% | 25.51 | 8.30 |
| logs | deDUP L4+zstd | 124019 | 11.6% | 29.35 | 7.84 |
