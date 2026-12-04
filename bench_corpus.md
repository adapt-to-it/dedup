# deDUP benchmark sul corpus simdjson-data

Tempi: mediana di 5 esecuzioni.

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| amazon_cellphones | JSON | 277674 | 100.0% | 0.21 | 0.58 |
| amazon_cellphones | JSON+gzip | 47961 | 17.3% | 3.34 | 1.11 |
| amazon_cellphones | JSON+zstd | 50439 | 18.2% | 0.74 | 0.90 |
| amazon_cellphones | MessagePack | 269513 | 97.1% | 0.10 | 0.53 |
| amazon_cellphones | deDUP | 175280 | 63.1% | 13.98 | 1.18 |
| amazon_cellphones | deDUP+zstd | 57245 | 20.6% | 14.33 | 1.35 |
| amazon_cellphones | deDUP L4 | 68642 | 24.7% | 16.41 | 2.58 |
| amazon_cellphones | deDUP L4+zstd | 63526 | 22.9% | 16.43 | 2.53 |
| apache_builds | JSON | 94653 | 100.0% | 0.08 | 0.38 |
| apache_builds | JSON+gzip | 10270 | 10.9% | 0.86 | 0.50 |
| apache_builds | JSON+zstd | 11569 | 12.2% | 0.24 | 0.45 |
| apache_builds | MessagePack | 84082 | 88.8% | 0.06 | 0.32 |
| apache_builds | deDUP | 43192 | 45.6% | 4.85 | 0.47 |
| apache_builds | deDUP+zstd | 13566 | 14.3% | 4.96 | 0.55 |
| apache_builds | deDUP L4 | 16637 | 17.6% | 5.59 | 0.77 |
| apache_builds | deDUP L4+zstd | 15755 | 16.6% | 5.73 | 0.81 |
| canada | JSON | 2063469 | 100.0% | 2.86 | 6.42 |
| canada | JSON+gzip | 547361 | 26.5% | 62.67 | 11.77 |
| canada | JSON+zstd | 563121 | 27.3% | 10.27 | 8.68 |
| canada | MessagePack | 1056793 | 51.2% | 1.07 | 4.14 |
| canada | deDUP | 986927 | 47.8% | 13.24 | 3.23 |
| canada | deDUP+zstd | 560816 | 27.2% | 18.49 | 4.38 |
| canada | deDUP L4 | 683598 | 33.1% | 27.03 | 10.67 |
| canada | deDUP L4+zstd | 623326 | 30.2% | 30.03 | 12.32 |
| citm_catalog | JSON | 500299 | 100.0% | 0.52 | 3.78 |
| citm_catalog | JSON+gzip | 16041 | 3.2% | 2.17 | 4.27 |
| citm_catalog | JSON+zstd | 12346 | 2.5% | 0.83 | 4.16 |
| citm_catalog | MessagePack | 342473 | 68.5% | 0.43 | 3.28 |
| citm_catalog | deDUP | 58534 | 11.7% | 1.57 | 1.31 |
| citm_catalog | deDUP+zstd | 12046 | 2.4% | 1.83 | 1.49 |
| citm_catalog | deDUP L4 | 19557 | 3.9% | 2.58 | 1.73 |
| citm_catalog | deDUP L4+zstd | 11959 | 2.4% | 2.95 | 1.91 |
| github_events | JSON | 53329 | 100.0% | 0.04 | 0.19 |
| github_events | JSON+gzip | 9501 | 17.8% | 0.55 | 0.29 |
| github_events | JSON+zstd | 9201 | 17.3% | 0.21 | 0.38 |
| github_events | MessagePack | 48969 | 91.8% | 0.02 | 0.17 |
| github_events | deDUP | 28284 | 53.0% | 2.24 | 0.20 |
| github_events | deDUP+zstd | 10856 | 20.4% | 2.35 | 0.26 |
| github_events | deDUP L4 | 19832 | 37.2% | 3.68 | 0.38 |
| github_events | deDUP L4+zstd | 12552 | 23.5% | 3.76 | 0.45 |
| gsoc-2018 | JSON | 3070045 | 100.0% | 1.70 | 4.05 |
| gsoc-2018 | JSON+gzip | 1022982 | 33.3% | 76.27 | 13.20 |
| gsoc-2018 | JSON+zstd | 456089 | 14.9% | 7.89 | 6.22 |
| gsoc-2018 | MessagePack | 2991956 | 97.5% | 0.68 | 3.06 |
| gsoc-2018 | deDUP | 871048 | 28.4% | 63.01 | 5.50 |
| gsoc-2018 | deDUP+zstd | 430201 | 14.0% | 65.84 | 6.33 |
| gsoc-2018 | deDUP L4 | 656159 | 21.4% | 72.92 | 11.58 |
| gsoc-2018 | deDUP L4+zstd | 461687 | 15.0% | 75.69 | 12.32 |
| instruments | JSON | 108313 | 100.0% | 0.11 | 0.82 |
| instruments | JSON+gzip | 2958 | 2.7% | 0.43 | 0.86 |
| instruments | JSON+zstd | 3115 | 2.9% | 0.23 | 0.85 |
| instruments | MessagePack | 84565 | 78.1% | 0.09 | 0.71 |
| instruments | deDUP | 9184 | 8.5% | 0.26 | 0.24 |
| instruments | deDUP+zstd | 2515 | 2.3% | 0.31 | 0.29 |
| instruments | deDUP L4 | 3618 | 3.3% | 0.85 | 0.49 |
| instruments | deDUP L4+zstd | 2776 | 2.6% | 1.00 | 0.52 |
| marine_ik | JSON | 1846639 | 100.0% | 4.80 | 12.08 |
| marine_ik | JSON+gzip | 413525 | 22.4% | 56.31 | 16.02 |
| marine_ik | JSON+zstd | 438071 | 23.7% | 11.02 | 13.61 |
| marine_ik | MessagePack | 1549146 | 83.9% | 2.23 | 9.90 |
| marine_ik | deDUP | 1031805 | 55.9% | 13.09 | 4.94 |
| marine_ik | deDUP+zstd | 595496 | 32.2% | 17.72 | 6.25 |
| marine_ik | deDUP L4 | 634521 | 34.4% | 29.64 | 13.39 |
| marine_ik | deDUP L4+zstd | 624945 | 33.8% | 29.79 | 13.91 |
| mesh | JSON | 650576 | 100.0% | 1.26 | 1.49 |
| mesh | JSON+gzip | 185393 | 28.5% | 21.48 | 3.39 |
| mesh | JSON+zstd | 184378 | 28.3% | 3.71 | 2.43 |
| mesh | MessagePack | 413633 | 63.6% | 0.38 | 0.97 |
| mesh | deDUP | 325336 | 50.0% | 3.81 | 0.86 |
| mesh | deDUP+zstd | 196939 | 30.3% | 5.37 | 1.22 |
| mesh | deDUP L4 | 168292 | 25.9% | 9.60 | 3.15 |
| mesh | deDUP L4+zstd | 158852 | 24.4% | 9.41 | 3.37 |
| numbers | JSON | 150122 | 100.0% | 0.22 | 0.25 |
| numbers | JSON+gzip | 68485 | 45.6% | 6.07 | 0.84 |
| numbers | JSON+zstd | 67750 | 45.1% | 1.29 | 0.45 |
| numbers | MessagePack | 90012 | 60.0% | 0.04 | 0.11 |
| numbers | deDUP | 90024 | 60.0% | 1.07 | 0.05 |
| numbers | deDUP+zstd | 80745 | 53.8% | 1.27 | 0.27 |
| numbers | deDUP L4 | 67898 | 45.2% | 2.24 | 0.48 |
| numbers | deDUP L4+zstd | 67907 | 45.2% | 2.39 | 0.58 |
| random | JSON | 461466 | 100.0% | 0.44 | 2.92 |
| random | JSON+gzip | 69563 | 15.1% | 6.06 | 3.63 |
| random | JSON+zstd | 65184 | 14.1% | 1.30 | 3.18 |
| random | MessagePack | 380054 | 82.4% | 0.36 | 2.50 |
| random | deDUP | 124749 | 27.0% | 5.21 | 1.29 |
| random | deDUP+zstd | 50518 | 10.9% | 5.96 | 1.51 |
| random | deDUP L4 | 47548 | 10.3% | 7.27 | 2.64 |
| random | deDUP L4+zstd | 44243 | 9.6% | 7.49 | 2.79 |
| semanticscholar-corpus | JSON | 8588350 | 100.0% | 8.14 | 27.84 |
| semanticscholar-corpus | JSON+gzip | 3516616 | 40.9% | 188.10 | 68.43 |
| semanticscholar-corpus | JSON+zstd | 3402671 | 39.6% | 48.93 | 40.70 |
| semanticscholar-corpus | MessagePack | 8020385 | 93.4% | 5.59 | 25.67 |
| semanticscholar-corpus | deDUP | 5822365 | 67.8% | 609.72 | 34.44 |
| semanticscholar-corpus | deDUP+zstd | 3682180 | 42.9% | 569.72 | 40.90 |
| semanticscholar-corpus | deDUP L4 | 3537972 | 41.2% | 670.45 | 91.68 |
| semanticscholar-corpus | deDUP L4+zstd | 3504006 | 40.8% | 636.95 | 97.38 |
| twitter | JSON | 466906 | 100.0% | 0.34 | 1.97 |
| twitter | JSON+gzip | 44225 | 9.5% | 3.12 | 2.45 |
| twitter | JSON+zstd | 40869 | 8.8% | 0.78 | 2.45 |
| twitter | MessagePack | 401510 | 86.0% | 0.23 | 1.80 |
| twitter | deDUP | 90303 | 19.3% | 11.95 | 0.94 |
| twitter | deDUP+zstd | 41535 | 8.9% | 11.38 | 1.02 |
| twitter | deDUP L4 | 57650 | 12.3% | 14.86 | 1.66 |
| twitter | deDUP L4+zstd | 48207 | 10.3% | 17.21 | 1.97 |
| update-center | JSON | 532959 | 100.0% | 0.47 | 2.66 |
| update-center | JSON+gzip | 118366 | 22.2% | 8.04 | 3.91 |
| update-center | JSON+zstd | 116695 | 21.9% | 1.86 | 3.08 |
| update-center | MessagePack | 475913 | 89.3% | 0.36 | 2.32 |
| update-center | deDUP | 241600 | 45.3% | 26.07 | 2.22 |
| update-center | deDUP+zstd | 123773 | 23.2% | 29.80 | 2.63 |
| update-center | deDUP L4 | 144210 | 27.1% | 34.70 | 4.33 |
| update-center | deDUP L4+zstd | 128058 | 24.0% | 34.14 | 4.43 |
