# deDUP benchmark

N = 10000 records per dataset, timings are the median of 5 run(s).

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| users | JSON | 2016046 | 100.0% | 2.55 | 18.67 |
| users | JSON+gzip | 248553 | 12.3% | 23.59 | 18.43 |
| users | JSON+zstd | 319195 | 15.8% | 6.39 | 18.21 |
| users | MessagePack | 1634816 | 81.1% | 1.95 | 14.63 |
| users | deDUP | 435061 | 21.6% | 18.84 | 6.93 |
| users | deDUP+zstd | 217002 | 10.8% | 20.60 | 7.67 |
| users | deDUP L4 | 221601 | 11.0% | 22.43 | 11.34 |
| users | deDUP L4+zstd | 199497 | 9.9% | 26.51 | 11.47 |
| orders | JSON | 3917112 | 100.0% | 5.92 | 38.13 |
| orders | JSON+gzip | 590999 | 15.1% | 64.25 | 51.36 |
| orders | JSON+zstd | 679880 | 17.4% | 15.25 | 44.86 |
| orders | MessagePack | 3227701 | 82.4% | 4.72 | 37.47 |
| orders | deDUP | 928528 | 23.7% | 46.16 | 17.58 |
| orders | deDUP+zstd | 561439 | 14.3% | 45.64 | 20.37 |
| orders | deDUP L4 | 561244 | 14.3% | 58.91 | 29.91 |
| orders | deDUP L4+zstd | 480594 | 12.3% | 52.69 | 30.28 |
| logs | JSON | 1065231 | 100.0% | 1.21 | 7.71 |
| logs | JSON+gzip | 158861 | 14.9% | 14.56 | 9.66 |
| logs | JSON+zstd | 182188 | 17.1% | 3.58 | 8.72 |
| logs | MessagePack | 898628 | 84.4% | 0.93 | 9.26 |
| logs | deDUP | 281254 | 26.4% | 16.53 | 3.82 |
| logs | deDUP+zstd | 141474 | 13.3% | 16.32 | 4.06 |
| logs | deDUP L4 | 163199 | 15.3% | 17.43 | 8.77 |
| logs | deDUP L4+zstd | 140424 | 13.2% | 21.05 | 8.47 |
