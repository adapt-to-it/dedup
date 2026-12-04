# deDUP benchmark sul corpus simdjson-data

Tempi: mediana di 5 esecuzioni.

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| amazon_cellphones | JSON | 277674 | 100.0% | 0.21 | 0.72 |
| amazon_cellphones | JSON+gzip | 47961 | 17.3% | 3.54 | 1.01 |
| amazon_cellphones | JSON+zstd | 50439 | 18.2% | 1.07 | 0.89 |
| amazon_cellphones | MessagePack | 269513 | 97.1% | 0.09 | 0.45 |
| amazon_cellphones | deDUP | 175124 | 63.1% | 14.17 | 1.15 |
| amazon_cellphones | deDUP+zstd | 57177 | 20.6% | 14.62 | 1.38 |
| amazon_cellphones | deDUP L4 | 49766 | 17.9% | 4.45 | 1.62 |
| amazon_cellphones | deDUP L4+zstd | 49775 | 17.9% | 4.50 | 1.60 |
| apache_builds | JSON | 94653 | 100.0% | 0.08 | 0.39 |
| apache_builds | JSON+gzip | 10270 | 10.9% | 0.86 | 0.50 |
| apache_builds | JSON+zstd | 11569 | 12.2% | 0.25 | 0.44 |
| apache_builds | MessagePack | 84082 | 88.8% | 0.06 | 0.32 |
| apache_builds | deDUP | 43192 | 45.6% | 4.81 | 0.47 |
| apache_builds | deDUP+zstd | 13566 | 14.3% | 4.99 | 0.56 |
| apache_builds | deDUP L4 | 13415 | 14.2% | 1.31 | 0.59 |
| apache_builds | deDUP L4+zstd | 13424 | 14.2% | 1.41 | 0.62 |
| canada | JSON | 2063469 | 100.0% | 2.76 | 6.52 |
| canada | JSON+gzip | 547361 | 26.5% | 62.68 | 11.29 |
| canada | JSON+zstd | 563121 | 27.3% | 9.97 | 8.09 |
| canada | MessagePack | 1056793 | 51.2% | 0.97 | 3.51 |
| canada | deDUP | 949049 | 46.0% | 22.45 | 2.99 |
| canada | deDUP+zstd | 583041 | 28.3% | 26.86 | 4.38 |
| canada | deDUP L4 | 622525 | 30.2% | 25.31 | 10.92 |
| canada | deDUP L4+zstd | 622546 | 30.2% | 25.27 | 11.26 |
| citm_catalog | JSON | 500299 | 100.0% | 0.43 | 3.71 |
| citm_catalog | JSON+gzip | 16041 | 3.2% | 2.03 | 3.92 |
| citm_catalog | JSON+zstd | 12346 | 2.5% | 0.78 | 3.80 |
| citm_catalog | MessagePack | 342473 | 68.5% | 0.42 | 3.27 |
| citm_catalog | deDUP | 58534 | 11.7% | 1.45 | 1.25 |
| citm_catalog | deDUP+zstd | 12046 | 2.4% | 1.63 | 1.35 |
| citm_catalog | deDUP L4 | 12602 | 2.5% | 3.04 | 2.42 |
| citm_catalog | deDUP L4+zstd | 10305 | 2.1% | 3.20 | 2.46 |
| github_events | JSON | 53329 | 100.0% | 0.04 | 0.19 |
| github_events | JSON+gzip | 9501 | 17.8% | 0.49 | 0.29 |
| github_events | JSON+zstd | 9201 | 17.3% | 0.21 | 0.26 |
| github_events | MessagePack | 48969 | 91.8% | 0.02 | 0.17 |
| github_events | deDUP | 28284 | 53.0% | 2.14 | 0.19 |
| github_events | deDUP+zstd | 10856 | 20.4% | 2.35 | 0.23 |
| github_events | deDUP L4 | 10835 | 20.3% | 0.86 | 0.30 |
| github_events | deDUP L4+zstd | 10468 | 19.6% | 0.90 | 0.35 |
| gsoc-2018 | JSON | 3070045 | 100.0% | 1.72 | 3.72 |
| gsoc-2018 | JSON+gzip | 1022982 | 33.3% | 74.88 | 12.80 |
| gsoc-2018 | JSON+zstd | 456089 | 14.9% | 7.87 | 5.77 |
| gsoc-2018 | MessagePack | 2991956 | 97.5% | 0.56 | 3.00 |
| gsoc-2018 | deDUP | 883793 | 28.8% | 45.68 | 5.28 |
| gsoc-2018 | deDUP+zstd | 434134 | 14.1% | 49.66 | 6.26 |
| gsoc-2018 | deDUP L4 | 412331 | 13.4% | 46.90 | 14.82 |
| gsoc-2018 | deDUP L4+zstd | 412349 | 13.4% | 45.65 | 14.51 |
| instruments | JSON | 108313 | 100.0% | 0.11 | 0.76 |
| instruments | JSON+gzip | 2958 | 2.7% | 0.44 | 0.89 |
| instruments | JSON+zstd | 3115 | 2.9% | 0.26 | 0.82 |
| instruments | MessagePack | 84565 | 78.1% | 0.09 | 0.70 |
| instruments | deDUP | 9184 | 8.5% | 0.25 | 0.22 |
| instruments | deDUP+zstd | 2515 | 2.3% | 0.31 | 0.31 |
| instruments | deDUP L4 | 3670 | 3.4% | 0.88 | 0.53 |
| instruments | deDUP L4+zstd | 3045 | 2.8% | 0.99 | 0.59 |
| marine_ik | JSON | 1846639 | 100.0% | 4.79 | 11.07 |
| marine_ik | JSON+gzip | 413525 | 22.4% | 54.78 | 15.23 |
| marine_ik | JSON+zstd | 438071 | 23.7% | 10.19 | 13.33 |
| marine_ik | MessagePack | 1549146 | 83.9% | 1.86 | 9.12 |
| marine_ik | deDUP | 787197 | 42.6% | 16.06 | 4.87 |
| marine_ik | deDUP+zstd | 443033 | 24.0% | 18.48 | 5.75 |
| marine_ik | deDUP L4 | 311530 | 16.9% | 42.41 | 19.52 |
| marine_ik | deDUP L4+zstd | 311545 | 16.9% | 42.74 | 20.09 |
| mesh | JSON | 650576 | 100.0% | 1.21 | 1.47 |
| mesh | JSON+gzip | 185393 | 28.5% | 21.33 | 3.12 |
| mesh | JSON+zstd | 184378 | 28.3% | 3.69 | 2.31 |
| mesh | MessagePack | 413633 | 63.6% | 0.36 | 1.03 |
| mesh | deDUP | 303863 | 46.7% | 5.29 | 0.93 |
| mesh | deDUP+zstd | 201853 | 31.0% | 6.21 | 1.39 |
| mesh | deDUP L4 | 126030 | 19.4% | 9.49 | 5.58 |
| mesh | deDUP L4+zstd | 126039 | 19.4% | 9.71 | 5.26 |
| numbers | JSON | 150122 | 100.0% | 0.23 | 0.30 |
| numbers | JSON+gzip | 68485 | 45.6% | 5.68 | 0.72 |
| numbers | JSON+zstd | 67750 | 45.1% | 1.04 | 0.45 |
| numbers | MessagePack | 90012 | 60.0% | 0.04 | 0.13 |
| numbers | deDUP | 79871 | 53.2% | 1.87 | 0.10 |
| numbers | deDUP+zstd | 67702 | 45.1% | 2.04 | 0.27 |
| numbers | deDUP L4 | 54880 | 36.6% | 2.17 | 1.07 |
| numbers | deDUP L4+zstd | 54889 | 36.6% | 2.30 | 1.16 |
| random | JSON | 461466 | 100.0% | 0.46 | 2.82 |
| random | JSON+gzip | 69563 | 15.1% | 5.83 | 3.44 |
| random | JSON+zstd | 65184 | 14.1% | 1.27 | 2.99 |
| random | MessagePack | 380054 | 82.4% | 0.38 | 2.41 |
| random | deDUP | 124749 | 27.0% | 5.24 | 1.33 |
| random | deDUP+zstd | 50518 | 10.9% | 5.87 | 1.59 |
| random | deDUP L4 | 45352 | 9.8% | 5.96 | 2.93 |
| random | deDUP L4+zstd | 43955 | 9.5% | 6.00 | 3.16 |
| semanticscholar-corpus | JSON | 8588350 | 100.0% | 7.11 | 25.80 |
| semanticscholar-corpus | JSON+gzip | 3516616 | 40.9% | 183.43 | 55.94 |
| semanticscholar-corpus | JSON+zstd | 3402671 | 39.6% | 40.52 | 36.59 |
| semanticscholar-corpus | MessagePack | 8020385 | 93.4% | 3.65 | 22.50 |
| semanticscholar-corpus | deDUP | 6055070 | 70.5% | 159.36 | 32.15 |
| semanticscholar-corpus | deDUP+zstd | 3738470 | 43.5% | 186.60 | 39.79 |
| semanticscholar-corpus | deDUP L4 | 2790383 | 32.5% | 284.30 | 60.12 |
| semanticscholar-corpus | deDUP L4+zstd | 2790455 | 32.5% | 289.45 | 60.71 |
| twitter | JSON | 466906 | 100.0% | 0.34 | 2.06 |
| twitter | JSON+gzip | 44225 | 9.5% | 3.14 | 2.35 |
| twitter | JSON+zstd | 40869 | 8.8% | 0.78 | 2.18 |
| twitter | MessagePack | 401510 | 86.0% | 0.20 | 1.71 |
| twitter | deDUP | 90298 | 19.3% | 11.34 | 0.87 |
| twitter | deDUP+zstd | 41526 | 8.9% | 11.81 | 1.05 |
| twitter | deDUP L4 | 41596 | 8.9% | 4.16 | 1.94 |
| twitter | deDUP L4+zstd | 41605 | 8.9% | 4.40 | 2.02 |
| update-center | JSON | 532959 | 100.0% | 0.46 | 2.55 |
| update-center | JSON+gzip | 118366 | 22.2% | 8.02 | 3.67 |
| update-center | JSON+zstd | 116695 | 21.9% | 1.81 | 2.93 |
| update-center | MessagePack | 475913 | 89.3% | 0.34 | 2.23 |
| update-center | deDUP | 245847 | 46.1% | 24.22 | 2.27 |
| update-center | deDUP+zstd | 127171 | 23.9% | 24.92 | 2.83 |
| update-center | deDUP L4 | 115458 | 21.7% | 8.40 | 3.35 |
| update-center | deDUP L4+zstd | 112412 | 21.1% | 8.42 | 3.67 |
