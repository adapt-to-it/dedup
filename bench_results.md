# deDUP benchmark

N = 10000 records per dataset, timings are the median of 5 run(s).

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| users | JSON | 2016046 | 100.0% | 2.65 | 10.08 |
| users | JSON+gzip | 262603 | 13.0% | 24.57 | 14.70 |
| users | JSON+zstd | 309908 | 15.4% | 29.08 | 16.88 |
| users | MessagePack | 1634816 | 81.1% | 2.13 | 9.05 |
| users | deDUP | 562598 | 27.9% | 61.77 | 8.48 |
| users | deDUP+zstd | 261600 | 13.0% | 65.89 | 9.75 |
| orders | JSON | 3917112 | 100.0% | 6.07 | 22.12 |
| orders | JSON+gzip | 593252 | 15.1% | 63.32 | 29.47 |
| orders | JSON+zstd | 666081 | 17.0% | 15.44 | 25.68 |
| orders | MessagePack | 3227701 | 82.4% | 4.70 | 19.23 |
| orders | deDUP | 1014231 | 25.9% | 104.96 | 17.21 |
| orders | deDUP+zstd | 594960 | 15.2% | 102.89 | 17.72 |
| logs | JSON | 1065231 | 100.0% | 1.11 | 4.65 |
| logs | JSON+gzip | 158758 | 14.9% | 13.62 | 6.76 |
| logs | JSON+zstd | 181340 | 17.0% | 3.59 | 5.68 |
| logs | MessagePack | 898628 | 84.4% | 0.90 | 4.19 |
| logs | deDUP | 389476 | 36.6% | 46.61 | 5.25 |
| logs | deDUP+zstd | 173014 | 16.2% | 48.55 | 5.57 |
