# deDUP benchmark sul corpus simdjson-data

Tempi: mediana di 5 esecuzioni.

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| amazon_cellphones | JSON | 277674 | 100.0% | 0.24 | 0.65 |
| amazon_cellphones | JSON+gzip | 47961 | 17.3% | 3.60 | 1.15 |
| amazon_cellphones | JSON+zstd | 50439 | 18.2% | 0.76 | 0.76 |
| amazon_cellphones | MessagePack | 269513 | 97.1% | 0.09 | 0.46 |
| amazon_cellphones | deDUP | 175124 | 63.1% | 14.11 | 1.19 |
| amazon_cellphones | deDUP+zstd | 57177 | 20.6% | 15.05 | 1.36 |
| amazon_cellphones | deDUP L4 | 49773 | 17.9% | 3.69 | 1.14 |
| amazon_cellphones | deDUP L4+zstd | 49782 | 17.9% | 3.81 | 1.16 |
| apache_builds | JSON | 94653 | 100.0% | 0.08 | 0.40 |
| apache_builds | JSON+gzip | 10270 | 10.9% | 0.87 | 0.53 |
| apache_builds | JSON+zstd | 11569 | 12.2% | 0.30 | 0.48 |
| apache_builds | MessagePack | 84082 | 88.8% | 0.06 | 0.32 |
| apache_builds | deDUP | 43192 | 45.6% | 5.04 | 0.49 |
| apache_builds | deDUP+zstd | 13566 | 14.3% | 5.49 | 0.55 |
| apache_builds | deDUP L4 | 13457 | 14.2% | 1.11 | 0.48 |
| apache_builds | deDUP L4+zstd | 13466 | 14.2% | 1.40 | 0.51 |
| canada | JSON | 2063469 | 100.0% | 2.95 | 6.59 |
| canada | JSON+gzip | 547361 | 26.5% | 66.31 | 12.22 |
| canada | JSON+zstd | 563121 | 27.3% | 11.34 | 8.87 |
| canada | MessagePack | 1056793 | 51.2% | 1.55 | 4.18 |
| canada | deDUP | 949049 | 46.0% | 15.09 | 3.42 |
| canada | deDUP+zstd | 583041 | 28.3% | 19.83 | 4.64 |
| canada | deDUP L4 | 622521 | 30.2% | 24.10 | 9.51 |
| canada | deDUP L4+zstd | 622542 | 30.2% | 15.79 | 9.87 |
| citm_catalog | JSON | 500299 | 100.0% | 0.46 | 3.89 |
| citm_catalog | JSON+gzip | 16041 | 3.2% | 2.13 | 4.21 |
| citm_catalog | JSON+zstd | 12346 | 2.5% | 0.80 | 4.20 |
| citm_catalog | MessagePack | 342473 | 68.5% | 0.44 | 3.45 |
| citm_catalog | deDUP | 58534 | 11.7% | 1.59 | 1.38 |
| citm_catalog | deDUP+zstd | 12046 | 2.4% | 1.89 | 1.45 |
| citm_catalog | deDUP L4 | 12607 | 2.5% | 2.54 | 2.39 |
| citm_catalog | deDUP L4+zstd | 10311 | 2.1% | 2.70 | 2.47 |
| github_events | JSON | 53329 | 100.0% | 0.04 | 0.20 |
| github_events | JSON+gzip | 9501 | 17.8% | 0.56 | 0.30 |
| github_events | JSON+zstd | 9201 | 17.3% | 0.21 | 0.28 |
| github_events | MessagePack | 48969 | 91.8% | 0.02 | 0.17 |
| github_events | deDUP | 28284 | 53.0% | 2.25 | 0.18 |
| github_events | deDUP+zstd | 10856 | 20.4% | 2.65 | 0.30 |
| github_events | deDUP L4 | 10848 | 20.3% | 0.83 | 0.24 |
| github_events | deDUP L4+zstd | 10481 | 19.7% | 0.79 | 0.33 |
| gsoc-2018 | JSON | 3070045 | 100.0% | 1.80 | 4.09 |
| gsoc-2018 | JSON+gzip | 1022982 | 33.3% | 78.14 | 14.12 |
| gsoc-2018 | JSON+zstd | 456089 | 14.9% | 8.27 | 6.10 |
| gsoc-2018 | MessagePack | 2991956 | 97.5% | 0.66 | 3.27 |
| gsoc-2018 | deDUP | 883793 | 28.8% | 49.30 | 5.73 |
| gsoc-2018 | deDUP+zstd | 434134 | 14.1% | 53.22 | 6.70 |
| gsoc-2018 | deDUP L4 | 411096 | 13.4% | 38.01 | 8.68 |
| gsoc-2018 | deDUP L4+zstd | 411114 | 13.4% | 38.02 | 9.20 |
| instruments | JSON | 108313 | 100.0% | 0.11 | 0.80 |
| instruments | JSON+gzip | 2958 | 2.7% | 0.48 | 0.84 |
| instruments | JSON+zstd | 3115 | 2.9% | 0.41 | 0.84 |
| instruments | MessagePack | 84565 | 78.1% | 0.09 | 0.71 |
| instruments | deDUP | 9184 | 8.5% | 0.26 | 0.22 |
| instruments | deDUP+zstd | 2515 | 2.3% | 0.33 | 0.42 |
| instruments | deDUP L4 | 3676 | 3.4% | 0.63 | 0.51 |
| instruments | deDUP L4+zstd | 3048 | 2.8% | 0.84 | 0.54 |
| marine_ik | JSON | 1846639 | 100.0% | 5.09 | 13.05 |
| marine_ik | JSON+gzip | 413525 | 22.4% | 57.42 | 16.47 |
| marine_ik | JSON+zstd | 438071 | 23.7% | 11.28 | 14.53 |
| marine_ik | MessagePack | 1549146 | 83.9% | 2.34 | 10.06 |
| marine_ik | deDUP | 787197 | 42.6% | 13.31 | 5.33 |
| marine_ik | deDUP+zstd | 443033 | 24.0% | 15.89 | 6.27 |
| marine_ik | deDUP L4 | 311552 | 16.9% | 30.21 | 18.88 |
| marine_ik | deDUP L4+zstd | 311567 | 16.9% | 29.50 | 18.73 |
| mesh | JSON | 650576 | 100.0% | 1.44 | 1.80 |
| mesh | JSON+gzip | 185393 | 28.5% | 22.13 | 3.46 |
| mesh | JSON+zstd | 184378 | 28.3% | 4.20 | 2.80 |
| mesh | MessagePack | 413633 | 63.6% | 0.38 | 1.09 |
| mesh | deDUP | 303863 | 46.7% | 4.16 | 0.93 |
| mesh | deDUP+zstd | 201853 | 31.0% | 4.83 | 1.69 |
| mesh | deDUP L4 | 126034 | 19.4% | 5.68 | 5.26 |
| mesh | deDUP L4+zstd | 126043 | 19.4% | 6.08 | 5.44 |
| numbers | JSON | 150122 | 100.0% | 0.24 | 0.22 |
| numbers | JSON+gzip | 68485 | 45.6% | 5.93 | 1.17 |
| numbers | JSON+zstd | 67750 | 45.1% | 1.29 | 0.53 |
| numbers | MessagePack | 90012 | 60.0% | 0.04 | 0.13 |
| numbers | deDUP | 79871 | 53.2% | 1.09 | 0.12 |
| numbers | deDUP+zstd | 67702 | 45.1% | 1.25 | 0.27 |
| numbers | deDUP L4 | 54884 | 36.6% | 1.51 | 0.97 |
| numbers | deDUP L4+zstd | 54893 | 36.6% | 1.66 | 1.10 |
| random | JSON | 461466 | 100.0% | 0.47 | 2.90 |
| random | JSON+gzip | 69563 | 15.1% | 6.16 | 3.58 |
| random | JSON+zstd | 65184 | 14.1% | 1.29 | 3.21 |
| random | MessagePack | 380054 | 82.4% | 0.36 | 2.51 |
| random | deDUP | 124749 | 27.0% | 5.82 | 1.35 |
| random | deDUP+zstd | 50518 | 10.9% | 6.55 | 1.63 |
| random | deDUP L4 | 45506 | 9.9% | 5.58 | 2.65 |
| random | deDUP L4+zstd | 44134 | 9.6% | 5.69 | 2.81 |
| semanticscholar-corpus | JSON | 8588350 | 100.0% | 8.64 | 27.03 |
| semanticscholar-corpus | JSON+gzip | 3516616 | 40.9% | 190.18 | 60.37 |
| semanticscholar-corpus | JSON+zstd | 3402671 | 39.6% | 45.00 | 37.78 |
| semanticscholar-corpus | MessagePack | 8020385 | 93.4% | 4.09 | 23.21 |
| semanticscholar-corpus | deDUP | 6055070 | 70.5% | 171.28 | 34.23 |
| semanticscholar-corpus | deDUP+zstd | 3738470 | 43.5% | 199.90 | 41.71 |
| semanticscholar-corpus | deDUP L4 | 2788971 | 32.5% | 183.24 | 50.14 |
| semanticscholar-corpus | deDUP L4+zstd | 2789043 | 32.5% | 187.29 | 51.07 |
| twitter | JSON | 466906 | 100.0% | 0.32 | 2.13 |
| twitter | JSON+gzip | 44225 | 9.5% | 3.15 | 2.59 |
| twitter | JSON+zstd | 40869 | 8.8% | 0.89 | 2.43 |
| twitter | MessagePack | 401510 | 86.0% | 0.24 | 1.87 |
| twitter | deDUP | 90298 | 19.3% | 12.95 | 0.86 |
| twitter | deDUP+zstd | 41526 | 8.9% | 12.98 | 1.04 |
| twitter | deDUP L4 | 41632 | 8.9% | 3.72 | 1.67 |
| twitter | deDUP L4+zstd | 41641 | 8.9% | 3.55 | 1.68 |
| update-center | JSON | 532959 | 100.0% | 0.50 | 2.63 |
| update-center | JSON+gzip | 118366 | 22.2% | 8.30 | 3.80 |
| update-center | JSON+zstd | 116695 | 21.9% | 1.93 | 3.27 |
| update-center | MessagePack | 475913 | 89.3% | 0.36 | 2.35 |
| update-center | deDUP | 245847 | 46.1% | 27.61 | 2.41 |
| update-center | deDUP+zstd | 127171 | 23.9% | 27.51 | 2.72 |
| update-center | deDUP L4 | 115558 | 21.7% | 8.27 | 2.89 |
| update-center | deDUP L4+zstd | 112512 | 21.1% | 8.56 | 3.06 |
