# deDUP benchmark

N = 10000 records per dataset, timings are the median of 5 run(s).

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| users | JSON | 2016046 | 100.0% | 2.51 | 10.23 |
| users | JSON+gzip | 262603 | 13.0% | 24.43 | 13.41 |
| users | JSON+zstd | 309908 | 15.4% | 6.56 | 11.91 |
| users | MessagePack | 1634816 | 81.1% | 2.05 | 8.87 |
| users | deDUP | 532723 | 26.4% | 64.92 | 8.43 |
| users | deDUP+zstd | 260823 | 12.9% | 64.98 | 9.18 |
| orders | JSON | 3917112 | 100.0% | 6.20 | 22.29 |
| orders | JSON+gzip | 593252 | 15.1% | 63.06 | 29.56 |
| orders | JSON+zstd | 666081 | 17.0% | 15.87 | 26.20 |
| orders | MessagePack | 3227701 | 82.4% | 7.68 | 24.12 |
| orders | deDUP | 989620 | 25.3% | 105.47 | 16.27 |
| orders | deDUP+zstd | 595290 | 15.2% | 100.62 | 17.14 |
| logs | JSON | 1065231 | 100.0% | 1.10 | 4.74 |
| logs | JSON+gzip | 158758 | 14.9% | 13.63 | 6.45 |
| logs | JSON+zstd | 181340 | 17.0% | 3.75 | 6.02 |
| logs | MessagePack | 898628 | 84.4% | 0.88 | 4.14 |
| logs | deDUP | 352119 | 33.1% | 61.69 | 6.06 |
| logs | deDUP+zstd | 170028 | 16.0% | 68.78 | 5.65 |
