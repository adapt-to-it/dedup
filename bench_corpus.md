# deDUP benchmark sul corpus simdjson-data

Tempi: mediana di 5 esecuzioni.

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| amazon_cellphones | JSON | 277674 | 100.0% | 0.25 | 2.54 |
| amazon_cellphones | JSON+gzip | 47961 | 17.3% | 6.15 | 1.40 |
| amazon_cellphones | JSON+zstd | 50439 | 18.2% | 1.04 | 0.95 |
| amazon_cellphones | MessagePack | 269513 | 97.1% | 0.11 | 0.60 |
| amazon_cellphones | deDUP | 175124 | 63.1% | 16.13 | 1.25 |
| amazon_cellphones | deDUP+zstd | 57177 | 20.6% | 15.33 | 1.40 |
| amazon_cellphones | deDUP L4 | 68446 | 24.6% | 16.93 | 2.55 |
| amazon_cellphones | deDUP L4+zstd | 63431 | 22.8% | 17.14 | 2.54 |
| apache_builds | JSON | 94653 | 100.0% | 0.08 | 0.38 |
| apache_builds | JSON+gzip | 10270 | 10.9% | 0.88 | 0.52 |
| apache_builds | JSON+zstd | 11569 | 12.2% | 0.36 | 0.47 |
| apache_builds | MessagePack | 84082 | 88.8% | 0.06 | 0.33 |
| apache_builds | deDUP | 43192 | 45.6% | 5.02 | 0.50 |
| apache_builds | deDUP+zstd | 13566 | 14.3% | 5.30 | 0.56 |
| apache_builds | deDUP L4 | 16637 | 17.6% | 5.89 | 0.81 |
| apache_builds | deDUP L4+zstd | 15755 | 16.6% | 6.20 | 0.81 |
| canada | JSON | 2063469 | 100.0% | 3.11 | 6.57 |
| canada | JSON+gzip | 547361 | 26.5% | 65.79 | 12.33 |
| canada | JSON+zstd | 563121 | 27.3% | 10.95 | 9.28 |
| canada | MessagePack | 1056793 | 51.2% | 1.62 | 4.30 |
| canada | deDUP | 949049 | 46.0% | 24.13 | 3.32 |
| canada | deDUP+zstd | 583041 | 28.3% | 29.43 | 4.39 |
| canada | deDUP L4 | 672625 | 32.6% | 40.40 | 11.98 |
| canada | deDUP L4+zstd | 620677 | 30.1% | 39.64 | 12.31 |
| citm_catalog | JSON | 500299 | 100.0% | 0.48 | 3.92 |
| citm_catalog | JSON+gzip | 16041 | 3.2% | 2.18 | 4.15 |
| citm_catalog | JSON+zstd | 12346 | 2.5% | 0.92 | 4.47 |
| citm_catalog | MessagePack | 342473 | 68.5% | 0.48 | 3.58 |
| citm_catalog | deDUP | 58534 | 11.7% | 1.56 | 1.34 |
| citm_catalog | deDUP+zstd | 12046 | 2.4% | 1.83 | 1.51 |
| citm_catalog | deDUP L4 | 19557 | 3.9% | 2.88 | 1.80 |
| citm_catalog | deDUP L4+zstd | 11959 | 2.4% | 3.44 | 2.00 |
| github_events | JSON | 53329 | 100.0% | 0.04 | 0.20 |
| github_events | JSON+gzip | 9501 | 17.8% | 0.53 | 0.29 |
| github_events | JSON+zstd | 9201 | 17.3% | 0.25 | 0.34 |
| github_events | MessagePack | 48969 | 91.8% | 0.02 | 0.17 |
| github_events | deDUP | 28284 | 53.0% | 2.23 | 0.20 |
| github_events | deDUP+zstd | 10856 | 20.4% | 2.52 | 0.28 |
| github_events | deDUP L4 | 19832 | 37.2% | 3.82 | 0.36 |
| github_events | deDUP L4+zstd | 12552 | 23.5% | 4.12 | 0.40 |
| gsoc-2018 | JSON | 3070045 | 100.0% | 1.84 | 4.04 |
| gsoc-2018 | JSON+gzip | 1022982 | 33.3% | 78.99 | 13.90 |
| gsoc-2018 | JSON+zstd | 456089 | 14.9% | 8.54 | 6.53 |
| gsoc-2018 | MessagePack | 2991956 | 97.5% | 0.92 | 3.25 |
| gsoc-2018 | deDUP | 871048 | 28.4% | 64.45 | 5.76 |
| gsoc-2018 | deDUP+zstd | 430201 | 14.0% | 67.84 | 6.91 |
| gsoc-2018 | deDUP L4 | 656159 | 21.4% | 76.80 | 12.13 |
| gsoc-2018 | deDUP L4+zstd | 461687 | 15.0% | 77.29 | 12.42 |
| instruments | JSON | 108313 | 100.0% | 0.12 | 0.85 |
| instruments | JSON+gzip | 2958 | 2.7% | 0.50 | 0.89 |
| instruments | JSON+zstd | 3115 | 2.9% | 0.22 | 0.86 |
| instruments | MessagePack | 84565 | 78.1% | 0.10 | 0.73 |
| instruments | deDUP | 9184 | 8.5% | 0.26 | 0.23 |
| instruments | deDUP+zstd | 2515 | 2.3% | 0.34 | 0.29 |
| instruments | deDUP L4 | 3618 | 3.3% | 0.83 | 0.50 |
| instruments | deDUP L4+zstd | 2776 | 2.6% | 0.95 | 0.63 |
| marine_ik | JSON | 1846639 | 100.0% | 5.21 | 13.06 |
| marine_ik | JSON+gzip | 413525 | 22.4% | 58.80 | 16.31 |
| marine_ik | JSON+zstd | 438071 | 23.7% | 10.79 | 14.60 |
| marine_ik | MessagePack | 1549146 | 83.9% | 2.16 | 9.91 |
| marine_ik | deDUP | 787197 | 42.6% | 18.20 | 5.36 |
| marine_ik | deDUP+zstd | 443033 | 24.0% | 20.61 | 6.79 |
| marine_ik | deDUP L4 | 389423 | 21.1% | 33.75 | 15.80 |
| marine_ik | deDUP L4+zstd | 383465 | 20.8% | 34.24 | 17.11 |
| mesh | JSON | 650576 | 100.0% | 1.35 | 1.71 |
| mesh | JSON+gzip | 185393 | 28.5% | 21.97 | 3.38 |
| mesh | JSON+zstd | 184378 | 28.3% | 4.20 | 2.58 |
| mesh | MessagePack | 413633 | 63.6% | 0.38 | 1.18 |
| mesh | deDUP | 303863 | 46.7% | 5.87 | 0.80 |
| mesh | deDUP+zstd | 201853 | 31.0% | 6.75 | 1.46 |
| mesh | deDUP L4 | 170636 | 26.2% | 11.77 | 4.28 |
| mesh | deDUP L4+zstd | 159165 | 24.5% | 11.90 | 4.50 |
| numbers | JSON | 150122 | 100.0% | 0.24 | 0.27 |
| numbers | JSON+gzip | 68485 | 45.6% | 6.21 | 1.07 |
| numbers | JSON+zstd | 67750 | 45.1% | 1.20 | 0.57 |
| numbers | MessagePack | 90012 | 60.0% | 0.04 | 0.13 |
| numbers | deDUP | 79871 | 53.2% | 1.87 | 0.11 |
| numbers | deDUP+zstd | 67702 | 45.1% | 2.30 | 0.31 |
| numbers | deDUP L4 | 55518 | 37.0% | 3.89 | 1.12 |
| numbers | deDUP L4+zstd | 55527 | 37.0% | 3.89 | 1.23 |
| random | JSON | 461466 | 100.0% | 0.47 | 2.79 |
| random | JSON+gzip | 69563 | 15.1% | 6.21 | 3.75 |
| random | JSON+zstd | 65184 | 14.1% | 1.43 | 3.14 |
| random | MessagePack | 380054 | 82.4% | 0.38 | 2.53 |
| random | deDUP | 124749 | 27.0% | 5.59 | 1.37 |
| random | deDUP+zstd | 50518 | 10.9% | 6.30 | 1.68 |
| random | deDUP L4 | 47548 | 10.3% | 7.79 | 4.05 |
| random | deDUP L4+zstd | 44243 | 9.6% | 13.23 | 2.95 |
| semanticscholar-corpus | JSON | 8588350 | 100.0% | 7.95 | 27.03 |
| semanticscholar-corpus | JSON+gzip | 3516616 | 40.9% | 193.20 | 59.60 |
| semanticscholar-corpus | JSON+zstd | 3402671 | 39.6% | 46.29 | 38.24 |
| semanticscholar-corpus | MessagePack | 8020385 | 93.4% | 4.10 | 23.45 |
| semanticscholar-corpus | deDUP | 5822365 | 67.8% | 572.25 | 35.73 |
| semanticscholar-corpus | deDUP+zstd | 3682180 | 42.9% | 596.68 | 46.57 |
| semanticscholar-corpus | deDUP L4 | 3537972 | 41.2% | 892.92 | 98.24 |
| semanticscholar-corpus | deDUP L4+zstd | 3504006 | 40.8% | 680.72 | 96.94 |
| twitter | JSON | 466906 | 100.0% | 0.38 | 2.11 |
| twitter | JSON+gzip | 44225 | 9.5% | 3.10 | 2.59 |
| twitter | JSON+zstd | 40869 | 8.8% | 0.81 | 2.52 |
| twitter | MessagePack | 401510 | 86.0% | 0.21 | 1.90 |
| twitter | deDUP | 90298 | 19.3% | 12.25 | 0.91 |
| twitter | deDUP+zstd | 41526 | 8.9% | 12.97 | 1.06 |
| twitter | deDUP L4 | 57640 | 12.3% | 16.28 | 1.79 |
| twitter | deDUP L4+zstd | 48196 | 10.3% | 16.21 | 1.93 |
| update-center | JSON | 532959 | 100.0% | 0.45 | 2.66 |
| update-center | JSON+gzip | 118366 | 22.2% | 8.65 | 3.80 |
| update-center | JSON+zstd | 116695 | 21.9% | 1.94 | 3.15 |
| update-center | MessagePack | 475913 | 89.3% | 0.36 | 2.41 |
| update-center | deDUP | 241600 | 45.3% | 28.71 | 2.39 |
| update-center | deDUP+zstd | 123773 | 23.2% | 29.75 | 2.70 |
| update-center | deDUP L4 | 144210 | 27.1% | 34.52 | 4.33 |
| update-center | deDUP L4+zstd | 128058 | 24.0% | 34.50 | 4.42 |
