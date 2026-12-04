# deDUP benchmark

N = 10000 records per dataset, timings are the median of 5 run(s).

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| users | JSON | 2016046 | 100.0% | 4.21 | 14.07 |
| users | JSON+gzip | 262603 | 13.0% | 34.68 | 21.57 |
| users | JSON+zstd | 309908 | 15.4% | 14.37 | 18.83 |
| users | MessagePack | 1634816 | 81.1% | 2.45 | 11.65 |
| users | deDUP | 562598 | 27.9% | 55.44 | 15.17 |
| users | deDUP+zstd | 261600 | 13.0% | 68.42 | 11.88 |
| orders | JSON | 3917112 | 100.0% | 11.59 | 34.38 |
| orders | JSON+gzip | 593252 | 15.1% | 90.65 | 35.19 |
| orders | JSON+zstd | 666081 | 17.0% | 36.03 | 37.33 |
| orders | MessagePack | 3227701 | 82.4% | 5.71 | 24.77 |
| orders | deDUP | 1014231 | 25.9% | 110.10 | 26.29 |
| orders | deDUP+zstd | 594960 | 15.2% | 82.01 | 19.79 |
| logs | JSON | 1065231 | 100.0% | 1.24 | 9.11 |
| logs | JSON+gzip | 158758 | 14.9% | 18.57 | 8.22 |
| logs | JSON+zstd | 181340 | 17.0% | 3.73 | 6.36 |
| logs | MessagePack | 898628 | 84.4% | 1.05 | 4.41 |
| logs | deDUP | 389476 | 36.6% | 45.83 | 7.92 |
| logs | deDUP+zstd | 173014 | 16.2% | 61.89 | 8.47 |
