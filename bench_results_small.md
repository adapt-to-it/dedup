# deDUP benchmark, small messages

Every record is encoded as a message of its own: bytes and times are totals over the records measured, timings the median of 5 run(s). The zstd dictionary is trained on the even records, every format is measured on the odd ones (at most 1000), and the dictionary bytes are not counted in the sizes.

- `users`: 1000 records measured; dictionary of 112640 bytes trained on 5000 other records
- `orders`: 1000 records measured; dictionary of 112640 bytes trained on 5000 other records
- `logs`: 1000 records measured; dictionary of 112640 bytes trained on 5000 other records

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| users | JSON | 199806 | 100.0% | 0.31 | 1.81 |
| users | MessagePack | 162962 | 81.6% | 0.45 | 1.84 |
| users | JSON+zstd-19 | 157968 | 79.1% | 15.49 | 3.60 |
| users | JSON+brotli-11 | 139346 | 69.7% | 632.23 | 10.83 |
| users | JSON+zstd-3+dict | 56418 | 28.2% | 1.03 | 2.17 |
| users | JSON+zstd-19+dict | 47549 | 23.8% | 49.81 | 2.07 |
| users | deDUP | 171158 | 85.7% | 7.33 | 1.23 |
| users | deDUP L4 | 156158 | 78.2% | 4.82 | 1.24 |
| orders | JSON | 395348 | 100.0% | 0.65 | 4.71 |
| orders | MessagePack | 326907 | 82.7% | 0.74 | 4.59 |
| orders | JSON+zstd-19 | 247108 | 62.5% | 33.22 | 6.63 |
| orders | JSON+brotli-11 | 217738 | 55.1% | 949.69 | 15.74 |
| orders | JSON+zstd-3+dict | 92220 | 23.3% | 1.91 | 5.33 |
| orders | JSON+zstd-19+dict | 78674 | 19.9% | 98.27 | 5.16 |
| orders | deDUP | 269906 | 68.3% | 33.58 | 2.35 |
| orders | deDUP L4 | 268147 | 67.8% | 14.28 | 4.88 |
| logs | JSON | 105826 | 100.0% | 0.13 | 0.95 |
| logs | MessagePack | 90174 | 85.2% | 0.31 | 0.79 |
| logs | JSON+zstd-19 | 103564 | 97.9% | 10.32 | 2.45 |
| logs | JSON+brotli-11 | 91835 | 86.8% | 582.70 | 10.91 |
| logs | JSON+zstd-3+dict | 41468 | 39.2% | 0.79 | 1.22 |
| logs | JSON+zstd-19+dict | 37270 | 35.2% | 23.38 | 1.23 |
| logs | deDUP | 96826 | 91.5% | 4.14 | 0.66 |
| logs | deDUP L4 | 86826 | 82.0% | 3.37 | 0.60 |
