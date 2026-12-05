# deDUP benchmark sul corpus simdjson-data

Tempi: mediana di 5 esecuzioni.

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| amazon_cellphones | JSON | 277674 | 100.0% | 0.26 | 0.74 |
| amazon_cellphones | JSON+gzip | 47961 | 17.3% | 4.00 | 1.08 |
| amazon_cellphones | JSON+zstd | 50439 | 18.2% | 0.81 | 0.75 |
| amazon_cellphones | MessagePack | 269513 | 97.1% | 0.08 | 0.46 |
| amazon_cellphones | deDUP | 175124 | 63.1% | 14.33 | 1.18 |
| amazon_cellphones | deDUP+zstd | 57177 | 20.6% | 14.74 | 1.39 |
| amazon_cellphones | deDUP L4 | 49160 | 17.7% | 2.19 | 0.80 |
| amazon_cellphones | deDUP L4+zstd | 49169 | 17.7% | 2.41 | 0.79 |
| apache_builds | JSON | 94653 | 100.0% | 0.08 | 0.38 |
| apache_builds | JSON+gzip | 10270 | 10.9% | 0.86 | 0.53 |
| apache_builds | JSON+zstd | 11569 | 12.2% | 0.25 | 0.45 |
| apache_builds | MessagePack | 84082 | 88.8% | 0.06 | 0.34 |
| apache_builds | deDUP | 43192 | 45.6% | 4.96 | 0.49 |
| apache_builds | deDUP+zstd | 13566 | 14.3% | 5.07 | 0.55 |
| apache_builds | deDUP L4 | 12903 | 13.6% | 0.74 | 0.37 |
| apache_builds | deDUP L4+zstd | 12912 | 13.6% | 0.83 | 0.40 |
| canada | JSON | 2063469 | 100.0% | 2.93 | 6.11 |
| canada | JSON+gzip | 547361 | 26.5% | 62.96 | 11.74 |
| canada | JSON+zstd | 563121 | 27.3% | 10.08 | 8.44 |
| canada | MessagePack | 1056793 | 51.2% | 1.03 | 3.84 |
| canada | deDUP | 949049 | 46.0% | 15.08 | 3.32 |
| canada | deDUP+zstd | 583041 | 28.3% | 19.83 | 5.29 |
| canada | deDUP L4 | 620225 | 30.1% | 19.64 | 8.29 |
| canada | deDUP L4+zstd | 620246 | 30.1% | 17.39 | 8.49 |
| citm_catalog | JSON | 500299 | 100.0% | 0.61 | 4.67 |
| citm_catalog | JSON+gzip | 16041 | 3.2% | 3.16 | 5.70 |
| citm_catalog | JSON+zstd | 12346 | 2.5% | 1.21 | 8.19 |
| citm_catalog | MessagePack | 342473 | 68.5% | 0.56 | 4.68 |
| citm_catalog | deDUP | 58534 | 11.7% | 1.80 | 2.02 |
| citm_catalog | deDUP+zstd | 12046 | 2.4% | 2.38 | 1.74 |
| citm_catalog | deDUP L4 | 9546 | 1.9% | 2.37 | 1.83 |
| citm_catalog | deDUP L4+zstd | 9555 | 1.9% | 2.16 | 2.02 |
| github_events | JSON | 53329 | 100.0% | 0.04 | 0.21 |
| github_events | JSON+gzip | 9501 | 17.8% | 0.61 | 0.32 |
| github_events | JSON+zstd | 9201 | 17.3% | 0.21 | 0.27 |
| github_events | MessagePack | 48969 | 91.8% | 0.02 | 0.19 |
| github_events | deDUP | 28284 | 53.0% | 3.89 | 0.29 |
| github_events | deDUP+zstd | 10856 | 20.4% | 3.46 | 0.60 |
| github_events | deDUP L4 | 9850 | 18.5% | 0.56 | 0.20 |
| github_events | deDUP L4+zstd | 9859 | 18.5% | 0.70 | 0.37 |
| gsoc-2018 | JSON | 3070045 | 100.0% | 2.92 | 4.70 |
| gsoc-2018 | JSON+gzip | 1022982 | 33.3% | 94.85 | 22.83 |
| gsoc-2018 | JSON+zstd | 456089 | 14.9% | 12.02 | 8.81 |
| gsoc-2018 | MessagePack | 2991956 | 97.5% | 0.80 | 3.93 |
| gsoc-2018 | deDUP | 883793 | 28.8% | 48.67 | 5.75 |
| gsoc-2018 | deDUP+zstd | 434134 | 14.1% | 52.14 | 6.64 |
| gsoc-2018 | deDUP L4 | 405232 | 13.2% | 23.02 | 6.48 |
| gsoc-2018 | deDUP L4+zstd | 405250 | 13.2% | 23.50 | 6.27 |
| instruments | JSON | 108313 | 100.0% | 0.12 | 0.80 |
| instruments | JSON+gzip | 2958 | 2.7% | 0.48 | 0.91 |
| instruments | JSON+zstd | 3115 | 2.9% | 0.27 | 0.87 |
| instruments | MessagePack | 84565 | 78.1% | 0.09 | 0.73 |
| instruments | deDUP | 9184 | 8.5% | 0.28 | 0.24 |
| instruments | deDUP+zstd | 2515 | 2.3% | 0.32 | 0.31 |
| instruments | deDUP L4 | 2919 | 2.7% | 0.47 | 0.35 |
| instruments | deDUP L4+zstd | 2928 | 2.7% | 0.58 | 0.42 |
| marine_ik | JSON | 1846639 | 100.0% | 5.19 | 11.97 |
| marine_ik | JSON+gzip | 413525 | 22.4% | 57.23 | 17.08 |
| marine_ik | JSON+zstd | 438071 | 23.7% | 10.99 | 13.41 |
| marine_ik | MessagePack | 1549146 | 83.9% | 2.07 | 9.79 |
| marine_ik | deDUP | 787197 | 42.6% | 13.48 | 5.20 |
| marine_ik | deDUP+zstd | 443033 | 24.0% | 15.87 | 6.55 |
| marine_ik | deDUP L4 | 307246 | 16.6% | 13.79 | 8.39 |
| marine_ik | deDUP L4+zstd | 307261 | 16.6% | 14.60 | 8.57 |
| mesh | JSON | 650576 | 100.0% | 1.32 | 1.70 |
| mesh | JSON+gzip | 185393 | 28.5% | 22.21 | 3.50 |
| mesh | JSON+zstd | 184378 | 28.3% | 3.97 | 2.29 |
| mesh | MessagePack | 413633 | 63.6% | 0.37 | 1.04 |
| mesh | deDUP | 303863 | 46.7% | 3.81 | 0.86 |
| mesh | deDUP+zstd | 201853 | 31.0% | 4.73 | 1.47 |
| mesh | deDUP L4 | 124606 | 19.2% | 4.11 | 1.60 |
| mesh | deDUP L4+zstd | 124615 | 19.2% | 4.12 | 1.81 |
| numbers | JSON | 150122 | 100.0% | 0.23 | 0.24 |
| numbers | JSON+gzip | 68485 | 45.6% | 6.29 | 0.87 |
| numbers | JSON+zstd | 67750 | 45.1% | 1.15 | 0.47 |
| numbers | MessagePack | 90012 | 60.0% | 0.05 | 0.13 |
| numbers | deDUP | 79871 | 53.2% | 1.17 | 0.12 |
| numbers | deDUP+zstd | 67702 | 45.1% | 1.28 | 0.31 |
| numbers | deDUP L4 | 53659 | 35.7% | 1.03 | 0.43 |
| numbers | deDUP L4+zstd | 53668 | 35.7% | 1.21 | 0.51 |
| random | JSON | 461466 | 100.0% | 0.49 | 2.97 |
| random | JSON+gzip | 69563 | 15.1% | 6.29 | 3.71 |
| random | JSON+zstd | 65184 | 14.1% | 1.34 | 3.27 |
| random | MessagePack | 380054 | 82.4% | 0.42 | 2.48 |
| random | deDUP | 124749 | 27.0% | 5.27 | 1.38 |
| random | deDUP+zstd | 50518 | 10.9% | 6.32 | 1.58 |
| random | deDUP L4 | 44842 | 9.7% | 3.73 | 2.08 |
| random | deDUP L4+zstd | 43419 | 9.4% | 3.76 | 2.29 |
| semanticscholar-corpus | JSON | 8588350 | 100.0% | 8.05 | 28.47 |
| semanticscholar-corpus | JSON+gzip | 3516616 | 40.9% | 204.11 | 61.33 |
| semanticscholar-corpus | JSON+zstd | 3402671 | 39.6% | 46.17 | 37.78 |
| semanticscholar-corpus | MessagePack | 8020385 | 93.4% | 4.24 | 22.99 |
| semanticscholar-corpus | deDUP | 6055070 | 70.5% | 171.38 | 53.96 |
| semanticscholar-corpus | deDUP+zstd | 3738470 | 43.5% | 232.90 | 43.89 |
| semanticscholar-corpus | deDUP L4 | 2784361 | 32.4% | 106.02 | 36.92 |
| semanticscholar-corpus | deDUP L4+zstd | 2784433 | 32.4% | 106.26 | 42.27 |
| twitter | JSON | 466906 | 100.0% | 0.99 | 3.69 |
| twitter | JSON+gzip | 44225 | 9.5% | 6.26 | 5.26 |
| twitter | JSON+zstd | 40869 | 8.8% | 2.09 | 2.97 |
| twitter | MessagePack | 401510 | 86.0% | 0.28 | 2.25 |
| twitter | deDUP | 90298 | 19.3% | 22.43 | 1.16 |
| twitter | deDUP+zstd | 41526 | 8.9% | 18.03 | 1.79 |
| twitter | deDUP L4 | 39493 | 8.5% | 4.17 | 1.94 |
| twitter | deDUP L4+zstd | 39502 | 8.5% | 2.63 | 2.73 |
| update-center | JSON | 532959 | 100.0% | 0.58 | 2.94 |
| update-center | JSON+gzip | 118366 | 22.2% | 10.61 | 5.78 |
| update-center | JSON+zstd | 116695 | 21.9% | 2.28 | 6.64 |
| update-center | MessagePack | 475913 | 89.3% | 0.69 | 3.26 |
| update-center | deDUP | 245847 | 46.1% | 28.72 | 2.41 |
| update-center | deDUP+zstd | 127171 | 23.9% | 26.31 | 2.66 |
| update-center | deDUP L4 | 108066 | 20.3% | 4.83 | 2.34 |
| update-center | deDUP L4+zstd | 108075 | 20.3% | 5.70 | 2.70 |
