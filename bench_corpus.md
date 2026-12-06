# deDUP benchmark on the simdjson-data corpus

Timings are the median of 5 run(s).

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| amazon_cellphones | JSON | 277674 | 100.0% | 0.19 | 0.52 |
| amazon_cellphones | JSON+gzip | 47961 | 17.3% | 3.21 | 0.98 |
| amazon_cellphones | JSON+zstd | 50439 | 18.2% | 0.74 | 0.73 |
| amazon_cellphones | JSON+zstd-19 | 42218 | 15.2% | 68.07 | 0.66 |
| amazon_cellphones | JSON+brotli-11 | 40119 | 14.4% | 259.86 | 1.10 |
| amazon_cellphones | MessagePack | 269513 | 97.1% | 0.08 | 0.44 |
| amazon_cellphones | MessagePack+zstd | 53146 | 19.1% | 0.65 | 0.70 |
| amazon_cellphones | MessagePack+zstd-19 | 45198 | 16.3% | 65.44 | 0.67 |
| amazon_cellphones | deDUP | 175124 | 63.1% | 14.21 | 1.14 |
| amazon_cellphones | deDUP+zstd | 57176 | 20.6% | 14.80 | 1.33 |
| amazon_cellphones | deDUP L4 | 42885 | 15.4% | 2.35 | 0.67 |
| amazon_cellphones | deDUP L4+zstd | 42894 | 15.4% | 2.44 | 0.67 |
| apache_builds | JSON | 94653 | 100.0% | 0.08 | 0.37 |
| apache_builds | JSON+gzip | 10270 | 10.9% | 0.92 | 0.52 |
| apache_builds | JSON+zstd | 11569 | 12.2% | 0.30 | 0.49 |
| apache_builds | JSON+zstd-19 | 9539 | 10.1% | 41.35 | 0.44 |
| apache_builds | JSON+brotli-11 | 9097 | 9.6% | 80.50 | 0.52 |
| apache_builds | MessagePack | 84082 | 88.8% | 0.06 | 0.32 |
| apache_builds | MessagePack+zstd | 13218 | 14.0% | 0.29 | 0.46 |
| apache_builds | MessagePack+zstd-19 | 11372 | 12.0% | 29.85 | 0.38 |
| apache_builds | deDUP | 43192 | 45.6% | 5.14 | 0.41 |
| apache_builds | deDUP+zstd | 13566 | 14.3% | 5.18 | 0.51 |
| apache_builds | deDUP L4 | 7939 | 8.4% | 0.68 | 0.28 |
| apache_builds | deDUP L4+zstd | 7790 | 8.2% | 0.78 | 0.34 |
| canada | JSON | 2063469 | 100.0% | 2.87 | 6.17 |
| canada | JSON+gzip | 547361 | 26.5% | 62.57 | 11.93 |
| canada | JSON+zstd | 563121 | 27.3% | 9.96 | 8.22 |
| canada | JSON+zstd-19 | 427245 | 20.7% | 547.17 | 8.26 |
| canada | JSON+brotli-11 | 430283 | 20.9% | 2444.40 | 11.65 |
| canada | MessagePack | 1056793 | 51.2% | 1.13 | 3.52 |
| canada | MessagePack+zstd | 455375 | 22.1% | 5.54 | 4.72 |
| canada | MessagePack+zstd-19 | 406373 | 19.7% | 130.00 | 5.68 |
| canada | deDUP | 790383 | 38.3% | 12.72 | 3.07 |
| canada | deDUP+zstd | 609619 | 29.5% | 15.50 | 4.16 |
| canada | deDUP L4 | 327241 | 15.9% | 11.10 | 5.63 |
| canada | deDUP L4+zstd | 327256 | 15.9% | 11.21 | 5.83 |
| citm_catalog | JSON | 500299 | 100.0% | 0.54 | 3.65 |
| citm_catalog | JSON+gzip | 16041 | 3.2% | 2.26 | 3.95 |
| citm_catalog | JSON+zstd | 12346 | 2.5% | 0.89 | 3.92 |
| citm_catalog | JSON+zstd-19 | 8654 | 1.7% | 54.33 | 3.87 |
| citm_catalog | JSON+brotli-11 | 7866 | 1.6% | 153.91 | 3.91 |
| citm_catalog | MessagePack | 342473 | 68.5% | 0.41 | 3.33 |
| citm_catalog | MessagePack+zstd | 12886 | 2.6% | 0.70 | 3.52 |
| citm_catalog | MessagePack+zstd-19 | 9204 | 1.8% | 38.61 | 3.40 |
| citm_catalog | deDUP | 58534 | 11.7% | 1.34 | 0.63 |
| citm_catalog | deDUP+zstd | 12046 | 2.4% | 1.59 | 0.73 |
| citm_catalog | deDUP L4 | 9543 | 1.9% | 1.65 | 0.97 |
| citm_catalog | deDUP L4+zstd | 9552 | 1.9% | 1.75 | 1.04 |
| github_events | JSON | 53329 | 100.0% | 0.04 | 0.19 |
| github_events | JSON+gzip | 9501 | 17.8% | 0.47 | 0.28 |
| github_events | JSON+zstd | 9201 | 17.3% | 0.27 | 0.34 |
| github_events | JSON+zstd-19 | 8377 | 15.7% | 17.64 | 0.26 |
| github_events | JSON+brotli-11 | 7536 | 14.1% | 45.24 | 0.38 |
| github_events | MessagePack | 48969 | 91.8% | 0.02 | 0.17 |
| github_events | MessagePack+zstd | 9853 | 18.5% | 0.20 | 0.27 |
| github_events | MessagePack+zstd-19 | 8991 | 16.9% | 14.51 | 0.27 |
| github_events | deDUP | 28284 | 53.0% | 2.17 | 0.15 |
| github_events | deDUP+zstd | 10856 | 20.4% | 2.34 | 0.25 |
| github_events | deDUP L4 | 8989 | 16.9% | 0.56 | 0.14 |
| github_events | deDUP L4+zstd | 8998 | 16.9% | 0.60 | 0.22 |
| gsoc-2018 | JSON | 3070045 | 100.0% | 1.83 | 3.96 |
| gsoc-2018 | JSON+gzip | 1022982 | 33.3% | 75.13 | 13.97 |
| gsoc-2018 | JSON+zstd | 456089 | 14.9% | 8.18 | 6.24 |
| gsoc-2018 | JSON+zstd-19 | 363158 | 11.8% | 352.30 | 7.60 |
| gsoc-2018 | JSON+brotli-11 | 347784 | 11.3% | 1463.19 | 7.78 |
| gsoc-2018 | MessagePack | 2991956 | 97.5% | 0.55 | 2.86 |
| gsoc-2018 | MessagePack+zstd | 459324 | 15.0% | 6.60 | 4.80 |
| gsoc-2018 | MessagePack+zstd-19 | 370459 | 12.1% | 324.65 | 4.43 |
| gsoc-2018 | deDUP | 883793 | 28.8% | 48.33 | 4.74 |
| gsoc-2018 | deDUP+zstd | 434134 | 14.1% | 50.09 | 5.96 |
| gsoc-2018 | deDUP L4 | 396739 | 12.9% | 21.77 | 3.45 |
| gsoc-2018 | deDUP L4+zstd | 396532 | 12.9% | 21.74 | 3.96 |
| instruments | JSON | 108313 | 100.0% | 0.12 | 0.79 |
| instruments | JSON+gzip | 2958 | 2.7% | 0.39 | 0.87 |
| instruments | JSON+zstd | 3115 | 2.9% | 0.27 | 0.82 |
| instruments | JSON+zstd-19 | 2420 | 2.2% | 19.21 | 0.80 |
| instruments | JSON+brotli-11 | 2202 | 2.0% | 41.54 | 0.85 |
| instruments | MessagePack | 84565 | 78.1% | 0.08 | 0.71 |
| instruments | MessagePack+zstd | 2977 | 2.7% | 0.23 | 0.77 |
| instruments | MessagePack+zstd-19 | 2443 | 2.3% | 15.61 | 0.75 |
| instruments | deDUP | 9184 | 8.5% | 0.25 | 0.09 |
| instruments | deDUP+zstd | 2516 | 2.3% | 0.30 | 0.19 |
| instruments | deDUP L4 | 2910 | 2.7% | 0.57 | 0.18 |
| instruments | deDUP L4+zstd | 2919 | 2.7% | 0.62 | 0.27 |
| marine_ik | JSON | 1846639 | 100.0% | 5.04 | 11.50 |
| marine_ik | JSON+gzip | 413525 | 22.4% | 55.01 | 16.33 |
| marine_ik | JSON+zstd | 438071 | 23.7% | 10.46 | 13.40 |
| marine_ik | JSON+zstd-19 | 315400 | 17.1% | 402.35 | 13.92 |
| marine_ik | JSON+brotli-11 | 302271 | 16.4% | 2166.14 | 17.47 |
| marine_ik | MessagePack | 1549146 | 83.9% | 2.07 | 9.26 |
| marine_ik | MessagePack+zstd | 527151 | 28.5% | 6.95 | 10.92 |
| marine_ik | MessagePack+zstd-19 | 426899 | 23.1% | 270.37 | 11.69 |
| marine_ik | deDUP | 787197 | 42.6% | 13.01 | 3.77 |
| marine_ik | deDUP+zstd | 443033 | 24.0% | 15.13 | 5.18 |
| marine_ik | deDUP L4 | 307252 | 16.6% | 14.71 | 7.81 |
| marine_ik | deDUP L4+zstd | 307267 | 16.6% | 14.59 | 8.08 |
| mesh | JSON | 650576 | 100.0% | 1.31 | 1.66 |
| mesh | JSON+gzip | 185393 | 28.5% | 21.86 | 3.29 |
| mesh | JSON+zstd | 184378 | 28.3% | 3.84 | 2.52 |
| mesh | JSON+zstd-19 | 145769 | 22.4% | 88.07 | 2.77 |
| mesh | JSON+brotli-11 | 141226 | 21.7% | 537.70 | 4.27 |
| mesh | MessagePack | 413633 | 63.6% | 0.34 | 0.93 |
| mesh | MessagePack+zstd | 175769 | 27.0% | 1.57 | 1.48 |
| mesh | MessagePack+zstd-19 | 151616 | 23.3% | 34.95 | 2.00 |
| mesh | deDUP | 303863 | 46.7% | 4.10 | 0.74 |
| mesh | deDUP+zstd | 201853 | 31.0% | 5.57 | 1.21 |
| mesh | deDUP L4 | 124618 | 19.2% | 4.06 | 1.64 |
| mesh | deDUP L4+zstd | 124627 | 19.2% | 3.94 | 1.92 |
| numbers | JSON | 150122 | 100.0% | 0.23 | 0.23 |
| numbers | JSON+gzip | 68485 | 45.6% | 5.62 | 0.84 |
| numbers | JSON+zstd | 67750 | 45.1% | 1.05 | 0.42 |
| numbers | JSON+zstd-19 | 55640 | 37.1% | 32.10 | 0.48 |
| numbers | JSON+brotli-11 | 60837 | 40.5% | 68.41 | 1.48 |
| numbers | MessagePack | 90012 | 60.0% | 0.04 | 0.11 |
| numbers | MessagePack+zstd | 80692 | 53.8% | 0.21 | 0.26 |
| numbers | MessagePack+zstd-19 | 74566 | 49.7% | 12.52 | 0.21 |
| numbers | deDUP | 79871 | 53.2% | 1.10 | 0.09 |
| numbers | deDUP+zstd | 67702 | 45.1% | 1.33 | 0.27 |
| numbers | deDUP L4 | 53659 | 35.7% | 0.97 | 0.39 |
| numbers | deDUP L4+zstd | 53668 | 35.7% | 1.14 | 0.49 |
| random | JSON | 461466 | 100.0% | 0.44 | 2.94 |
| random | JSON+gzip | 69563 | 15.1% | 5.88 | 3.58 |
| random | JSON+zstd | 65184 | 14.1% | 1.18 | 3.22 |
| random | JSON+zstd-19 | 46896 | 10.2% | 136.53 | 3.08 |
| random | JSON+brotli-11 | 43735 | 9.5% | 489.05 | 3.75 |
| random | MessagePack | 380054 | 82.4% | 0.38 | 2.63 |
| random | MessagePack+zstd | 65008 | 14.1% | 1.27 | 3.25 |
| random | MessagePack+zstd-19 | 47650 | 10.3% | 100.05 | 2.78 |
| random | deDUP | 124749 | 27.0% | 5.28 | 0.85 |
| random | deDUP+zstd | 50518 | 10.9% | 5.89 | 1.12 |
| random | deDUP L4 | 44212 | 9.6% | 3.43 | 1.34 |
| random | deDUP L4+zstd | 43245 | 9.4% | 3.56 | 1.41 |
| semanticscholar-corpus | JSON | 8588350 | 100.0% | 7.42 | 27.49 |
| semanticscholar-corpus | JSON+gzip | 3516616 | 40.9% | 190.60 | 58.89 |
| semanticscholar-corpus | JSON+zstd | 3402671 | 39.6% | 40.55 | 41.88 |
| semanticscholar-corpus | JSON+zstd-19 | 2865173 | 33.4% | 3664.83 | 41.18 |
| semanticscholar-corpus | JSON+brotli-11 | 2588704 | 30.1% | 11390.41 | 75.63 |
| semanticscholar-corpus | MessagePack | 8020385 | 93.4% | 4.43 | 23.61 |
| semanticscholar-corpus | MessagePack+zstd | 3435623 | 40.0% | 38.30 | 32.44 |
| semanticscholar-corpus | MessagePack+zstd-19 | 2894672 | 33.7% | 3088.29 | 41.38 |
| semanticscholar-corpus | deDUP | 6055070 | 70.5% | 194.52 | 33.83 |
| semanticscholar-corpus | deDUP+zstd | 3738469 | 43.5% | 197.88 | 38.81 |
| semanticscholar-corpus | deDUP L4 | 2706216 | 31.5% | 88.81 | 20.62 |
| semanticscholar-corpus | deDUP L4+zstd | 2706285 | 31.5% | 85.79 | 22.55 |
| twitter | JSON | 466906 | 100.0% | 0.31 | 2.11 |
| twitter | JSON+gzip | 44225 | 9.5% | 3.01 | 2.41 |
| twitter | JSON+zstd | 40869 | 8.8% | 0.77 | 2.14 |
| twitter | JSON+zstd-19 | 35771 | 7.7% | 62.10 | 2.24 |
| twitter | JSON+brotli-11 | 31904 | 6.8% | 219.80 | 2.50 |
| twitter | MessagePack | 401510 | 86.0% | 0.20 | 2.05 |
| twitter | MessagePack+zstd | 42574 | 9.1% | 0.65 | 2.00 |
| twitter | MessagePack+zstd-19 | 37386 | 8.0% | 53.87 | 2.00 |
| twitter | deDUP | 90298 | 19.3% | 10.79 | 0.55 |
| twitter | deDUP+zstd | 41525 | 8.9% | 11.39 | 0.73 |
| twitter | deDUP L4 | 37158 | 8.0% | 2.17 | 0.76 |
| twitter | deDUP L4+zstd | 37167 | 8.0% | 2.38 | 0.89 |
| update-center | JSON | 532959 | 100.0% | 0.50 | 2.60 |
| update-center | JSON+gzip | 118366 | 22.2% | 8.01 | 3.67 |
| update-center | JSON+zstd | 116695 | 21.9% | 1.69 | 2.99 |
| update-center | JSON+zstd-19 | 97334 | 18.3% | 118.12 | 3.33 |
| update-center | JSON+brotli-11 | 91829 | 17.2% | 501.90 | 3.68 |
| update-center | MessagePack | 475913 | 89.3% | 0.31 | 2.25 |
| update-center | MessagePack+zstd | 122513 | 23.0% | 1.62 | 2.69 |
| update-center | MessagePack+zstd-19 | 103965 | 19.5% | 98.01 | 2.66 |
| update-center | deDUP | 245847 | 46.1% | 23.53 | 1.92 |
| update-center | deDUP+zstd | 127170 | 23.9% | 24.49 | 2.28 |
| update-center | deDUP L4 | 100101 | 18.8% | 4.85 | 1.54 |
| update-center | deDUP L4+zstd | 100110 | 18.8% | 5.05 | 1.62 |
