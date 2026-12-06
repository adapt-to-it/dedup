# deDUP benchmark

N = 10000 records per dataset, timings are the median of 5 run(s).

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| users | JSON | 2016046 | 100.0% | 2.47 | 15.46 |
| users | JSON+gzip | 248553 | 12.3% | 22.55 | 18.14 |
| users | JSON+zstd | 319195 | 15.8% | 6.89 | 16.85 |
| users | MessagePack | 1634816 | 81.1% | 1.93 | 13.60 |
| users | deDUP | 405080 | 20.1% | 16.79 | 6.98 |
| users | deDUP+zstd | 213194 | 10.6% | 17.82 | 7.26 |
| users | deDUP L4 | 169300 | 8.4% | 13.09 | 7.59 |
| users | deDUP L4+zstd | 169312 | 8.4% | 13.55 | 7.74 |
| orders | JSON | 3917112 | 100.0% | 5.82 | 37.11 |
| orders | JSON+gzip | 590999 | 15.1% | 58.83 | 43.74 |
| orders | JSON+zstd | 679880 | 17.4% | 16.13 | 39.60 |
| orders | MessagePack | 3227701 | 82.4% | 4.54 | 32.89 |
| orders | deDUP | 827444 | 21.1% | 31.34 | 12.91 |
| orders | deDUP+zstd | 544959 | 13.9% | 36.19 | 17.16 |
| orders | deDUP L4 | 375900 | 9.6% | 27.33 | 16.81 |
| orders | deDUP L4+zstd | 375915 | 9.6% | 25.79 | 16.30 |
| logs | JSON | 1065231 | 100.0% | 1.12 | 7.54 |
| logs | JSON+gzip | 158861 | 14.9% | 23.84 | 9.49 |
| logs | JSON+zstd | 182188 | 17.1% | 3.65 | 8.59 |
| logs | MessagePack | 898628 | 84.4% | 0.88 | 6.70 |
| logs | deDUP | 281254 | 26.4% | 14.87 | 3.63 |
| logs | deDUP+zstd | 141474 | 13.3% | 17.33 | 4.11 |
| logs | deDUP L4 | 126175 | 11.8% | 7.53 | 4.19 |
| logs | deDUP L4+zstd | 126184 | 11.8% | 7.99 | 4.09 |
