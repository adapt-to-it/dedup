# deDUP benchmark, small messages

Every record is encoded as a message of its own: bytes and times are totals over the records measured, timings the median of 5 run(s). The zstd dictionary is trained on the even records, every format is measured on the odd ones (at most 1000), and the dictionary bytes are not counted in the sizes.

- `users`: 1000 records measured; dictionary of 112640 bytes trained on 5000 other records
- `orders`: 1000 records measured; dictionary of 112640 bytes trained on 5000 other records
- `logs`: 1000 records measured; dictionary of 112640 bytes trained on 5000 other records

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| users | JSON | 199806 | 100.0% | 0.33 | 1.76 |
| users | MessagePack | 162962 | 81.6% | 0.50 | 1.73 |
| users | JSON+zstd-19 | 157968 | 79.1% | 15.76 | 3.58 |
| users | JSON+brotli-11 | 139346 | 69.7% | 649.58 | 11.02 |
| users | JSON+zstd-3+dict | 56418 | 28.2% | 1.06 | 2.09 |
| users | JSON+zstd-19+dict | 47549 | 23.8% | 48.92 | 2.10 |
| users | deDUP | 171158 | 85.7% | 7.12 | 1.22 |
| users | deDUP L4 | 156158 | 78.2% | 4.52 | 1.20 |
| orders | JSON | 395348 | 100.0% | 0.64 | 4.53 |
| orders | MessagePack | 326907 | 82.7% | 0.70 | 4.24 |
| orders | JSON+zstd-19 | 247108 | 62.5% | 32.60 | 6.42 |
| orders | JSON+brotli-11 | 217738 | 55.1% | 880.59 | 16.36 |
| orders | JSON+zstd-3+dict | 92220 | 23.3% | 2.04 | 5.48 |
| orders | JSON+zstd-19+dict | 78674 | 19.9% | 98.75 | 5.35 |
| orders | deDUP | 269906 | 68.3% | 32.96 | 2.64 |
| orders | deDUP L4 | 265542 | 67.2% | 14.67 | 4.41 |
| logs | JSON | 105826 | 100.0% | 0.13 | 0.89 |
| logs | MessagePack | 90174 | 85.2% | 0.29 | 0.83 |
| logs | JSON+zstd-19 | 103564 | 97.9% | 9.60 | 2.27 |
| logs | JSON+brotli-11 | 91835 | 86.8% | 530.39 | 9.89 |
| logs | JSON+zstd-3+dict | 41468 | 39.2% | 0.76 | 1.14 |
| logs | JSON+zstd-19+dict | 37270 | 35.2% | 21.56 | 1.09 |
| logs | deDUP | 96826 | 91.5% | 3.97 | 0.69 |
| logs | deDUP L4 | 86826 | 82.0% | 2.22 | 0.57 |
