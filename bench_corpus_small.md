# deDUP benchmark, small messages

Every record is encoded as a message of its own: bytes and times are totals over the records measured, timings the median of 5 run(s). The zstd dictionary is trained on the even records, every format is measured on the odd ones (at most 1000), and the dictionary bytes are not counted in the sizes.

- `apache_builds`: 437 records measured; dictionary of 28726 bytes trained on 438 other records
- `citm_catalog`: 121 records measured; dictionary of 14207 bytes trained on 122 other records
- `instruments`: 120 records measured; dictionary of 252 bytes trained on 120 other records
- `random`: 500 records measured; dictionary of 112640 bytes trained on 500 other records
- `semanticscholar-corpus`: 1000 records measured; dictionary of 112640 bytes trained on 2500 other records
- `twitter`: 50 records measured; dictionary of 31644 bytes trained on 50 other records

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| apache_builds | JSON | 46151 | 100.0% | 0.05 | 0.28 |
| apache_builds | MessagePack | 41369 | 89.6% | 0.11 | 0.26 |
| apache_builds | JSON+zstd-19 | 39762 | 86.2% | 5.13 | 0.92 |
| apache_builds | JSON+brotli-11 | 38258 | 82.9% | 204.09 | 3.88 |
| apache_builds | JSON+zstd-3+dict | 17986 | 39.0% | 0.31 | 0.35 |
| apache_builds | JSON+zstd-19+dict | 15569 | 33.7% | 6.90 | 0.36 |
| apache_builds | deDUP | 47442 | 102.8% | 16.51 | 0.41 |
| apache_builds | deDUP L4 | 42952 | 93.1% | 1.67 | 0.36 |
| citm_catalog | JSON | 226126 | 100.0% | 0.27 | 2.59 |
| citm_catalog | MessagePack | 154376 | 68.3% | 0.25 | 2.41 |
| citm_catalog | JSON+zstd-19 | 36034 | 15.9% | 76.01 | 2.84 |
| citm_catalog | JSON+brotli-11 | 31357 | 13.9% | 648.79 | 7.85 |
| citm_catalog | JSON+zstd-3+dict | 19557 | 8.6% | 0.53 | 2.60 |
| citm_catalog | JSON+zstd-19+dict | 13593 | 6.0% | 108.53 | 2.68 |
| citm_catalog | deDUP | 56276 | 24.9% | 3.05 | 0.69 |
| citm_catalog | deDUP L4 | 40811 | 18.0% | 3.31 | 1.12 |
| instruments | JSON | 8773 | 100.0% | 0.01 | 0.10 |
| instruments | MessagePack | 6357 | 72.5% | 0.03 | 0.09 |
| instruments | JSON+zstd-19 | 8243 | 94.0% | 1.14 | 0.31 |
| instruments | JSON+brotli-11 | 8577 | 97.8% | 52.59 | 1.25 |
| instruments | JSON+zstd-3+dict | 2784 | 31.7% | 0.09 | 0.11 |
| instruments | JSON+zstd-19+dict | 3258 | 37.1% | 0.50 | 0.11 |
| instruments | deDUP | 8761 | 99.9% | 0.32 | 0.07 |
| instruments | deDUP L4 | 7433 | 84.7% | 0.35 | 0.06 |
| random | JSON | 230247 | 100.0% | 0.30 | 1.99 |
| random | MessagePack | 190054 | 82.5% | 0.31 | 1.86 |
| random | JSON+zstd-19 | 164199 | 71.3% | 20.52 | 3.24 |
| random | JSON+brotli-11 | 134600 | 58.5% | 585.44 | 9.24 |
| random | JSON+zstd-3+dict | 45505 | 19.8% | 0.99 | 2.29 |
| random | JSON+zstd-19+dict | 38144 | 16.6% | 57.13 | 2.23 |
| random | deDUP | 186757 | 81.1% | 10.00 | 1.13 |
| random | deDUP L4 | 190492 | 82.7% | 9.09 | 1.82 |
| semanticscholar-corpus | JSON | 1657719 | 100.0% | 1.30 | 6.72 |
| semanticscholar-corpus | MessagePack | 1547253 | 93.3% | 1.13 | 6.00 |
| semanticscholar-corpus | JSON+zstd-19 | 917396 | 55.3% | 158.33 | 10.97 |
| semanticscholar-corpus | JSON+brotli-11 | 761941 | 46.0% | 2057.92 | 28.56 |
| semanticscholar-corpus | JSON+zstd-3+dict | 670497 | 40.4% | 10.22 | 9.30 |
| semanticscholar-corpus | JSON+zstd-19+dict | 604051 | 36.4% | 239.80 | 10.47 |
| semanticscholar-corpus | deDUP | 1545571 | 93.2% | 103.99 | 6.52 |
| semanticscholar-corpus | deDUP L4 | 1040801 | 62.8% | 30.02 | 12.35 |
| twitter | JSON | 237284 | 100.0% | 0.17 | 1.39 |
| twitter | MessagePack | 204414 | 86.1% | 0.12 | 1.26 |
| twitter | JSON+zstd-19 | 76799 | 32.4% | 39.07 | 1.70 |
| twitter | JSON+brotli-11 | 63425 | 26.7% | 261.41 | 3.23 |
| twitter | JSON+zstd-3+dict | 36493 | 15.4% | 0.61 | 1.71 |
| twitter | JSON+zstd-19+dict | 29652 | 12.5% | 45.19 | 1.66 |
| twitter | deDUP | 145642 | 61.4% | 20.80 | 0.81 |
| twitter | deDUP L4 | 89572 | 37.7% | 4.30 | 1.51 |
