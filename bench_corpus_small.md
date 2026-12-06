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
| apache_builds | JSON | 46151 | 100.0% | 0.05 | 0.27 |
| apache_builds | MessagePack | 41369 | 89.6% | 0.11 | 0.24 |
| apache_builds | JSON+zstd-19 | 39762 | 86.2% | 5.01 | 0.89 |
| apache_builds | JSON+brotli-11 | 38258 | 82.9% | 204.14 | 3.75 |
| apache_builds | JSON+zstd-3+dict | 17986 | 39.0% | 0.31 | 0.37 |
| apache_builds | JSON+zstd-19+dict | 15569 | 33.7% | 6.82 | 0.34 |
| apache_builds | deDUP | 47442 | 102.8% | 16.31 | 0.41 |
| apache_builds | deDUP L4 | 43106 | 93.4% | 1.97 | 0.28 |
| citm_catalog | JSON | 226126 | 100.0% | 0.24 | 2.27 |
| citm_catalog | MessagePack | 154376 | 68.3% | 0.23 | 2.11 |
| citm_catalog | JSON+zstd-19 | 36034 | 15.9% | 67.59 | 2.56 |
| citm_catalog | JSON+brotli-11 | 31357 | 13.9% | 306.95 | 3.74 |
| citm_catalog | JSON+zstd-3+dict | 19557 | 8.6% | 0.49 | 2.39 |
| citm_catalog | JSON+zstd-19+dict | 13593 | 6.0% | 52.33 | 2.34 |
| citm_catalog | deDUP | 56276 | 24.9% | 1.44 | 0.71 |
| citm_catalog | deDUP L4 | 41528 | 18.4% | 3.24 | 1.04 |
| instruments | JSON | 8773 | 100.0% | 0.01 | 0.09 |
| instruments | MessagePack | 6357 | 72.5% | 0.03 | 0.08 |
| instruments | JSON+zstd-19 | 8243 | 94.0% | 1.06 | 0.24 |
| instruments | JSON+brotli-11 | 8577 | 97.8% | 44.67 | 1.19 |
| instruments | JSON+zstd-3+dict | 2784 | 31.7% | 0.09 | 0.10 |
| instruments | JSON+zstd-19+dict | 3258 | 37.1% | 0.47 | 0.10 |
| instruments | deDUP | 8761 | 99.9% | 0.32 | 0.07 |
| instruments | deDUP L4 | 7433 | 84.7% | 0.43 | 0.06 |
| random | JSON | 230247 | 100.0% | 0.28 | 1.98 |
| random | MessagePack | 190054 | 82.5% | 0.29 | 1.76 |
| random | JSON+zstd-19 | 164199 | 71.3% | 19.66 | 3.25 |
| random | JSON+brotli-11 | 134600 | 58.5% | 530.97 | 9.00 |
| random | JSON+zstd-3+dict | 45505 | 19.8% | 0.88 | 2.22 |
| random | JSON+zstd-19+dict | 38144 | 16.6% | 55.13 | 2.18 |
| random | deDUP | 186757 | 81.1% | 10.21 | 1.20 |
| random | deDUP L4 | 191396 | 83.1% | 8.69 | 1.62 |
| semanticscholar-corpus | JSON | 1657719 | 100.0% | 1.55 | 8.04 |
| semanticscholar-corpus | MessagePack | 1547253 | 93.3% | 1.23 | 7.86 |
| semanticscholar-corpus | JSON+zstd-19 | 917396 | 55.3% | 157.00 | 10.49 |
| semanticscholar-corpus | JSON+brotli-11 | 761941 | 46.0% | 2099.31 | 31.38 |
| semanticscholar-corpus | JSON+zstd-3+dict | 670497 | 40.4% | 11.24 | 10.16 |
| semanticscholar-corpus | JSON+zstd-19+dict | 604051 | 36.4% | 241.81 | 10.30 |
| semanticscholar-corpus | deDUP | 1545552 | 93.2% | 109.77 | 6.39 |
| semanticscholar-corpus | deDUP L4 | 1069760 | 64.5% | 26.89 | 11.61 |
| twitter | JSON | 237284 | 100.0% | 0.18 | 1.33 |
| twitter | MessagePack | 204414 | 86.1% | 0.11 | 1.22 |
| twitter | JSON+zstd-19 | 76799 | 32.4% | 36.22 | 1.64 |
| twitter | JSON+brotli-11 | 63425 | 26.7% | 221.75 | 2.80 |
| twitter | JSON+zstd-3+dict | 36493 | 15.4% | 0.55 | 1.52 |
| twitter | JSON+zstd-19+dict | 29652 | 12.5% | 39.99 | 1.54 |
| twitter | deDUP | 145642 | 61.4% | 19.10 | 0.78 |
| twitter | deDUP L4 | 91419 | 38.5% | 3.79 | 1.45 |
