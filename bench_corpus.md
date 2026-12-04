# deDUP benchmark sul corpus simdjson-data

Tempi: mediana di 5 esecuzioni.

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| amazon_cellphones | JSON | 277674 | 100.0% | 0.26 | 0.64 |
| amazon_cellphones | JSON+gzip | 47961 | 17.3% | 3.56 | 0.99 |
| amazon_cellphones | JSON+zstd | 50439 | 18.2% | 0.75 | 0.75 |
| amazon_cellphones | MessagePack | 269513 | 97.1% | 0.09 | 0.45 |
| amazon_cellphones | deDUP | 175124 | 63.1% | 13.39 | 1.14 |
| amazon_cellphones | deDUP+zstd | 57177 | 20.6% | 13.90 | 1.33 |
| amazon_cellphones | deDUP L4 | 51367 | 18.5% | 3.65 | 1.72 |
| amazon_cellphones | deDUP L4+zstd | 51376 | 18.5% | 3.89 | 1.75 |
| apache_builds | JSON | 94653 | 100.0% | 0.08 | 0.37 |
| apache_builds | JSON+gzip | 10270 | 10.9% | 0.86 | 0.51 |
| apache_builds | JSON+zstd | 11569 | 12.2% | 0.24 | 0.45 |
| apache_builds | MessagePack | 84082 | 88.8% | 0.06 | 0.32 |
| apache_builds | deDUP | 43192 | 45.6% | 4.89 | 0.47 |
| apache_builds | deDUP+zstd | 13566 | 14.3% | 5.18 | 0.55 |
| apache_builds | deDUP L4 | 14390 | 15.2% | 1.20 | 0.56 |
| apache_builds | deDUP L4+zstd | 14001 | 14.8% | 1.21 | 0.62 |
| canada | JSON | 2063469 | 100.0% | 2.76 | 5.98 |
| canada | JSON+gzip | 547361 | 26.5% | 62.39 | 11.40 |
| canada | JSON+zstd | 563121 | 27.3% | 9.77 | 7.79 |
| canada | MessagePack | 1056793 | 51.2% | 0.98 | 3.41 |
| canada | deDUP | 949049 | 46.0% | 24.53 | 2.95 |
| canada | deDUP+zstd | 583041 | 28.3% | 26.89 | 4.31 |
| canada | deDUP L4 | 625111 | 30.3% | 25.26 | 10.85 |
| canada | deDUP L4+zstd | 625132 | 30.3% | 25.97 | 11.09 |
| citm_catalog | JSON | 500299 | 100.0% | 0.48 | 3.73 |
| citm_catalog | JSON+gzip | 16041 | 3.2% | 1.96 | 4.10 |
| citm_catalog | JSON+zstd | 12346 | 2.5% | 0.74 | 3.94 |
| citm_catalog | MessagePack | 342473 | 68.5% | 0.42 | 3.12 |
| citm_catalog | deDUP | 58534 | 11.7% | 1.46 | 1.17 |
| citm_catalog | deDUP+zstd | 12046 | 2.4% | 1.69 | 1.30 |
| citm_catalog | deDUP L4 | 13213 | 2.6% | 2.87 | 2.42 |
| citm_catalog | deDUP L4+zstd | 10161 | 2.0% | 2.89 | 2.44 |
| github_events | JSON | 53329 | 100.0% | 0.04 | 0.19 |
| github_events | JSON+gzip | 9501 | 17.8% | 0.56 | 0.28 |
| github_events | JSON+zstd | 9201 | 17.3% | 0.24 | 0.31 |
| github_events | MessagePack | 48969 | 91.8% | 0.02 | 0.17 |
| github_events | deDUP | 28284 | 53.0% | 2.15 | 0.18 |
| github_events | deDUP+zstd | 10856 | 20.4% | 2.33 | 0.22 |
| github_events | deDUP L4 | 13306 | 25.0% | 1.83 | 0.34 |
| github_events | deDUP L4+zstd | 11215 | 21.0% | 1.93 | 0.39 |
| gsoc-2018 | JSON | 3070045 | 100.0% | 1.75 | 3.73 |
| gsoc-2018 | JSON+gzip | 1022982 | 33.3% | 74.76 | 13.14 |
| gsoc-2018 | JSON+zstd | 456089 | 14.9% | 7.56 | 5.49 |
| gsoc-2018 | MessagePack | 2991956 | 97.5% | 0.91 | 2.87 |
| gsoc-2018 | deDUP | 883793 | 28.8% | 45.35 | 5.28 |
| gsoc-2018 | deDUP+zstd | 434134 | 14.1% | 48.82 | 6.21 |
| gsoc-2018 | deDUP L4 | 434308 | 14.1% | 38.01 | 16.28 |
| gsoc-2018 | deDUP L4+zstd | 434326 | 14.1% | 42.19 | 16.31 |
| instruments | JSON | 108313 | 100.0% | 0.11 | 0.77 |
| instruments | JSON+gzip | 2958 | 2.7% | 0.45 | 0.85 |
| instruments | JSON+zstd | 3115 | 2.9% | 0.26 | 0.88 |
| instruments | MessagePack | 84565 | 78.1% | 0.09 | 0.70 |
| instruments | deDUP | 9184 | 8.5% | 0.25 | 0.23 |
| instruments | deDUP+zstd | 2515 | 2.3% | 0.31 | 0.25 |
| instruments | deDUP L4 | 3666 | 3.4% | 0.90 | 0.55 |
| instruments | deDUP L4+zstd | 2756 | 2.5% | 0.99 | 0.57 |
| marine_ik | JSON | 1846639 | 100.0% | 4.86 | 12.40 |
| marine_ik | JSON+gzip | 413525 | 22.4% | 54.91 | 15.89 |
| marine_ik | JSON+zstd | 438071 | 23.7% | 10.21 | 12.64 |
| marine_ik | MessagePack | 1549146 | 83.9% | 2.01 | 8.60 |
| marine_ik | deDUP | 787197 | 42.6% | 16.50 | 5.11 |
| marine_ik | deDUP+zstd | 443033 | 24.0% | 18.73 | 5.82 |
| marine_ik | deDUP L4 | 311780 | 16.9% | 32.15 | 19.89 |
| marine_ik | deDUP L4+zstd | 310717 | 16.8% | 32.84 | 19.55 |
| mesh | JSON | 650576 | 100.0% | 1.31 | 1.59 |
| mesh | JSON+gzip | 185393 | 28.5% | 20.81 | 3.04 |
| mesh | JSON+zstd | 184378 | 28.3% | 3.58 | 2.20 |
| mesh | MessagePack | 413633 | 63.6% | 0.35 | 0.95 |
| mesh | deDUP | 303863 | 46.7% | 5.15 | 0.82 |
| mesh | deDUP+zstd | 201853 | 31.0% | 5.86 | 1.26 |
| mesh | deDUP L4 | 126517 | 19.4% | 9.74 | 5.74 |
| mesh | deDUP L4+zstd | 126526 | 19.4% | 10.23 | 5.70 |
| numbers | JSON | 150122 | 100.0% | 0.24 | 0.27 |
| numbers | JSON+gzip | 68485 | 45.6% | 6.67 | 0.75 |
| numbers | JSON+zstd | 67750 | 45.1% | 1.09 | 0.50 |
| numbers | MessagePack | 90012 | 60.0% | 0.05 | 0.12 |
| numbers | deDUP | 79871 | 53.2% | 1.91 | 0.12 |
| numbers | deDUP+zstd | 67702 | 45.1% | 2.16 | 0.31 |
| numbers | deDUP L4 | 55147 | 36.7% | 2.26 | 1.24 |
| numbers | deDUP L4+zstd | 54224 | 36.1% | 2.40 | 1.22 |
| random | JSON | 461466 | 100.0% | 0.48 | 3.03 |
| random | JSON+gzip | 69563 | 15.1% | 6.34 | 3.69 |
| random | JSON+zstd | 65184 | 14.1% | 1.27 | 3.31 |
| random | MessagePack | 380054 | 82.4% | 0.35 | 2.56 |
| random | deDUP | 124749 | 27.0% | 5.77 | 1.35 |
| random | deDUP+zstd | 50518 | 10.9% | 6.44 | 1.61 |
| random | deDUP L4 | 47643 | 10.3% | 5.56 | 3.07 |
| random | deDUP L4+zstd | 45800 | 9.9% | 5.57 | 3.04 |
| semanticscholar-corpus | JSON | 8588350 | 100.0% | 9.01 | 27.75 |
| semanticscholar-corpus | JSON+gzip | 3516616 | 40.9% | 189.86 | 57.28 |
| semanticscholar-corpus | JSON+zstd | 3402671 | 39.6% | 41.33 | 36.25 |
| semanticscholar-corpus | MessagePack | 8020385 | 93.4% | 3.87 | 23.38 |
| semanticscholar-corpus | deDUP | 6055070 | 70.5% | 159.99 | 31.97 |
| semanticscholar-corpus | deDUP+zstd | 3738470 | 43.5% | 188.25 | 38.83 |
| semanticscholar-corpus | deDUP L4 | 2867333 | 33.4% | 267.09 | 62.69 |
| semanticscholar-corpus | deDUP L4+zstd | 2867405 | 33.4% | 315.98 | 66.65 |
| twitter | JSON | 466906 | 100.0% | 0.31 | 2.03 |
| twitter | JSON+gzip | 44225 | 9.5% | 3.54 | 2.58 |
| twitter | JSON+zstd | 40869 | 8.8% | 0.86 | 2.29 |
| twitter | MessagePack | 401510 | 86.0% | 0.21 | 1.84 |
| twitter | deDUP | 90298 | 19.3% | 12.09 | 0.93 |
| twitter | deDUP+zstd | 41526 | 8.9% | 11.07 | 0.99 |
| twitter | deDUP L4 | 44378 | 9.5% | 5.41 | 1.98 |
| twitter | deDUP L4+zstd | 41936 | 9.0% | 5.90 | 2.17 |
| update-center | JSON | 532959 | 100.0% | 0.55 | 2.52 |
| update-center | JSON+gzip | 118366 | 22.2% | 8.01 | 3.56 |
| update-center | JSON+zstd | 116695 | 21.9% | 1.72 | 2.89 |
| update-center | MessagePack | 475913 | 89.3% | 0.33 | 2.24 |
| update-center | deDUP | 245847 | 46.1% | 23.15 | 2.23 |
| update-center | deDUP+zstd | 127171 | 23.9% | 26.66 | 2.55 |
| update-center | deDUP L4 | 122465 | 23.0% | 8.25 | 3.35 |
| update-center | deDUP L4+zstd | 119423 | 22.4% | 8.44 | 3.40 |
