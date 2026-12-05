# deDUP benchmark sul corpus simdjson-data

Tempi: mediana di 5 esecuzioni.

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| amazon_cellphones | JSON | 277674 | 100.0% | 0.20 | 0.58 |
| amazon_cellphones | JSON+gzip | 47961 | 17.3% | 3.33 | 1.14 |
| amazon_cellphones | JSON+zstd | 50439 | 18.2% | 0.72 | 0.73 |
| amazon_cellphones | MessagePack | 269513 | 97.1% | 0.09 | 0.49 |
| amazon_cellphones | deDUP | 175124 | 63.1% | 14.48 | 1.26 |
| amazon_cellphones | deDUP+zstd | 57177 | 20.6% | 15.77 | 1.38 |
| amazon_cellphones | deDUP L4 | 49766 | 17.9% | 2.90 | 1.10 |
| amazon_cellphones | deDUP L4+zstd | 49775 | 17.9% | 3.37 | 1.18 |
| apache_builds | JSON | 94653 | 100.0% | 0.08 | 0.37 |
| apache_builds | JSON+gzip | 10270 | 10.9% | 0.86 | 0.50 |
| apache_builds | JSON+zstd | 11569 | 12.2% | 0.31 | 0.45 |
| apache_builds | MessagePack | 84082 | 88.8% | 0.06 | 0.34 |
| apache_builds | deDUP | 43192 | 45.6% | 5.13 | 0.51 |
| apache_builds | deDUP+zstd | 13566 | 14.3% | 5.31 | 0.55 |
| apache_builds | deDUP L4 | 13415 | 14.2% | 1.08 | 0.51 |
| apache_builds | deDUP L4+zstd | 13424 | 14.2% | 1.06 | 0.51 |
| canada | JSON | 2063469 | 100.0% | 2.90 | 6.31 |
| canada | JSON+gzip | 547361 | 26.5% | 65.50 | 12.19 |
| canada | JSON+zstd | 563121 | 27.3% | 10.38 | 8.66 |
| canada | MessagePack | 1056793 | 51.2% | 1.16 | 3.94 |
| canada | deDUP | 949049 | 46.0% | 15.19 | 3.03 |
| canada | deDUP+zstd | 583041 | 28.3% | 19.82 | 4.85 |
| canada | deDUP L4 | 622525 | 30.2% | 14.82 | 9.76 |
| canada | deDUP L4+zstd | 622546 | 30.2% | 15.22 | 9.85 |
| citm_catalog | JSON | 500299 | 100.0% | 0.49 | 3.79 |
| citm_catalog | JSON+gzip | 16041 | 3.2% | 2.04 | 4.21 |
| citm_catalog | JSON+zstd | 12346 | 2.5% | 0.72 | 3.83 |
| citm_catalog | MessagePack | 342473 | 68.5% | 0.42 | 3.30 |
| citm_catalog | deDUP | 58534 | 11.7% | 1.44 | 1.20 |
| citm_catalog | deDUP+zstd | 12046 | 2.4% | 1.59 | 1.27 |
| citm_catalog | deDUP L4 | 12602 | 2.5% | 2.18 | 2.30 |
| citm_catalog | deDUP L4+zstd | 10305 | 2.1% | 2.47 | 2.32 |
| github_events | JSON | 53329 | 100.0% | 0.04 | 0.19 |
| github_events | JSON+gzip | 9501 | 17.8% | 0.52 | 0.29 |
| github_events | JSON+zstd | 9201 | 17.3% | 0.19 | 0.27 |
| github_events | MessagePack | 48969 | 91.8% | 0.02 | 0.17 |
| github_events | deDUP | 28284 | 53.0% | 2.13 | 0.18 |
| github_events | deDUP+zstd | 10856 | 20.4% | 2.28 | 0.25 |
| github_events | deDUP L4 | 10835 | 20.3% | 0.60 | 0.22 |
| github_events | deDUP L4+zstd | 10468 | 19.6% | 0.70 | 0.28 |
| gsoc-2018 | JSON | 3070045 | 100.0% | 1.73 | 3.77 |
| gsoc-2018 | JSON+gzip | 1022982 | 33.3% | 74.83 | 12.85 |
| gsoc-2018 | JSON+zstd | 456089 | 14.9% | 7.44 | 5.57 |
| gsoc-2018 | MessagePack | 2991956 | 97.5% | 0.88 | 2.96 |
| gsoc-2018 | deDUP | 883793 | 28.8% | 45.33 | 5.19 |
| gsoc-2018 | deDUP+zstd | 434134 | 14.1% | 48.74 | 6.27 |
| gsoc-2018 | deDUP L4 | 412331 | 13.4% | 27.33 | 8.15 |
| gsoc-2018 | deDUP L4+zstd | 412349 | 13.4% | 26.39 | 8.05 |
| instruments | JSON | 108313 | 100.0% | 0.11 | 0.79 |
| instruments | JSON+gzip | 2958 | 2.7% | 0.45 | 0.84 |
| instruments | JSON+zstd | 3115 | 2.9% | 0.26 | 0.83 |
| instruments | MessagePack | 84565 | 78.1% | 0.09 | 0.70 |
| instruments | deDUP | 9184 | 8.5% | 0.25 | 0.22 |
| instruments | deDUP+zstd | 2515 | 2.3% | 0.31 | 0.32 |
| instruments | deDUP L4 | 3670 | 3.4% | 0.56 | 0.50 |
| instruments | deDUP L4+zstd | 3045 | 2.8% | 0.67 | 0.59 |
| marine_ik | JSON | 1846639 | 100.0% | 4.62 | 11.44 |
| marine_ik | JSON+gzip | 413525 | 22.4% | 54.58 | 15.27 |
| marine_ik | JSON+zstd | 438071 | 23.7% | 10.28 | 13.10 |
| marine_ik | MessagePack | 1549146 | 83.9% | 1.86 | 8.83 |
| marine_ik | deDUP | 787197 | 42.6% | 11.71 | 4.91 |
| marine_ik | deDUP+zstd | 443033 | 24.0% | 13.76 | 6.10 |
| marine_ik | deDUP L4 | 311530 | 16.9% | 29.70 | 18.18 |
| marine_ik | deDUP L4+zstd | 311545 | 16.9% | 27.44 | 18.98 |
| mesh | JSON | 650576 | 100.0% | 1.27 | 1.84 |
| mesh | JSON+gzip | 185393 | 28.5% | 21.28 | 3.39 |
| mesh | JSON+zstd | 184378 | 28.3% | 3.84 | 2.55 |
| mesh | MessagePack | 413633 | 63.6% | 0.36 | 1.05 |
| mesh | deDUP | 303863 | 46.7% | 3.93 | 0.90 |
| mesh | deDUP+zstd | 201853 | 31.0% | 4.34 | 1.45 |
| mesh | deDUP L4 | 126030 | 19.4% | 5.28 | 4.74 |
| mesh | deDUP L4+zstd | 126039 | 19.4% | 5.87 | 5.13 |
| numbers | JSON | 150122 | 100.0% | 0.23 | 0.25 |
| numbers | JSON+gzip | 68485 | 45.6% | 5.68 | 0.85 |
| numbers | JSON+zstd | 67750 | 45.1% | 1.08 | 0.43 |
| numbers | MessagePack | 90012 | 60.0% | 0.04 | 0.10 |
| numbers | deDUP | 79871 | 53.2% | 1.06 | 0.09 |
| numbers | deDUP+zstd | 67702 | 45.1% | 1.33 | 0.30 |
| numbers | deDUP L4 | 54880 | 36.6% | 1.37 | 0.91 |
| numbers | deDUP L4+zstd | 54889 | 36.6% | 1.46 | 1.02 |
| random | JSON | 461466 | 100.0% | 0.50 | 2.87 |
| random | JSON+gzip | 69563 | 15.1% | 6.06 | 3.55 |
| random | JSON+zstd | 65184 | 14.1% | 1.21 | 3.33 |
| random | MessagePack | 380054 | 82.4% | 0.38 | 2.51 |
| random | deDUP | 124749 | 27.0% | 5.80 | 1.43 |
| random | deDUP+zstd | 50518 | 10.9% | 5.84 | 1.71 |
| random | deDUP L4 | 45352 | 9.8% | 4.37 | 2.60 |
| random | deDUP L4+zstd | 43955 | 9.5% | 5.10 | 2.78 |
| semanticscholar-corpus | JSON | 8588350 | 100.0% | 7.95 | 26.32 |
| semanticscholar-corpus | JSON+gzip | 3516616 | 40.9% | 186.60 | 56.77 |
| semanticscholar-corpus | JSON+zstd | 3402671 | 39.6% | 41.99 | 36.96 |
| semanticscholar-corpus | MessagePack | 8020385 | 93.4% | 3.85 | 23.10 |
| semanticscholar-corpus | deDUP | 6055070 | 70.5% | 175.66 | 33.36 |
| semanticscholar-corpus | deDUP+zstd | 3738470 | 43.5% | 191.36 | 40.52 |
| semanticscholar-corpus | deDUP L4 | 2790383 | 32.5% | 318.79 | 48.68 |
| semanticscholar-corpus | deDUP L4+zstd | 2790455 | 32.5% | 297.48 | 54.33 |
| twitter | JSON | 466906 | 100.0% | 0.37 | 2.09 |
| twitter | JSON+gzip | 44225 | 9.5% | 3.46 | 2.63 |
| twitter | JSON+zstd | 40869 | 8.8% | 0.82 | 2.28 |
| twitter | MessagePack | 401510 | 86.0% | 0.21 | 1.83 |
| twitter | deDUP | 90298 | 19.3% | 12.54 | 0.92 |
| twitter | deDUP+zstd | 41526 | 8.9% | 13.66 | 1.10 |
| twitter | deDUP L4 | 41596 | 8.9% | 3.38 | 1.44 |
| twitter | deDUP L4+zstd | 41605 | 8.9% | 3.23 | 1.83 |
| update-center | JSON | 532959 | 100.0% | 0.48 | 2.67 |
| update-center | JSON+gzip | 118366 | 22.2% | 8.22 | 3.90 |
| update-center | JSON+zstd | 116695 | 21.9% | 2.17 | 3.34 |
| update-center | MessagePack | 475913 | 89.3% | 0.34 | 2.27 |
| update-center | deDUP | 245847 | 46.1% | 26.16 | 2.40 |
| update-center | deDUP+zstd | 127171 | 23.9% | 26.01 | 2.62 |
| update-center | deDUP L4 | 115458 | 21.7% | 6.35 | 2.89 |
| update-center | deDUP L4+zstd | 112412 | 21.1% | 6.63 | 3.03 |
