# deDUP benchmark

N = 10000 records per dataset, timings are the median of 5 run(s).

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| users | JSON | 2016046 | 100.0% | 2.52 | 15.63 |
| users | JSON+gzip | 248553 | 12.3% | 22.34 | 18.57 |
| users | JSON+zstd | 319195 | 15.8% | 6.47 | 16.66 |
| users | JSON+zstd-19 | 193235 | 9.6% | 808.52 | 16.34 |
| users | JSON+brotli-11 | 184067 | 9.1% | 2582.24 | 18.01 |
| users | MessagePack | 1634816 | 81.1% | 1.78 | 13.24 |
| users | MessagePack+zstd | 317716 | 15.8% | 5.12 | 14.65 |
| users | MessagePack+zstd-19 | 205824 | 10.2% | 414.17 | 14.38 |
| users | deDUP | 405080 | 20.1% | 14.04 | 4.15 |
| users | deDUP+zstd | 213194 | 10.6% | 15.78 | 4.54 |
| users | deDUP L4 | 169300 | 8.4% | 12.17 | 5.17 |
| users | deDUP L4+zstd | 169312 | 8.4% | 12.69 | 5.45 |
| orders | JSON | 3917112 | 100.0% | 5.79 | 37.09 |
| orders | JSON+gzip | 590999 | 15.1% | 56.50 | 44.90 |
| orders | JSON+zstd | 679880 | 17.4% | 14.27 | 40.19 |
| orders | JSON+zstd-19 | 443276 | 11.3% | 1058.31 | 38.70 |
| orders | JSON+brotli-11 | 435557 | 11.1% | 4842.49 | 44.67 |
| orders | MessagePack | 3227701 | 82.4% | 4.37 | 33.87 |
| orders | MessagePack+zstd | 637466 | 16.3% | 11.80 | 38.05 |
| orders | MessagePack+zstd-19 | 477128 | 12.2% | 887.04 | 36.02 |
| orders | deDUP | 827444 | 21.1% | 28.99 | 8.57 |
| orders | deDUP+zstd | 544959 | 13.9% | 33.22 | 9.70 |
| orders | deDUP L4 | 375900 | 9.6% | 25.86 | 12.13 |
| orders | deDUP L4+zstd | 375915 | 9.6% | 25.62 | 11.57 |
| logs | JSON | 1065231 | 100.0% | 1.31 | 7.38 |
| logs | JSON+gzip | 158861 | 14.9% | 13.86 | 10.06 |
| logs | JSON+zstd | 182188 | 17.1% | 3.50 | 8.71 |
| logs | JSON+zstd-19 | 126740 | 11.9% | 276.68 | 8.36 |
| logs | JSON+brotli-11 | 120914 | 11.4% | 1235.06 | 9.81 |
| logs | MessagePack | 898628 | 84.4% | 0.96 | 7.60 |
| logs | MessagePack+zstd | 179854 | 16.9% | 3.86 | 7.75 |
| logs | MessagePack+zstd-19 | 126182 | 11.8% | 258.53 | 7.40 |
| logs | deDUP | 281254 | 26.4% | 15.80 | 2.69 |
| logs | deDUP+zstd | 141474 | 13.3% | 17.27 | 3.01 |
| logs | deDUP L4 | 126175 | 11.8% | 7.99 | 3.22 |
| logs | deDUP L4+zstd | 126184 | 11.8% | 8.07 | 3.38 |
