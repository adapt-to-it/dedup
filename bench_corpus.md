# deDUP benchmark sul corpus simdjson-data

Tempi: mediana di 5 esecuzioni.

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| amazon_cellphones | JSON | 277674 | 100.0% | 0.19 | 0.54 |
| amazon_cellphones | JSON+gzip | 47961 | 17.3% | 3.34 | 0.97 |
| amazon_cellphones | JSON+zstd | 50439 | 18.2% | 0.76 | 0.76 |
| amazon_cellphones | MessagePack | 269513 | 97.1% | 0.08 | 0.51 |
| amazon_cellphones | deDUP | 175124 | 63.1% | 14.02 | 1.20 |
| amazon_cellphones | deDUP+zstd | 57177 | 20.6% | 14.82 | 1.43 |
| amazon_cellphones | deDUP L4 | 51367 | 18.5% | 23.17 | 1.79 |
| amazon_cellphones | deDUP L4+zstd | 51376 | 18.5% | 28.94 | 1.86 |
| apache_builds | JSON | 94653 | 100.0% | 0.08 | 0.41 |
| apache_builds | JSON+gzip | 10270 | 10.9% | 0.92 | 0.52 |
| apache_builds | JSON+zstd | 11569 | 12.2% | 0.28 | 0.50 |
| apache_builds | MessagePack | 84082 | 88.8% | 0.06 | 0.33 |
| apache_builds | deDUP | 43192 | 45.6% | 5.10 | 0.49 |
| apache_builds | deDUP+zstd | 13566 | 14.3% | 5.56 | 0.55 |
| apache_builds | deDUP L4 | 14390 | 15.2% | 7.41 | 0.59 |
| apache_builds | deDUP L4+zstd | 14001 | 14.8% | 7.92 | 0.71 |
| canada | JSON | 2063469 | 100.0% | 2.84 | 6.55 |
| canada | JSON+gzip | 547361 | 26.5% | 65.67 | 11.93 |
| canada | JSON+zstd | 563121 | 27.3% | 10.55 | 9.08 |
| canada | MessagePack | 1056793 | 51.2% | 1.41 | 3.80 |
| canada | deDUP | 949049 | 46.0% | 24.34 | 3.42 |
| canada | deDUP+zstd | 583041 | 28.3% | 28.75 | 4.67 |
| canada | deDUP L4 | 625111 | 30.3% | 26.95 | 11.62 |
| canada | deDUP L4+zstd | 625132 | 30.3% | 26.91 | 11.87 |
| citm_catalog | JSON | 500299 | 100.0% | 0.52 | 4.17 |
| citm_catalog | JSON+gzip | 16041 | 3.2% | 2.53 | 4.45 |
| citm_catalog | JSON+zstd | 12346 | 2.5% | 0.98 | 4.14 |
| citm_catalog | MessagePack | 342473 | 68.5% | 0.41 | 3.41 |
| citm_catalog | deDUP | 58534 | 11.7% | 1.58 | 1.26 |
| citm_catalog | deDUP+zstd | 12046 | 2.4% | 1.68 | 1.49 |
| citm_catalog | deDUP L4 | 13213 | 2.6% | 3.06 | 2.51 |
| citm_catalog | deDUP L4+zstd | 10161 | 2.0% | 3.14 | 2.67 |
| github_events | JSON | 53329 | 100.0% | 0.04 | 0.21 |
| github_events | JSON+gzip | 9501 | 17.8% | 0.54 | 0.29 |
| github_events | JSON+zstd | 9201 | 17.3% | 0.22 | 0.27 |
| github_events | MessagePack | 48969 | 91.8% | 0.02 | 0.17 |
| github_events | deDUP | 28284 | 53.0% | 2.28 | 0.18 |
| github_events | deDUP+zstd | 10856 | 20.4% | 2.42 | 0.22 |
| github_events | deDUP L4 | 13306 | 25.0% | 6.14 | 0.38 |
| github_events | deDUP L4+zstd | 11215 | 21.0% | 6.26 | 0.41 |
| gsoc-2018 | JSON | 3070045 | 100.0% | 1.83 | 4.07 |
| gsoc-2018 | JSON+gzip | 1022982 | 33.3% | 76.25 | 13.15 |
| gsoc-2018 | JSON+zstd | 456089 | 14.9% | 7.98 | 6.12 |
| gsoc-2018 | MessagePack | 2991956 | 97.5% | 0.61 | 2.91 |
| gsoc-2018 | deDUP | 883793 | 28.8% | 48.09 | 5.56 |
| gsoc-2018 | deDUP+zstd | 434134 | 14.1% | 53.75 | 6.41 |
| gsoc-2018 | deDUP L4 | 434308 | 14.1% | 111.69 | 15.90 |
| gsoc-2018 | deDUP L4+zstd | 434326 | 14.1% | 110.96 | 16.18 |
| instruments | JSON | 108313 | 100.0% | 0.12 | 0.79 |
| instruments | JSON+gzip | 2958 | 2.7% | 0.44 | 0.88 |
| instruments | JSON+zstd | 3115 | 2.9% | 0.25 | 0.94 |
| instruments | MessagePack | 84565 | 78.1% | 0.08 | 0.70 |
| instruments | deDUP | 9184 | 8.5% | 0.26 | 0.22 |
| instruments | deDUP+zstd | 2515 | 2.3% | 0.32 | 0.27 |
| instruments | deDUP L4 | 3666 | 3.4% | 0.91 | 0.56 |
| instruments | deDUP L4+zstd | 2756 | 2.5% | 1.05 | 0.61 |
| marine_ik | JSON | 1846639 | 100.0% | 4.69 | 12.50 |
| marine_ik | JSON+gzip | 413525 | 22.4% | 55.22 | 15.82 |
| marine_ik | JSON+zstd | 438071 | 23.7% | 10.29 | 13.80 |
| marine_ik | MessagePack | 1549146 | 83.9% | 1.85 | 10.17 |
| marine_ik | deDUP | 787197 | 42.6% | 16.97 | 5.17 |
| marine_ik | deDUP+zstd | 443033 | 24.0% | 19.00 | 6.19 |
| marine_ik | deDUP L4 | 311780 | 16.9% | 34.35 | 19.71 |
| marine_ik | deDUP L4+zstd | 310717 | 16.8% | 34.40 | 20.48 |
| mesh | JSON | 650576 | 100.0% | 1.26 | 1.49 |
| mesh | JSON+gzip | 185393 | 28.5% | 21.19 | 3.43 |
| mesh | JSON+zstd | 184378 | 28.3% | 3.67 | 2.39 |
| mesh | MessagePack | 413633 | 63.6% | 0.36 | 0.99 |
| mesh | deDUP | 303863 | 46.7% | 5.67 | 0.92 |
| mesh | deDUP+zstd | 201853 | 31.0% | 6.18 | 1.37 |
| mesh | deDUP L4 | 126517 | 19.4% | 9.67 | 5.47 |
| mesh | deDUP L4+zstd | 126526 | 19.4% | 9.95 | 5.50 |
| numbers | JSON | 150122 | 100.0% | 0.24 | 0.33 |
| numbers | JSON+gzip | 68485 | 45.6% | 5.66 | 0.86 |
| numbers | JSON+zstd | 67750 | 45.1% | 1.10 | 0.43 |
| numbers | MessagePack | 90012 | 60.0% | 0.04 | 0.09 |
| numbers | deDUP | 79871 | 53.2% | 1.86 | 0.11 |
| numbers | deDUP+zstd | 67702 | 45.1% | 2.01 | 0.29 |
| numbers | deDUP L4 | 55147 | 36.7% | 2.30 | 1.11 |
| numbers | deDUP L4+zstd | 54224 | 36.1% | 2.50 | 1.19 |
| random | JSON | 461466 | 100.0% | 0.44 | 2.84 |
| random | JSON+gzip | 69563 | 15.1% | 5.88 | 3.52 |
| random | JSON+zstd | 65184 | 14.1% | 1.22 | 3.14 |
| random | MessagePack | 380054 | 82.4% | 0.37 | 2.47 |
| random | deDUP | 124749 | 27.0% | 5.51 | 1.36 |
| random | deDUP+zstd | 50518 | 10.9% | 6.29 | 1.73 |
| random | deDUP L4 | 42693 | 9.3% | 14.14 | 2.44 |
| random | deDUP L4+zstd | 39552 | 8.6% | 13.51 | 2.57 |
| semanticscholar-corpus | JSON | 8588350 | 100.0% | 8.15 | 26.82 |
| semanticscholar-corpus | JSON+gzip | 3516616 | 40.9% | 192.12 | 59.27 |
| semanticscholar-corpus | JSON+zstd | 3402671 | 39.6% | 43.62 | 36.14 |
| semanticscholar-corpus | MessagePack | 8020385 | 93.4% | 4.42 | 23.27 |
| semanticscholar-corpus | deDUP | 6055070 | 70.5% | 165.42 | 33.18 |
| semanticscholar-corpus | deDUP+zstd | 3738470 | 43.5% | 191.25 | 40.75 |
| semanticscholar-corpus | deDUP L4 | 2867333 | 33.4% | 1004.02 | 63.29 |
| semanticscholar-corpus | deDUP L4+zstd | 2867405 | 33.4% | 863.71 | 66.53 |
| twitter | JSON | 466906 | 100.0% | 0.31 | 2.11 |
| twitter | JSON+gzip | 44225 | 9.5% | 3.27 | 2.56 |
| twitter | JSON+zstd | 40869 | 8.8% | 0.84 | 2.38 |
| twitter | MessagePack | 401510 | 86.0% | 0.22 | 1.78 |
| twitter | deDUP | 90298 | 19.3% | 11.57 | 0.84 |
| twitter | deDUP+zstd | 41526 | 8.9% | 12.74 | 1.04 |
| twitter | deDUP L4 | 44378 | 9.5% | 22.77 | 2.03 |
| twitter | deDUP L4+zstd | 41936 | 9.0% | 21.31 | 2.21 |
| update-center | JSON | 532959 | 100.0% | 0.50 | 2.63 |
| update-center | JSON+gzip | 118366 | 22.2% | 8.11 | 3.64 |
| update-center | JSON+zstd | 116695 | 21.9% | 1.85 | 3.08 |
| update-center | MessagePack | 475913 | 89.3% | 0.34 | 2.30 |
| update-center | deDUP | 245847 | 46.1% | 26.25 | 2.27 |
| update-center | deDUP+zstd | 127171 | 23.9% | 25.67 | 2.74 |
| update-center | deDUP L4 | 122465 | 23.0% | 40.24 | 3.42 |
| update-center | deDUP L4+zstd | 119423 | 22.4% | 39.61 | 3.68 |
