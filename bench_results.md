# deDUP benchmark

N = 10000 records per dataset, timings are the median of 5 run(s).

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| users | JSON | 2016046 | 100.0% | 2.28 | 15.49 |
| users | JSON+gzip | 248553 | 12.3% | 22.40 | 17.84 |
| users | JSON+zstd | 319195 | 15.8% | 6.38 | 16.65 |
| users | JSON+zstd-19 | 193235 | 9.6% | 707.97 | 15.87 |
| users | JSON+brotli-11 | 184067 | 9.1% | 2580.59 | 17.23 |
| users | MessagePack | 1634816 | 81.1% | 1.79 | 13.39 |
| users | MessagePack+zstd | 317716 | 15.8% | 5.47 | 15.16 |
| users | MessagePack+zstd-19 | 205824 | 10.2% | 491.87 | 14.27 |
| users | deDUP | 405080 | 20.1% | 15.92 | 4.51 |
| users | deDUP+zstd | 213194 | 10.6% | 16.76 | 4.98 |
| users | deDUP L4 | 169300 | 8.4% | 12.60 | 5.79 |
| users | deDUP L4+zstd | 169312 | 8.4% | 13.09 | 5.39 |
| orders | JSON | 3917112 | 100.0% | 5.83 | 35.98 |
| orders | JSON+gzip | 590999 | 15.1% | 56.33 | 44.23 |
| orders | JSON+zstd | 679880 | 17.4% | 13.91 | 38.56 |
| orders | JSON+zstd-19 | 443276 | 11.3% | 1217.84 | 38.55 |
| orders | JSON+brotli-11 | 435557 | 11.1% | 4492.68 | 44.87 |
| orders | MessagePack | 3227701 | 82.4% | 4.17 | 33.24 |
| orders | MessagePack+zstd | 637466 | 16.3% | 11.92 | 36.08 |
| orders | MessagePack+zstd-19 | 477128 | 12.2% | 843.51 | 35.01 |
| orders | deDUP | 827444 | 21.1% | 25.82 | 7.93 |
| orders | deDUP+zstd | 544959 | 13.9% | 30.54 | 8.56 |
| orders | deDUP L4 | 375900 | 9.6% | 24.14 | 10.89 |
| orders | deDUP L4+zstd | 375915 | 9.6% | 24.80 | 11.63 |
| logs | JSON | 1065231 | 100.0% | 1.14 | 7.68 |
| logs | JSON+gzip | 158861 | 14.9% | 14.34 | 9.91 |
| logs | JSON+zstd | 182188 | 17.1% | 3.67 | 8.58 |
| logs | JSON+zstd-19 | 126740 | 11.9% | 251.64 | 7.93 |
| logs | JSON+brotli-11 | 120914 | 11.4% | 1165.20 | 9.38 |
| logs | MessagePack | 898628 | 84.4% | 0.92 | 6.65 |
| logs | MessagePack+zstd | 179854 | 16.9% | 3.18 | 7.41 |
| logs | MessagePack+zstd-19 | 126182 | 11.8% | 212.39 | 7.62 |
| logs | deDUP | 281254 | 26.4% | 11.90 | 2.48 |
| logs | deDUP+zstd | 141474 | 13.3% | 13.63 | 3.01 |
| logs | deDUP L4 | 126175 | 11.8% | 7.64 | 3.12 |
| logs | deDUP L4+zstd | 126184 | 11.8% | 7.70 | 3.20 |
