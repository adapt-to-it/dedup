# deDUP benchmark

N = 10000 records per dataset, timings are the median of 5 run(s).

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| users | JSON | 2016046 | 100.0% | 2.62 | 15.44 |
| users | JSON+gzip | 248553 | 12.3% | 21.36 | 18.11 |
| users | JSON+zstd | 319195 | 15.8% | 6.33 | 16.37 |
| users | MessagePack | 1634816 | 81.1% | 1.84 | 13.46 |
| users | deDUP | 435061 | 21.6% | 19.18 | 6.68 |
| users | deDUP+zstd | 217002 | 10.8% | 19.95 | 6.95 |
| users | deDUP L4 | 266747 | 13.2% | 20.92 | 9.86 |
| users | deDUP L4+zstd | 243928 | 12.1% | 22.36 | 10.80 |
| orders | JSON | 3917112 | 100.0% | 6.35 | 36.22 |
| orders | JSON+gzip | 590999 | 15.1% | 56.20 | 42.88 |
| orders | JSON+zstd | 679880 | 17.4% | 14.42 | 39.66 |
| orders | MessagePack | 3227701 | 82.4% | 4.19 | 32.77 |
| orders | deDUP | 928528 | 23.7% | 28.26 | 12.39 |
| orders | deDUP+zstd | 561439 | 14.3% | 32.29 | 13.90 |
| orders | deDUP L4 | 618040 | 15.8% | 36.97 | 21.59 |
| orders | deDUP L4+zstd | 523586 | 13.4% | 37.96 | 22.30 |
| logs | JSON | 1065231 | 100.0% | 1.20 | 7.63 |
| logs | JSON+gzip | 158861 | 14.9% | 14.29 | 9.40 |
| logs | JSON+zstd | 182188 | 17.1% | 3.60 | 8.45 |
| logs | MessagePack | 898628 | 84.4% | 0.97 | 6.71 |
| logs | deDUP | 281254 | 26.4% | 15.19 | 3.65 |
| logs | deDUP+zstd | 141474 | 13.3% | 16.44 | 4.24 |
| logs | deDUP L4 | 178239 | 16.7% | 17.12 | 6.30 |
| logs | deDUP L4+zstd | 156688 | 14.7% | 17.58 | 6.48 |
