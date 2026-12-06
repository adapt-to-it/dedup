# deDUP benchmark on the simdjson-data corpus

Timings are the median of 5 run(s).

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| amazon_cellphones | JSON | 277674 | 100.0% | 0.28 | 0.76 |
| amazon_cellphones | JSON+gzip | 47961 | 17.3% | 3.87 | 1.09 |
| amazon_cellphones | JSON+zstd | 50439 | 18.2% | 0.78 | 0.76 |
| amazon_cellphones | MessagePack | 269513 | 97.1% | 0.08 | 0.46 |
| amazon_cellphones | deDUP | 175124 | 63.1% | 13.84 | 1.15 |
| amazon_cellphones | deDUP+zstd | 57176 | 20.6% | 14.45 | 1.36 |
| amazon_cellphones | deDUP L4 | 49160 | 17.7% | 2.15 | 0.56 |
| amazon_cellphones | deDUP L4+zstd | 49169 | 17.7% | 2.29 | 0.59 |
| apache_builds | JSON | 94653 | 100.0% | 0.08 | 0.37 |
| apache_builds | JSON+gzip | 10270 | 10.9% | 0.85 | 0.51 |
| apache_builds | JSON+zstd | 11569 | 12.2% | 0.26 | 0.45 |
| apache_builds | MessagePack | 84082 | 88.8% | 0.06 | 0.32 |
| apache_builds | deDUP | 43192 | 45.6% | 4.90 | 0.47 |
| apache_builds | deDUP+zstd | 13566 | 14.3% | 5.09 | 0.54 |
| apache_builds | deDUP L4 | 12903 | 13.6% | 0.72 | 0.32 |
| apache_builds | deDUP L4+zstd | 12912 | 13.6% | 0.75 | 0.35 |
| canada | JSON | 2063469 | 100.0% | 2.99 | 6.34 |
| canada | JSON+gzip | 547361 | 26.5% | 62.85 | 11.58 |
| canada | JSON+zstd | 563121 | 27.3% | 10.08 | 8.50 |
| canada | MessagePack | 1056793 | 51.2% | 0.99 | 3.85 |
| canada | deDUP | 790383 | 38.3% | 12.62 | 3.75 |
| canada | deDUP+zstd | 609619 | 29.5% | 16.41 | 4.63 |
| canada | deDUP L4 | 327234 | 15.9% | 10.76 | 5.86 |
| canada | deDUP L4+zstd | 327249 | 15.9% | 10.96 | 5.90 |
| citm_catalog | JSON | 500299 | 100.0% | 0.45 | 3.71 |
| citm_catalog | JSON+gzip | 16041 | 3.2% | 2.08 | 3.90 |
| citm_catalog | JSON+zstd | 12346 | 2.5% | 0.76 | 3.86 |
| citm_catalog | MessagePack | 342473 | 68.5% | 0.42 | 3.35 |
| citm_catalog | deDUP | 58534 | 11.7% | 1.45 | 1.28 |
| citm_catalog | deDUP+zstd | 12046 | 2.4% | 1.65 | 1.31 |
| citm_catalog | deDUP L4 | 9546 | 1.9% | 1.60 | 1.52 |
| citm_catalog | deDUP L4+zstd | 9555 | 1.9% | 1.68 | 1.58 |
| github_events | JSON | 53329 | 100.0% | 0.04 | 0.20 |
| github_events | JSON+gzip | 9501 | 17.8% | 0.51 | 0.31 |
| github_events | JSON+zstd | 9201 | 17.3% | 0.20 | 0.30 |
| github_events | MessagePack | 48969 | 91.8% | 0.02 | 0.17 |
| github_events | deDUP | 28284 | 53.0% | 2.24 | 0.18 |
| github_events | deDUP+zstd | 10856 | 20.4% | 2.49 | 0.27 |
| github_events | deDUP L4 | 9850 | 18.5% | 0.48 | 0.16 |
| github_events | deDUP L4+zstd | 9859 | 18.5% | 0.53 | 0.21 |
| gsoc-2018 | JSON | 3070045 | 100.0% | 1.87 | 3.82 |
| gsoc-2018 | JSON+gzip | 1022982 | 33.3% | 75.38 | 13.10 |
| gsoc-2018 | JSON+zstd | 456089 | 14.9% | 7.96 | 5.60 |
| gsoc-2018 | MessagePack | 2991956 | 97.5% | 0.55 | 2.96 |
| gsoc-2018 | deDUP | 883793 | 28.8% | 46.56 | 5.32 |
| gsoc-2018 | deDUP+zstd | 434134 | 14.1% | 50.24 | 6.31 |
| gsoc-2018 | deDUP L4 | 405232 | 13.2% | 20.15 | 3.73 |
| gsoc-2018 | deDUP L4+zstd | 405250 | 13.2% | 21.06 | 4.10 |
| instruments | JSON | 108313 | 100.0% | 0.12 | 0.79 |
| instruments | JSON+gzip | 2958 | 2.7% | 0.45 | 0.86 |
| instruments | JSON+zstd | 3115 | 2.9% | 0.27 | 0.89 |
| instruments | MessagePack | 84565 | 78.1% | 0.09 | 0.69 |
| instruments | deDUP | 9184 | 8.5% | 0.26 | 0.23 |
| instruments | deDUP+zstd | 2516 | 2.3% | 0.34 | 0.30 |
| instruments | deDUP L4 | 2919 | 2.7% | 0.50 | 0.31 |
| instruments | deDUP L4+zstd | 2928 | 2.7% | 0.53 | 0.39 |
| marine_ik | JSON | 1846639 | 100.0% | 4.74 | 11.78 |
| marine_ik | JSON+gzip | 413525 | 22.4% | 55.14 | 15.84 |
| marine_ik | JSON+zstd | 438071 | 23.7% | 10.18 | 13.43 |
| marine_ik | MessagePack | 1549146 | 83.9% | 2.10 | 9.10 |
| marine_ik | deDUP | 787197 | 42.6% | 12.22 | 4.96 |
| marine_ik | deDUP+zstd | 443033 | 24.0% | 14.44 | 5.89 |
| marine_ik | deDUP L4 | 307246 | 16.6% | 13.86 | 8.21 |
| marine_ik | deDUP L4+zstd | 307261 | 16.6% | 13.68 | 7.87 |
| mesh | JSON | 650576 | 100.0% | 1.28 | 1.44 |
| mesh | JSON+gzip | 185393 | 28.5% | 21.03 | 3.23 |
| mesh | JSON+zstd | 184378 | 28.3% | 3.62 | 2.32 |
| mesh | MessagePack | 413633 | 63.6% | 0.37 | 0.84 |
| mesh | deDUP | 303863 | 46.7% | 3.81 | 0.86 |
| mesh | deDUP+zstd | 201853 | 31.0% | 4.30 | 1.29 |
| mesh | deDUP L4 | 124618 | 19.2% | 3.95 | 1.77 |
| mesh | deDUP L4+zstd | 124627 | 19.2% | 4.06 | 1.88 |
| numbers | JSON | 150122 | 100.0% | 0.24 | 0.29 |
| numbers | JSON+gzip | 68485 | 45.6% | 5.67 | 0.83 |
| numbers | JSON+zstd | 67750 | 45.1% | 1.07 | 0.50 |
| numbers | MessagePack | 90012 | 60.0% | 0.04 | 0.17 |
| numbers | deDUP | 79871 | 53.2% | 1.08 | 0.10 |
| numbers | deDUP+zstd | 67702 | 45.1% | 1.26 | 0.27 |
| numbers | deDUP L4 | 53659 | 35.7% | 1.01 | 0.40 |
| numbers | deDUP L4+zstd | 53668 | 35.7% | 1.18 | 0.48 |
| random | JSON | 461466 | 100.0% | 0.48 | 2.76 |
| random | JSON+gzip | 69563 | 15.1% | 5.93 | 3.47 |
| random | JSON+zstd | 65184 | 14.1% | 1.18 | 3.12 |
| random | MessagePack | 380054 | 82.4% | 0.36 | 2.44 |
| random | deDUP | 124749 | 27.0% | 5.16 | 1.30 |
| random | deDUP+zstd | 50518 | 10.9% | 5.77 | 1.55 |
| random | deDUP L4 | 44842 | 9.7% | 3.50 | 1.74 |
| random | deDUP L4+zstd | 43419 | 9.4% | 3.50 | 1.85 |
| semanticscholar-corpus | JSON | 8588350 | 100.0% | 6.76 | 26.54 |
| semanticscholar-corpus | JSON+gzip | 3516616 | 40.9% | 183.57 | 56.91 |
| semanticscholar-corpus | JSON+zstd | 3402671 | 39.6% | 44.29 | 37.05 |
| semanticscholar-corpus | MessagePack | 8020385 | 93.4% | 4.28 | 23.31 |
| semanticscholar-corpus | deDUP | 6055070 | 70.5% | 166.24 | 33.03 |
| semanticscholar-corpus | deDUP+zstd | 3738469 | 43.5% | 193.42 | 44.03 |
| semanticscholar-corpus | deDUP L4 | 2784361 | 32.4% | 93.77 | 23.38 |
| semanticscholar-corpus | deDUP L4+zstd | 2784433 | 32.4% | 93.44 | 24.61 |
| twitter | JSON | 466906 | 100.0% | 0.31 | 2.07 |
| twitter | JSON+gzip | 44225 | 9.5% | 3.04 | 2.43 |
| twitter | JSON+zstd | 40869 | 8.8% | 0.83 | 2.23 |
| twitter | MessagePack | 401510 | 86.0% | 0.21 | 1.77 |
| twitter | deDUP | 90298 | 19.3% | 11.51 | 0.84 |
| twitter | deDUP+zstd | 41525 | 8.9% | 12.13 | 1.10 |
| twitter | deDUP L4 | 39493 | 8.5% | 1.94 | 1.07 |
| twitter | deDUP L4+zstd | 39502 | 8.5% | 2.14 | 1.22 |
| update-center | JSON | 532959 | 100.0% | 0.44 | 2.59 |
| update-center | JSON+gzip | 118366 | 22.2% | 8.02 | 3.79 |
| update-center | JSON+zstd | 116695 | 21.9% | 1.77 | 3.28 |
| update-center | MessagePack | 475913 | 89.3% | 0.32 | 2.47 |
| update-center | deDUP | 245847 | 46.1% | 25.61 | 2.42 |
| update-center | deDUP+zstd | 127170 | 23.9% | 25.63 | 2.56 |
| update-center | deDUP L4 | 108066 | 20.3% | 5.25 | 1.86 |
| update-center | deDUP L4+zstd | 108075 | 20.3% | 4.87 | 1.88 |
