# deDUP benchmark sul corpus simdjson-data

Tempi: mediana di 5 esecuzioni.

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| amazon_cellphones | JSON | 277674 | 100.0% | 0.18 | 0.60 |
| amazon_cellphones | JSON+gzip | 47961 | 17.3% | 3.44 | 1.13 |
| amazon_cellphones | JSON+zstd | 50439 | 18.2% | 0.97 | 0.99 |
| amazon_cellphones | MessagePack | 269513 | 97.1% | 0.10 | 0.51 |
| amazon_cellphones | deDUP | 175124 | 63.1% | 15.95 | 1.58 |
| amazon_cellphones | deDUP+zstd | 57177 | 20.6% | 15.51 | 1.45 |
| amazon_cellphones | deDUP L4 | 51580 | 18.6% | 4.79 | 1.80 |
| amazon_cellphones | deDUP L4+zstd | 51589 | 18.6% | 5.24 | 2.06 |
| apache_builds | JSON | 94653 | 100.0% | 0.09 | 0.44 |
| apache_builds | JSON+gzip | 10270 | 10.9% | 1.02 | 0.53 |
| apache_builds | JSON+zstd | 11569 | 12.2% | 0.28 | 0.48 |
| apache_builds | MessagePack | 84082 | 88.8% | 0.07 | 0.35 |
| apache_builds | deDUP | 43192 | 45.6% | 5.24 | 0.48 |
| apache_builds | deDUP+zstd | 13566 | 14.3% | 5.68 | 0.59 |
| apache_builds | deDUP L4 | 14397 | 15.2% | 1.44 | 0.61 |
| apache_builds | deDUP L4+zstd | 14022 | 14.8% | 1.84 | 0.64 |
| canada | JSON | 2063469 | 100.0% | 3.10 | 6.51 |
| canada | JSON+gzip | 547361 | 26.5% | 64.82 | 12.42 |
| canada | JSON+zstd | 563121 | 27.3% | 11.10 | 8.77 |
| canada | MessagePack | 1056793 | 51.2% | 1.25 | 4.23 |
| canada | deDUP | 949049 | 46.0% | 24.95 | 3.19 |
| canada | deDUP+zstd | 583041 | 28.3% | 28.47 | 4.82 |
| canada | deDUP L4 | 625111 | 30.3% | 26.83 | 11.63 |
| canada | deDUP L4+zstd | 625132 | 30.3% | 27.34 | 11.83 |
| citm_catalog | JSON | 500299 | 100.0% | 0.59 | 3.78 |
| citm_catalog | JSON+gzip | 16041 | 3.2% | 2.16 | 7.25 |
| citm_catalog | JSON+zstd | 12346 | 2.5% | 1.21 | 4.08 |
| citm_catalog | MessagePack | 342473 | 68.5% | 0.42 | 3.54 |
| citm_catalog | deDUP | 58534 | 11.7% | 1.58 | 2.15 |
| citm_catalog | deDUP+zstd | 12046 | 2.4% | 3.22 | 1.87 |
| citm_catalog | deDUP L4 | 13210 | 2.6% | 7.98 | 2.73 |
| citm_catalog | deDUP L4+zstd | 10666 | 2.1% | 3.68 | 3.24 |
| github_events | JSON | 53329 | 100.0% | 0.04 | 0.20 |
| github_events | JSON+gzip | 9501 | 17.8% | 0.56 | 0.32 |
| github_events | JSON+zstd | 9201 | 17.3% | 0.22 | 0.55 |
| github_events | MessagePack | 48969 | 91.8% | 0.02 | 0.18 |
| github_events | deDUP | 28284 | 53.0% | 3.36 | 0.19 |
| github_events | deDUP+zstd | 10856 | 20.4% | 2.96 | 0.26 |
| github_events | deDUP L4 | 11156 | 20.9% | 0.98 | 0.32 |
| github_events | deDUP L4+zstd | 10789 | 20.2% | 1.00 | 0.41 |
| gsoc-2018 | JSON | 3070045 | 100.0% | 1.91 | 3.88 |
| gsoc-2018 | JSON+gzip | 1022982 | 33.3% | 76.91 | 13.41 |
| gsoc-2018 | JSON+zstd | 456089 | 14.9% | 8.37 | 5.99 |
| gsoc-2018 | MessagePack | 2991956 | 97.5% | 1.02 | 3.07 |
| gsoc-2018 | deDUP | 883793 | 28.8% | 49.48 | 5.54 |
| gsoc-2018 | deDUP+zstd | 434134 | 14.1% | 52.29 | 6.89 |
| gsoc-2018 | deDUP L4 | 435393 | 14.2% | 48.65 | 16.88 |
| gsoc-2018 | deDUP L4+zstd | 435411 | 14.2% | 52.37 | 16.96 |
| instruments | JSON | 108313 | 100.0% | 0.12 | 0.80 |
| instruments | JSON+gzip | 2958 | 2.7% | 0.45 | 0.89 |
| instruments | JSON+zstd | 3115 | 2.9% | 0.25 | 0.89 |
| instruments | MessagePack | 84565 | 78.1% | 0.09 | 0.71 |
| instruments | deDUP | 9184 | 8.5% | 0.27 | 0.23 |
| instruments | deDUP+zstd | 2515 | 2.3% | 0.33 | 0.30 |
| instruments | deDUP L4 | 3766 | 3.5% | 0.90 | 0.55 |
| instruments | deDUP L4+zstd | 3043 | 2.8% | 0.95 | 0.64 |
| marine_ik | JSON | 1846639 | 100.0% | 4.91 | 14.58 |
| marine_ik | JSON+gzip | 413525 | 22.4% | 56.99 | 17.52 |
| marine_ik | JSON+zstd | 438071 | 23.7% | 21.30 | 24.97 |
| marine_ik | MessagePack | 1549146 | 83.9% | 2.89 | 13.50 |
| marine_ik | deDUP | 787197 | 42.6% | 26.21 | 5.93 |
| marine_ik | deDUP+zstd | 443033 | 24.0% | 23.14 | 6.79 |
| marine_ik | deDUP L4 | 315177 | 17.1% | 46.45 | 20.13 |
| marine_ik | deDUP L4+zstd | 315192 | 17.1% | 44.78 | 20.21 |
| mesh | JSON | 650576 | 100.0% | 1.26 | 1.77 |
| mesh | JSON+gzip | 185393 | 28.5% | 21.49 | 3.25 |
| mesh | JSON+zstd | 184378 | 28.3% | 3.82 | 2.59 |
| mesh | MessagePack | 413633 | 63.6% | 0.37 | 0.94 |
| mesh | deDUP | 303863 | 46.7% | 5.46 | 0.78 |
| mesh | deDUP+zstd | 201853 | 31.0% | 6.35 | 1.39 |
| mesh | deDUP L4 | 126517 | 19.4% | 9.78 | 5.45 |
| mesh | deDUP L4+zstd | 126526 | 19.4% | 10.34 | 5.95 |
| numbers | JSON | 150122 | 100.0% | 0.24 | 0.25 |
| numbers | JSON+gzip | 68485 | 45.6% | 5.91 | 0.82 |
| numbers | JSON+zstd | 67750 | 45.1% | 1.10 | 0.44 |
| numbers | MessagePack | 90012 | 60.0% | 0.04 | 0.18 |
| numbers | deDUP | 79871 | 53.2% | 1.87 | 0.10 |
| numbers | deDUP+zstd | 67702 | 45.1% | 2.22 | 0.32 |
| numbers | deDUP L4 | 55147 | 36.7% | 2.14 | 1.11 |
| numbers | deDUP L4+zstd | 54224 | 36.1% | 2.32 | 1.18 |
| random | JSON | 461466 | 100.0% | 0.55 | 3.21 |
| random | JSON+gzip | 69563 | 15.1% | 6.02 | 3.56 |
| random | JSON+zstd | 65184 | 14.1% | 1.23 | 3.13 |
| random | MessagePack | 380054 | 82.4% | 0.37 | 2.55 |
| random | deDUP | 124749 | 27.0% | 5.38 | 1.42 |
| random | deDUP+zstd | 50518 | 10.9% | 6.64 | 1.72 |
| random | deDUP L4 | 48307 | 10.5% | 6.60 | 3.11 |
| random | deDUP L4+zstd | 46429 | 10.1% | 6.32 | 3.24 |
| semanticscholar-corpus | JSON | 8588350 | 100.0% | 8.04 | 26.18 |
| semanticscholar-corpus | JSON+gzip | 3516616 | 40.9% | 189.02 | 58.77 |
| semanticscholar-corpus | JSON+zstd | 3402671 | 39.6% | 43.79 | 37.12 |
| semanticscholar-corpus | MessagePack | 8020385 | 93.4% | 3.98 | 23.00 |
| semanticscholar-corpus | deDUP | 6055070 | 70.5% | 167.41 | 37.86 |
| semanticscholar-corpus | deDUP+zstd | 3738470 | 43.5% | 198.55 | 41.84 |
| semanticscholar-corpus | deDUP L4 | 2870502 | 33.4% | 318.51 | 62.70 |
| semanticscholar-corpus | deDUP L4+zstd | 2870574 | 33.4% | 284.75 | 64.05 |
| twitter | JSON | 466906 | 100.0% | 0.33 | 1.98 |
| twitter | JSON+gzip | 44225 | 9.5% | 3.06 | 2.42 |
| twitter | JSON+zstd | 40869 | 8.8% | 0.82 | 2.18 |
| twitter | MessagePack | 401510 | 86.0% | 0.21 | 1.76 |
| twitter | deDUP | 90298 | 19.3% | 11.17 | 0.89 |
| twitter | deDUP+zstd | 41526 | 8.9% | 11.45 | 1.03 |
| twitter | deDUP L4 | 43101 | 9.2% | 4.34 | 1.95 |
| twitter | deDUP L4+zstd | 43110 | 9.2% | 4.42 | 2.08 |
| update-center | JSON | 532959 | 100.0% | 0.47 | 2.49 |
| update-center | JSON+gzip | 118366 | 22.2% | 8.12 | 3.62 |
| update-center | JSON+zstd | 116695 | 21.9% | 1.84 | 2.90 |
| update-center | MessagePack | 475913 | 89.3% | 0.31 | 2.27 |
| update-center | deDUP | 245847 | 46.1% | 26.85 | 2.51 |
| update-center | deDUP+zstd | 127171 | 23.9% | 24.80 | 2.57 |
| update-center | deDUP L4 | 120520 | 22.6% | 8.14 | 3.32 |
| update-center | deDUP L4+zstd | 117271 | 22.0% | 8.27 | 3.60 |
