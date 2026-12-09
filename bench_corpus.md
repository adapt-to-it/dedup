# deDUP benchmark on the simdjson-data corpus

Timings are the median of 5 run(s).

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| amazon_cellphones | JSON | 277674 | 100.0% | 0.20 | 0.52 |
| amazon_cellphones | JSON+gzip | 47961 | 17.3% | 3.40 | 1.05 |
| amazon_cellphones | JSON+zstd | 50439 | 18.2% | 0.83 | 0.74 |
| amazon_cellphones | JSON+zstd-19 | 42218 | 15.2% | 77.12 | 1.01 |
| amazon_cellphones | JSON+brotli-11 | 40119 | 14.4% | 281.12 | 1.06 |
| amazon_cellphones | MessagePack | 269513 | 97.1% | 0.09 | 0.48 |
| amazon_cellphones | MessagePack+zstd | 53146 | 19.1% | 0.70 | 0.72 |
| amazon_cellphones | MessagePack+zstd-19 | 45198 | 16.3% | 83.34 | 0.88 |
| amazon_cellphones | deDUP | 175124 | 63.1% | 11.83 | 1.22 |
| amazon_cellphones | deDUP+zstd | 57180 | 20.6% | 13.32 | 1.49 |
| amazon_cellphones | deDUP L4 | 42885 | 15.4% | 2.70 | 0.65 |
| amazon_cellphones | deDUP L4+zstd | 42894 | 15.4% | 2.76 | 0.75 |
| apache_builds | JSON | 94653 | 100.0% | 0.08 | 0.43 |
| apache_builds | JSON+gzip | 10270 | 10.9% | 1.07 | 0.52 |
| apache_builds | JSON+zstd | 11569 | 12.2% | 0.30 | 0.53 |
| apache_builds | JSON+zstd-19 | 9539 | 10.1% | 55.69 | 0.45 |
| apache_builds | JSON+brotli-11 | 9097 | 9.6% | 84.77 | 0.56 |
| apache_builds | MessagePack | 84082 | 88.8% | 0.07 | 0.35 |
| apache_builds | MessagePack+zstd | 13218 | 14.0% | 0.28 | 0.44 |
| apache_builds | MessagePack+zstd-19 | 11372 | 12.0% | 35.13 | 0.40 |
| apache_builds | deDUP | 43192 | 45.6% | 3.67 | 0.41 |
| apache_builds | deDUP+zstd | 13555 | 14.3% | 3.93 | 0.50 |
| apache_builds | deDUP L4 | 7939 | 8.4% | 0.70 | 0.29 |
| apache_builds | deDUP L4+zstd | 7790 | 8.2% | 0.94 | 0.31 |
| canada | JSON | 2063469 | 100.0% | 3.02 | 6.50 |
| canada | JSON+gzip | 547361 | 26.5% | 65.35 | 12.04 |
| canada | JSON+zstd | 563121 | 27.3% | 10.44 | 9.09 |
| canada | JSON+zstd-19 | 427245 | 20.7% | 655.81 | 9.31 |
| canada | JSON+brotli-11 | 430283 | 20.9% | 2875.24 | 13.35 |
| canada | MessagePack | 1056793 | 51.2% | 1.34 | 4.14 |
| canada | MessagePack+zstd | 455375 | 22.1% | 6.82 | 5.65 |
| canada | MessagePack+zstd-19 | 406373 | 19.7% | 174.11 | 6.18 |
| canada | deDUP | 790383 | 38.3% | 14.09 | 3.40 |
| canada | deDUP+zstd | 609619 | 29.5% | 17.71 | 4.60 |
| canada | deDUP L4 | 327241 | 15.9% | 12.73 | 7.29 |
| canada | deDUP L4+zstd | 327256 | 15.9% | 11.97 | 6.01 |
| citm_catalog | JSON | 500299 | 100.0% | 1.92 | 5.10 |
| citm_catalog | JSON+gzip | 16041 | 3.2% | 3.05 | 5.40 |
| citm_catalog | JSON+zstd | 12346 | 2.5% | 0.83 | 5.74 |
| citm_catalog | JSON+zstd-19 | 8654 | 1.7% | 64.75 | 4.50 |
| citm_catalog | JSON+brotli-11 | 7866 | 1.6% | 175.17 | 4.19 |
| citm_catalog | MessagePack | 342473 | 68.5% | 0.42 | 3.62 |
| citm_catalog | MessagePack+zstd | 12886 | 2.6% | 0.81 | 3.83 |
| citm_catalog | MessagePack+zstd-19 | 9204 | 1.8% | 46.34 | 3.81 |
| citm_catalog | deDUP | 58534 | 11.7% | 1.62 | 0.71 |
| citm_catalog | deDUP+zstd | 12046 | 2.4% | 1.75 | 0.81 |
| citm_catalog | deDUP L4 | 9546 | 1.9% | 2.15 | 1.02 |
| citm_catalog | deDUP L4+zstd | 9555 | 1.9% | 2.04 | 1.45 |
| github_events | JSON | 53329 | 100.0% | 0.04 | 0.22 |
| github_events | JSON+gzip | 9501 | 17.8% | 0.55 | 0.32 |
| github_events | JSON+zstd | 9201 | 17.3% | 0.21 | 0.28 |
| github_events | JSON+zstd-19 | 8377 | 15.7% | 24.02 | 0.26 |
| github_events | JSON+brotli-11 | 7536 | 14.1% | 49.58 | 0.40 |
| github_events | MessagePack | 48969 | 91.8% | 0.02 | 0.17 |
| github_events | MessagePack+zstd | 9853 | 18.5% | 0.27 | 0.29 |
| github_events | MessagePack+zstd-19 | 8991 | 16.9% | 22.02 | 0.25 |
| github_events | deDUP | 28284 | 53.0% | 1.78 | 0.16 |
| github_events | deDUP+zstd | 10862 | 20.4% | 2.09 | 0.21 |
| github_events | deDUP L4 | 8979 | 16.8% | 0.58 | 0.15 |
| github_events | deDUP L4+zstd | 8988 | 16.9% | 0.70 | 0.20 |
| gsoc-2018 | JSON | 3070045 | 100.0% | 1.76 | 4.74 |
| gsoc-2018 | JSON+gzip | 1022982 | 33.3% | 82.18 | 22.52 |
| gsoc-2018 | JSON+zstd | 456089 | 14.9% | 10.92 | 6.67 |
| gsoc-2018 | JSON+zstd-19 | 363158 | 11.8% | 500.20 | 5.92 |
| gsoc-2018 | JSON+brotli-11 | 347784 | 11.3% | 1766.19 | 9.71 |
| gsoc-2018 | MessagePack | 2991956 | 97.5% | 0.80 | 3.71 |
| gsoc-2018 | MessagePack+zstd | 459324 | 15.0% | 7.84 | 6.05 |
| gsoc-2018 | MessagePack+zstd-19 | 370459 | 12.1% | 499.28 | 5.16 |
| gsoc-2018 | deDUP | 884005 | 28.8% | 37.76 | 5.49 |
| gsoc-2018 | deDUP+zstd | 433885 | 14.1% | 41.47 | 10.15 |
| gsoc-2018 | deDUP L4 | 396739 | 12.9% | 29.92 | 4.41 |
| gsoc-2018 | deDUP L4+zstd | 396532 | 12.9% | 31.00 | 6.34 |
| instruments | JSON | 108313 | 100.0% | 0.12 | 0.81 |
| instruments | JSON+gzip | 2958 | 2.7% | 0.52 | 0.87 |
| instruments | JSON+zstd | 3115 | 2.9% | 0.31 | 2.19 |
| instruments | JSON+zstd-19 | 2420 | 2.2% | 26.11 | 0.95 |
| instruments | JSON+brotli-11 | 2202 | 2.0% | 45.38 | 0.96 |
| instruments | MessagePack | 84565 | 78.1% | 0.08 | 0.76 |
| instruments | MessagePack+zstd | 2977 | 2.7% | 0.35 | 0.87 |
| instruments | MessagePack+zstd-19 | 2443 | 2.3% | 21.40 | 0.73 |
| instruments | deDUP | 9184 | 8.5% | 0.25 | 0.09 |
| instruments | deDUP+zstd | 2516 | 2.3% | 0.33 | 0.17 |
| instruments | deDUP L4 | 2912 | 2.7% | 0.41 | 0.19 |
| instruments | deDUP L4+zstd | 2921 | 2.7% | 0.54 | 1.02 |
| marine_ik | JSON | 1846639 | 100.0% | 5.07 | 13.26 |
| marine_ik | JSON+gzip | 413525 | 22.4% | 57.47 | 17.03 |
| marine_ik | JSON+zstd | 438071 | 23.7% | 10.89 | 14.44 |
| marine_ik | JSON+zstd-19 | 315400 | 17.1% | 506.14 | 15.40 |
| marine_ik | JSON+brotli-11 | 302271 | 16.4% | 2415.12 | 20.22 |
| marine_ik | MessagePack | 1549146 | 83.9% | 2.08 | 10.50 |
| marine_ik | MessagePack+zstd | 527151 | 28.5% | 7.42 | 11.73 |
| marine_ik | MessagePack+zstd-19 | 426899 | 23.1% | 296.88 | 13.72 |
| marine_ik | deDUP | 787197 | 42.6% | 13.41 | 3.89 |
| marine_ik | deDUP+zstd | 443033 | 24.0% | 16.01 | 4.79 |
| marine_ik | deDUP L4 | 307252 | 16.6% | 14.90 | 7.97 |
| marine_ik | deDUP L4+zstd | 307267 | 16.6% | 15.21 | 8.12 |
| mesh | JSON | 650576 | 100.0% | 1.32 | 1.74 |
| mesh | JSON+gzip | 185393 | 28.5% | 22.38 | 3.53 |
| mesh | JSON+zstd | 184378 | 28.3% | 4.06 | 2.46 |
| mesh | JSON+zstd-19 | 145769 | 22.4% | 106.60 | 2.56 |
| mesh | JSON+brotli-11 | 141226 | 21.7% | 606.14 | 4.68 |
| mesh | MessagePack | 413633 | 63.6% | 0.35 | 1.14 |
| mesh | MessagePack+zstd | 175769 | 27.0% | 1.98 | 1.69 |
| mesh | MessagePack+zstd-19 | 151616 | 23.3% | 47.18 | 1.87 |
| mesh | deDUP | 303863 | 46.7% | 3.94 | 0.90 |
| mesh | deDUP+zstd | 201853 | 31.0% | 4.57 | 1.20 |
| mesh | deDUP L4 | 124618 | 19.2% | 4.23 | 1.71 |
| mesh | deDUP L4+zstd | 124627 | 19.2% | 4.09 | 2.03 |
| numbers | JSON | 150122 | 100.0% | 0.23 | 0.24 |
| numbers | JSON+gzip | 68485 | 45.6% | 6.17 | 1.13 |
| numbers | JSON+zstd | 67750 | 45.1% | 1.18 | 0.50 |
| numbers | JSON+zstd-19 | 55640 | 37.1% | 38.59 | 0.48 |
| numbers | JSON+brotli-11 | 60837 | 40.5% | 71.46 | 1.58 |
| numbers | MessagePack | 90012 | 60.0% | 0.05 | 0.10 |
| numbers | MessagePack+zstd | 80692 | 53.8% | 0.25 | 0.27 |
| numbers | MessagePack+zstd-19 | 74566 | 49.7% | 23.99 | 0.66 |
| numbers | deDUP | 79871 | 53.2% | 1.57 | 0.12 |
| numbers | deDUP+zstd | 67702 | 45.1% | 1.52 | 0.29 |
| numbers | deDUP L4 | 53659 | 35.7% | 1.14 | 0.41 |
| numbers | deDUP L4+zstd | 53668 | 35.7% | 1.18 | 0.46 |
| random | JSON | 461466 | 100.0% | 0.47 | 2.82 |
| random | JSON+gzip | 69563 | 15.1% | 6.19 | 5.77 |
| random | JSON+zstd | 65184 | 14.1% | 1.54 | 3.76 |
| random | JSON+zstd-19 | 46896 | 10.2% | 161.15 | 3.37 |
| random | JSON+brotli-11 | 43735 | 9.5% | 543.46 | 4.00 |
| random | MessagePack | 380054 | 82.4% | 0.37 | 2.88 |
| random | MessagePack+zstd | 65008 | 14.1% | 1.26 | 3.25 |
| random | MessagePack+zstd-19 | 47650 | 10.3% | 120.27 | 3.89 |
| random | deDUP | 124749 | 27.0% | 5.30 | 0.94 |
| random | deDUP+zstd | 50518 | 10.9% | 5.92 | 1.11 |
| random | deDUP L4 | 44212 | 9.6% | 3.66 | 1.42 |
| random | deDUP L4+zstd | 43245 | 9.4% | 4.00 | 1.56 |
| semanticscholar-corpus | JSON | 8588350 | 100.0% | 7.50 | 29.07 |
| semanticscholar-corpus | JSON+gzip | 3516616 | 40.9% | 194.84 | 62.26 |
| semanticscholar-corpus | JSON+zstd | 3402671 | 39.6% | 45.27 | 39.10 |
| semanticscholar-corpus | JSON+zstd-19 | 2865173 | 33.4% | 4033.18 | 44.71 |
| semanticscholar-corpus | JSON+brotli-11 | 2588704 | 30.1% | 11627.24 | 65.95 |
| semanticscholar-corpus | MessagePack | 8020385 | 93.4% | 3.84 | 23.78 |
| semanticscholar-corpus | MessagePack+zstd | 3435623 | 40.0% | 35.74 | 30.94 |
| semanticscholar-corpus | MessagePack+zstd-19 | 2894672 | 33.7% | 2804.20 | 32.78 |
| semanticscholar-corpus | deDUP | 6055070 | 70.5% | 131.21 | 28.96 |
| semanticscholar-corpus | deDUP+zstd | 3742367 | 43.6% | 159.10 | 37.03 |
| semanticscholar-corpus | deDUP L4 | 2706216 | 31.5% | 90.23 | 23.33 |
| semanticscholar-corpus | deDUP L4+zstd | 2706285 | 31.5% | 84.81 | 22.40 |
| twitter | JSON | 466906 | 100.0% | 0.34 | 2.21 |
| twitter | JSON+gzip | 44225 | 9.5% | 3.28 | 2.70 |
| twitter | JSON+zstd | 40869 | 8.8% | 0.95 | 2.33 |
| twitter | JSON+zstd-19 | 35771 | 7.7% | 70.28 | 2.46 |
| twitter | JSON+brotli-11 | 31904 | 6.8% | 219.70 | 2.77 |
| twitter | MessagePack | 401510 | 86.0% | 0.20 | 1.82 |
| twitter | MessagePack+zstd | 42574 | 9.1% | 0.65 | 1.95 |
| twitter | MessagePack+zstd-19 | 37386 | 8.0% | 61.28 | 2.43 |
| twitter | deDUP | 90308 | 19.3% | 7.62 | 0.58 |
| twitter | deDUP+zstd | 41557 | 8.9% | 8.20 | 0.70 |
| twitter | deDUP L4 | 37143 | 8.0% | 2.38 | 0.81 |
| twitter | deDUP L4+zstd | 37152 | 8.0% | 2.71 | 0.82 |
| update-center | JSON | 532959 | 100.0% | 0.46 | 2.79 |
| update-center | JSON+gzip | 118366 | 22.2% | 8.98 | 3.94 |
| update-center | JSON+zstd | 116695 | 21.9% | 1.96 | 3.25 |
| update-center | JSON+zstd-19 | 97334 | 18.3% | 136.53 | 3.19 |
| update-center | JSON+brotli-11 | 91829 | 17.2% | 537.64 | 3.73 |
| update-center | MessagePack | 475913 | 89.3% | 0.33 | 2.26 |
| update-center | MessagePack+zstd | 122513 | 23.0% | 1.63 | 2.80 |
| update-center | MessagePack+zstd-19 | 103965 | 19.5% | 95.94 | 2.69 |
| update-center | deDUP | 245852 | 46.1% | 17.71 | 1.93 |
| update-center | deDUP+zstd | 127271 | 23.9% | 18.89 | 2.22 |
| update-center | deDUP L4 | 100064 | 18.8% | 4.89 | 1.53 |
| update-center | deDUP L4+zstd | 100073 | 18.8% | 4.89 | 1.56 |
