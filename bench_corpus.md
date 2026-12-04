# deDUP benchmark sul corpus simdjson-data

Tempi: mediana di 5 esecuzioni.

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| amazon_cellphones | JSON | 277674 | 100.0% | 0.23 | 0.61 |
| amazon_cellphones | JSON+gzip | 47961 | 17.3% | 3.76 | 1.26 |
| amazon_cellphones | JSON+zstd | 50439 | 18.2% | 1.52 | 1.29 |
| amazon_cellphones | MessagePack | 269513 | 97.1% | 0.09 | 0.50 |
| amazon_cellphones | deDUP | 175124 | 63.1% | 16.79 | 1.28 |
| amazon_cellphones | deDUP+zstd | 57177 | 20.6% | 15.33 | 1.44 |
| amazon_cellphones | deDUP L4 | 60456 | 21.8% | 19.65 | 1.69 |
| amazon_cellphones | deDUP L4+zstd | 60465 | 21.8% | 19.77 | 1.88 |
| apache_builds | JSON | 94653 | 100.0% | 0.08 | 0.41 |
| apache_builds | JSON+gzip | 10270 | 10.9% | 0.95 | 0.52 |
| apache_builds | JSON+zstd | 11569 | 12.2% | 0.28 | 0.50 |
| apache_builds | MessagePack | 84082 | 88.8% | 0.06 | 0.33 |
| apache_builds | deDUP | 43192 | 45.6% | 5.46 | 0.49 |
| apache_builds | deDUP+zstd | 13566 | 14.3% | 5.43 | 0.58 |
| apache_builds | deDUP L4 | 16637 | 17.6% | 7.13 | 0.79 |
| apache_builds | deDUP L4+zstd | 15755 | 16.6% | 7.12 | 0.82 |
| canada | JSON | 2063469 | 100.0% | 6.43 | 10.89 |
| canada | JSON+gzip | 547361 | 26.5% | 64.89 | 12.03 |
| canada | JSON+zstd | 563121 | 27.3% | 10.79 | 10.07 |
| canada | MessagePack | 1056793 | 51.2% | 2.20 | 4.50 |
| canada | deDUP | 949049 | 46.0% | 24.61 | 3.26 |
| canada | deDUP+zstd | 583041 | 28.3% | 28.45 | 4.41 |
| canada | deDUP L4 | 630867 | 30.6% | 28.47 | 11.55 |
| canada | deDUP L4+zstd | 630888 | 30.6% | 29.26 | 11.64 |
| citm_catalog | JSON | 500299 | 100.0% | 0.43 | 3.86 |
| citm_catalog | JSON+gzip | 16041 | 3.2% | 2.19 | 4.08 |
| citm_catalog | JSON+zstd | 12346 | 2.5% | 0.79 | 4.24 |
| citm_catalog | MessagePack | 342473 | 68.5% | 0.48 | 3.66 |
| citm_catalog | deDUP | 58534 | 11.7% | 1.61 | 1.37 |
| citm_catalog | deDUP+zstd | 12046 | 2.4% | 1.74 | 1.55 |
| citm_catalog | deDUP L4 | 15165 | 3.0% | 2.83 | 2.65 |
| citm_catalog | deDUP L4+zstd | 10977 | 2.2% | 2.92 | 2.62 |
| github_events | JSON | 53329 | 100.0% | 0.04 | 0.20 |
| github_events | JSON+gzip | 9501 | 17.8% | 0.62 | 0.29 |
| github_events | JSON+zstd | 9201 | 17.3% | 0.20 | 0.26 |
| github_events | MessagePack | 48969 | 91.8% | 0.02 | 0.17 |
| github_events | deDUP | 28284 | 53.0% | 2.20 | 0.18 |
| github_events | deDUP+zstd | 10856 | 20.4% | 2.40 | 0.24 |
| github_events | deDUP L4 | 19838 | 37.2% | 5.84 | 0.40 |
| github_events | deDUP L4+zstd | 12474 | 23.4% | 6.26 | 0.46 |
| gsoc-2018 | JSON | 3070045 | 100.0% | 1.78 | 3.99 |
| gsoc-2018 | JSON+gzip | 1022982 | 33.3% | 76.00 | 13.15 |
| gsoc-2018 | JSON+zstd | 456089 | 14.9% | 7.98 | 6.18 |
| gsoc-2018 | MessagePack | 2991956 | 97.5% | 0.70 | 3.20 |
| gsoc-2018 | deDUP | 883793 | 28.8% | 46.97 | 5.31 |
| gsoc-2018 | deDUP+zstd | 434134 | 14.1% | 51.87 | 6.34 |
| gsoc-2018 | deDUP L4 | 663680 | 21.6% | 95.58 | 13.23 |
| gsoc-2018 | deDUP L4+zstd | 470672 | 15.3% | 98.83 | 16.17 |
| instruments | JSON | 108313 | 100.0% | 0.12 | 0.82 |
| instruments | JSON+gzip | 2958 | 2.7% | 0.43 | 0.88 |
| instruments | JSON+zstd | 3115 | 2.9% | 0.25 | 0.97 |
| instruments | MessagePack | 84565 | 78.1% | 0.09 | 0.76 |
| instruments | deDUP | 9184 | 8.5% | 0.27 | 0.22 |
| instruments | deDUP+zstd | 2515 | 2.3% | 0.34 | 0.29 |
| instruments | deDUP L4 | 3668 | 3.4% | 0.85 | 0.58 |
| instruments | deDUP L4+zstd | 2719 | 2.5% | 1.01 | 0.63 |
| marine_ik | JSON | 1846639 | 100.0% | 5.03 | 13.80 |
| marine_ik | JSON+gzip | 413525 | 22.4% | 58.41 | 16.32 |
| marine_ik | JSON+zstd | 438071 | 23.7% | 10.35 | 15.29 |
| marine_ik | MessagePack | 1549146 | 83.9% | 2.00 | 9.67 |
| marine_ik | deDUP | 787197 | 42.6% | 17.16 | 5.18 |
| marine_ik | deDUP+zstd | 443033 | 24.0% | 19.25 | 6.28 |
| marine_ik | deDUP L4 | 314483 | 17.0% | 32.51 | 20.45 |
| marine_ik | deDUP L4+zstd | 314498 | 17.0% | 33.66 | 20.78 |
| mesh | JSON | 650576 | 100.0% | 1.33 | 1.71 |
| mesh | JSON+gzip | 185393 | 28.5% | 21.32 | 3.05 |
| mesh | JSON+zstd | 184378 | 28.3% | 3.78 | 2.40 |
| mesh | MessagePack | 413633 | 63.6% | 0.36 | 1.36 |
| mesh | deDUP | 303863 | 46.7% | 5.54 | 0.88 |
| mesh | deDUP+zstd | 201853 | 31.0% | 6.41 | 1.42 |
| mesh | deDUP L4 | 125315 | 19.3% | 9.98 | 5.46 |
| mesh | deDUP L4+zstd | 125324 | 19.3% | 10.97 | 5.80 |
| numbers | JSON | 150122 | 100.0% | 0.24 | 0.25 |
| numbers | JSON+gzip | 68485 | 45.6% | 5.86 | 0.96 |
| numbers | JSON+zstd | 67750 | 45.1% | 1.50 | 0.87 |
| numbers | MessagePack | 90012 | 60.0% | 0.04 | 0.12 |
| numbers | deDUP | 79871 | 53.2% | 1.90 | 0.10 |
| numbers | deDUP+zstd | 67702 | 45.1% | 2.07 | 0.25 |
| numbers | deDUP L4 | 55518 | 37.0% | 2.58 | 1.10 |
| numbers | deDUP L4+zstd | 55527 | 37.0% | 2.84 | 1.27 |
| random | JSON | 461466 | 100.0% | 0.49 | 2.70 |
| random | JSON+gzip | 69563 | 15.1% | 5.84 | 3.77 |
| random | JSON+zstd | 65184 | 14.1% | 1.25 | 3.05 |
| random | MessagePack | 380054 | 82.4% | 0.37 | 2.47 |
| random | deDUP | 124749 | 27.0% | 5.20 | 1.35 |
| random | deDUP+zstd | 50518 | 10.9% | 6.29 | 1.58 |
| random | deDUP L4 | 47030 | 10.2% | 11.73 | 2.54 |
| random | deDUP L4+zstd | 43699 | 9.5% | 11.93 | 7.98 |
| semanticscholar-corpus | JSON | 8588350 | 100.0% | 9.14 | 29.25 |
| semanticscholar-corpus | JSON+gzip | 3516616 | 40.9% | 190.62 | 58.34 |
| semanticscholar-corpus | JSON+zstd | 3402671 | 39.6% | 45.87 | 38.77 |
| semanticscholar-corpus | MessagePack | 8020385 | 93.4% | 3.95 | 22.50 |
| semanticscholar-corpus | deDUP | 6055070 | 70.5% | 160.28 | 32.36 |
| semanticscholar-corpus | deDUP+zstd | 3738470 | 43.5% | 196.55 | 40.56 |
| semanticscholar-corpus | deDUP L4 | 3332294 | 38.8% | 381.92 | 70.06 |
| semanticscholar-corpus | deDUP L4+zstd | 3332378 | 38.8% | 388.11 | 71.97 |
| twitter | JSON | 466906 | 100.0% | 0.31 | 1.97 |
| twitter | JSON+gzip | 44225 | 9.5% | 3.19 | 2.47 |
| twitter | JSON+zstd | 40869 | 8.8% | 0.78 | 2.31 |
| twitter | MessagePack | 401510 | 86.0% | 0.21 | 1.80 |
| twitter | deDUP | 90298 | 19.3% | 11.12 | 0.86 |
| twitter | deDUP+zstd | 41526 | 8.9% | 11.41 | 1.00 |
| twitter | deDUP L4 | 57184 | 12.2% | 20.14 | 1.91 |
| twitter | deDUP L4+zstd | 51711 | 11.1% | 20.42 | 2.08 |
| update-center | JSON | 532959 | 100.0% | 0.57 | 2.56 |
| update-center | JSON+gzip | 118366 | 22.2% | 8.08 | 3.76 |
| update-center | JSON+zstd | 116695 | 21.9% | 1.87 | 2.98 |
| update-center | MessagePack | 475913 | 89.3% | 0.43 | 2.34 |
| update-center | deDUP | 245847 | 46.1% | 25.02 | 2.23 |
| update-center | deDUP+zstd | 127171 | 23.9% | 25.70 | 2.58 |
| update-center | deDUP L4 | 141779 | 26.6% | 36.23 | 3.47 |
| update-center | deDUP L4+zstd | 136438 | 25.6% | 36.93 | 3.79 |
