# deDUP benchmark on the simdjson-data corpus

Timings are the median of 5 run(s).

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| amazon_cellphones | JSON | 277674 | 100.0% | 0.25 | 0.70 |
| amazon_cellphones | JSON+gzip | 47961 | 17.3% | 3.80 | 1.02 |
| amazon_cellphones | JSON+zstd | 50439 | 18.2% | 0.74 | 0.79 |
| amazon_cellphones | MessagePack | 269513 | 97.1% | 0.10 | 0.45 |
| amazon_cellphones | deDUP | 175124 | 63.1% | 15.66 | 1.15 |
| amazon_cellphones | deDUP+zstd | 57176 | 20.6% | 14.34 | 1.33 |
| amazon_cellphones | deDUP L4 | 49160 | 17.7% | 2.15 | 0.55 |
| amazon_cellphones | deDUP L4+zstd | 49169 | 17.7% | 2.26 | 0.59 |
| apache_builds | JSON | 94653 | 100.0% | 0.08 | 0.41 |
| apache_builds | JSON+gzip | 10270 | 10.9% | 0.87 | 0.51 |
| apache_builds | JSON+zstd | 11569 | 12.2% | 0.27 | 0.45 |
| apache_builds | MessagePack | 84082 | 88.8% | 0.07 | 0.32 |
| apache_builds | deDUP | 43192 | 45.6% | 4.84 | 0.47 |
| apache_builds | deDUP+zstd | 13566 | 14.3% | 5.09 | 0.53 |
| apache_builds | deDUP L4 | 12903 | 13.6% | 0.72 | 0.32 |
| apache_builds | deDUP L4+zstd | 12912 | 13.6% | 0.78 | 0.33 |
| canada | JSON | 2063469 | 100.0% | 3.17 | 6.23 |
| canada | JSON+gzip | 547361 | 26.5% | 62.41 | 11.38 |
| canada | JSON+zstd | 563121 | 27.3% | 9.92 | 8.32 |
| canada | MessagePack | 1056793 | 51.2% | 1.03 | 3.86 |
| canada | deDUP | 949049 | 46.0% | 14.13 | 2.98 |
| canada | deDUP+zstd | 583042 | 28.3% | 18.33 | 4.32 |
| canada | deDUP L4 | 620225 | 30.1% | 11.13 | 5.49 |
| canada | deDUP L4+zstd | 620246 | 30.1% | 11.89 | 5.70 |
| citm_catalog | JSON | 500299 | 100.0% | 0.45 | 3.75 |
| citm_catalog | JSON+gzip | 16041 | 3.2% | 2.01 | 3.86 |
| citm_catalog | JSON+zstd | 12346 | 2.5% | 0.75 | 3.76 |
| citm_catalog | MessagePack | 342473 | 68.5% | 0.43 | 3.24 |
| citm_catalog | deDUP | 58534 | 11.7% | 1.43 | 1.19 |
| citm_catalog | deDUP+zstd | 12046 | 2.4% | 1.59 | 1.29 |
| citm_catalog | deDUP L4 | 9546 | 1.9% | 1.60 | 1.46 |
| citm_catalog | deDUP L4+zstd | 9555 | 1.9% | 1.69 | 1.57 |
| github_events | JSON | 53329 | 100.0% | 0.04 | 0.20 |
| github_events | JSON+gzip | 9501 | 17.8% | 0.48 | 0.31 |
| github_events | JSON+zstd | 9201 | 17.3% | 0.20 | 0.28 |
| github_events | MessagePack | 48969 | 91.8% | 0.02 | 0.17 |
| github_events | deDUP | 28284 | 53.0% | 2.15 | 0.18 |
| github_events | deDUP+zstd | 10856 | 20.4% | 2.33 | 0.26 |
| github_events | deDUP L4 | 9850 | 18.5% | 0.48 | 0.17 |
| github_events | deDUP L4+zstd | 9859 | 18.5% | 0.49 | 0.19 |
| gsoc-2018 | JSON | 3070045 | 100.0% | 1.90 | 4.16 |
| gsoc-2018 | JSON+gzip | 1022982 | 33.3% | 75.22 | 13.04 |
| gsoc-2018 | JSON+zstd | 456089 | 14.9% | 7.44 | 5.70 |
| gsoc-2018 | MessagePack | 2991956 | 97.5% | 1.01 | 3.12 |
| gsoc-2018 | deDUP | 883793 | 28.8% | 47.47 | 5.32 |
| gsoc-2018 | deDUP+zstd | 434134 | 14.1% | 50.40 | 6.54 |
| gsoc-2018 | deDUP L4 | 405232 | 13.2% | 20.42 | 3.78 |
| gsoc-2018 | deDUP L4+zstd | 405250 | 13.2% | 21.40 | 4.10 |
| instruments | JSON | 108313 | 100.0% | 0.12 | 0.78 |
| instruments | JSON+gzip | 2958 | 2.7% | 0.46 | 0.90 |
| instruments | JSON+zstd | 3115 | 2.9% | 0.29 | 0.90 |
| instruments | MessagePack | 84565 | 78.1% | 0.09 | 0.69 |
| instruments | deDUP | 9184 | 8.5% | 0.25 | 0.22 |
| instruments | deDUP+zstd | 2516 | 2.3% | 0.31 | 0.28 |
| instruments | deDUP L4 | 2919 | 2.7% | 0.46 | 0.30 |
| instruments | deDUP L4+zstd | 2928 | 2.7% | 0.52 | 0.37 |
| marine_ik | JSON | 1846639 | 100.0% | 5.08 | 14.30 |
| marine_ik | JSON+gzip | 413525 | 22.4% | 55.09 | 15.57 |
| marine_ik | JSON+zstd | 438071 | 23.7% | 10.19 | 13.32 |
| marine_ik | MessagePack | 1549146 | 83.9% | 2.11 | 9.03 |
| marine_ik | deDUP | 787197 | 42.6% | 12.04 | 4.70 |
| marine_ik | deDUP+zstd | 443033 | 24.0% | 14.53 | 5.66 |
| marine_ik | deDUP L4 | 307246 | 16.6% | 13.26 | 7.88 |
| marine_ik | deDUP L4+zstd | 307261 | 16.6% | 13.40 | 8.05 |
| mesh | JSON | 650576 | 100.0% | 1.26 | 1.76 |
| mesh | JSON+gzip | 185393 | 28.5% | 20.99 | 3.43 |
| mesh | JSON+zstd | 184378 | 28.3% | 3.76 | 2.24 |
| mesh | MessagePack | 413633 | 63.6% | 0.38 | 0.90 |
| mesh | deDUP | 303863 | 46.7% | 3.67 | 0.87 |
| mesh | deDUP+zstd | 201853 | 31.0% | 4.54 | 1.38 |
| mesh | deDUP L4 | 124606 | 19.2% | 3.65 | 1.53 |
| mesh | deDUP L4+zstd | 124615 | 19.2% | 3.88 | 1.75 |
| numbers | JSON | 150122 | 100.0% | 0.24 | 0.29 |
| numbers | JSON+gzip | 68485 | 45.6% | 5.84 | 0.89 |
| numbers | JSON+zstd | 67750 | 45.1% | 1.09 | 0.46 |
| numbers | MessagePack | 90012 | 60.0% | 0.04 | 0.11 |
| numbers | deDUP | 79871 | 53.2% | 1.03 | 0.10 |
| numbers | deDUP+zstd | 67702 | 45.1% | 1.22 | 0.24 |
| numbers | deDUP L4 | 53659 | 35.7% | 0.95 | 0.40 |
| numbers | deDUP L4+zstd | 53668 | 35.7% | 1.12 | 0.47 |
| random | JSON | 461466 | 100.0% | 0.46 | 2.79 |
| random | JSON+gzip | 69563 | 15.1% | 5.82 | 3.73 |
| random | JSON+zstd | 65184 | 14.1% | 1.21 | 3.07 |
| random | MessagePack | 380054 | 82.4% | 0.38 | 2.44 |
| random | deDUP | 124749 | 27.0% | 5.14 | 1.34 |
| random | deDUP+zstd | 50518 | 10.9% | 5.84 | 1.65 |
| random | deDUP L4 | 44842 | 9.7% | 3.28 | 1.73 |
| random | deDUP L4+zstd | 43419 | 9.4% | 3.66 | 1.83 |
| semanticscholar-corpus | JSON | 8588350 | 100.0% | 6.93 | 26.36 |
| semanticscholar-corpus | JSON+gzip | 3516616 | 40.9% | 183.92 | 57.25 |
| semanticscholar-corpus | JSON+zstd | 3402671 | 39.6% | 40.45 | 36.09 |
| semanticscholar-corpus | MessagePack | 8020385 | 93.4% | 3.74 | 22.89 |
| semanticscholar-corpus | deDUP | 6055070 | 70.5% | 158.92 | 32.62 |
| semanticscholar-corpus | deDUP+zstd | 3738469 | 43.5% | 202.40 | 45.81 |
| semanticscholar-corpus | deDUP L4 | 2784361 | 32.4% | 93.53 | 24.69 |
| semanticscholar-corpus | deDUP L4+zstd | 2784433 | 32.4% | 91.18 | 24.46 |
| twitter | JSON | 466906 | 100.0% | 0.33 | 2.03 |
| twitter | JSON+gzip | 44225 | 9.5% | 3.28 | 2.47 |
| twitter | JSON+zstd | 40869 | 8.8% | 0.80 | 2.27 |
| twitter | MessagePack | 401510 | 86.0% | 0.21 | 1.83 |
| twitter | deDUP | 90298 | 19.3% | 12.80 | 1.00 |
| twitter | deDUP+zstd | 41525 | 8.9% | 13.69 | 1.05 |
| twitter | deDUP L4 | 39493 | 8.5% | 2.11 | 1.08 |
| twitter | deDUP L4+zstd | 39502 | 8.5% | 2.38 | 1.32 |
| update-center | JSON | 532959 | 100.0% | 0.48 | 2.69 |
| update-center | JSON+gzip | 118366 | 22.2% | 8.54 | 3.77 |
| update-center | JSON+zstd | 116695 | 21.9% | 1.85 | 3.11 |
| update-center | MessagePack | 475913 | 89.3% | 0.35 | 2.44 |
| update-center | deDUP | 245847 | 46.1% | 24.50 | 2.29 |
| update-center | deDUP+zstd | 127170 | 23.9% | 25.20 | 2.63 |
| update-center | deDUP L4 | 108066 | 20.3% | 4.99 | 1.81 |
| update-center | deDUP L4+zstd | 108075 | 20.3% | 4.95 | 1.85 |
