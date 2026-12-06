# deDUP benchmark on the simdjson-data corpus

Timings are the median of 5 run(s).

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| amazon_cellphones | JSON | 277674 | 100.0% | 0.20 | 0.54 |
| amazon_cellphones | JSON+gzip | 47961 | 17.3% | 3.31 | 1.00 |
| amazon_cellphones | JSON+zstd | 50439 | 18.2% | 0.77 | 0.82 |
| amazon_cellphones | MessagePack | 269513 | 97.1% | 0.09 | 0.46 |
| amazon_cellphones | deDUP | 175124 | 63.1% | 14.10 | 1.21 |
| amazon_cellphones | deDUP+zstd | 57176 | 20.6% | 14.88 | 1.33 |
| amazon_cellphones | deDUP L4 | 42885 | 15.4% | 2.38 | 0.65 |
| amazon_cellphones | deDUP L4+zstd | 42894 | 15.4% | 2.40 | 0.76 |
| apache_builds | JSON | 94653 | 100.0% | 0.08 | 0.39 |
| apache_builds | JSON+gzip | 10270 | 10.9% | 0.92 | 0.53 |
| apache_builds | JSON+zstd | 11569 | 12.2% | 0.25 | 0.47 |
| apache_builds | MessagePack | 84082 | 88.8% | 0.06 | 0.36 |
| apache_builds | deDUP | 43192 | 45.6% | 5.11 | 0.49 |
| apache_builds | deDUP+zstd | 13566 | 14.3% | 5.38 | 0.65 |
| apache_builds | deDUP L4 | 7939 | 8.4% | 0.78 | 0.36 |
| apache_builds | deDUP L4+zstd | 7790 | 8.2% | 0.98 | 0.38 |
| canada | JSON | 2063469 | 100.0% | 2.79 | 6.42 |
| canada | JSON+gzip | 547361 | 26.5% | 63.78 | 11.63 |
| canada | JSON+zstd | 563121 | 27.3% | 10.28 | 8.53 |
| canada | MessagePack | 1056793 | 51.2% | 1.21 | 3.97 |
| canada | deDUP | 790383 | 38.3% | 12.95 | 3.71 |
| canada | deDUP+zstd | 609619 | 29.5% | 16.53 | 4.78 |
| canada | deDUP L4 | 327241 | 15.9% | 11.05 | 5.99 |
| canada | deDUP L4+zstd | 327256 | 15.9% | 11.33 | 6.19 |
| citm_catalog | JSON | 500299 | 100.0% | 0.52 | 3.85 |
| citm_catalog | JSON+gzip | 16041 | 3.2% | 2.10 | 4.25 |
| citm_catalog | JSON+zstd | 12346 | 2.5% | 0.92 | 4.17 |
| citm_catalog | MessagePack | 342473 | 68.5% | 0.42 | 3.42 |
| citm_catalog | deDUP | 58534 | 11.7% | 1.59 | 1.29 |
| citm_catalog | deDUP+zstd | 12046 | 2.4% | 1.72 | 1.41 |
| citm_catalog | deDUP L4 | 9543 | 1.9% | 1.71 | 1.66 |
| citm_catalog | deDUP L4+zstd | 9552 | 1.9% | 1.81 | 1.77 |
| github_events | JSON | 53329 | 100.0% | 0.04 | 0.21 |
| github_events | JSON+gzip | 9501 | 17.8% | 0.52 | 0.28 |
| github_events | JSON+zstd | 9201 | 17.3% | 0.21 | 0.28 |
| github_events | MessagePack | 48969 | 91.8% | 0.02 | 0.17 |
| github_events | deDUP | 28284 | 53.0% | 2.22 | 0.18 |
| github_events | deDUP+zstd | 10856 | 20.4% | 2.33 | 0.25 |
| github_events | deDUP L4 | 8989 | 16.9% | 0.52 | 0.17 |
| github_events | deDUP L4+zstd | 8998 | 16.9% | 0.58 | 0.22 |
| gsoc-2018 | JSON | 3070045 | 100.0% | 1.66 | 4.03 |
| gsoc-2018 | JSON+gzip | 1022982 | 33.3% | 76.54 | 13.24 |
| gsoc-2018 | JSON+zstd | 456089 | 14.9% | 8.10 | 6.37 |
| gsoc-2018 | MessagePack | 2991956 | 97.5% | 1.00 | 3.04 |
| gsoc-2018 | deDUP | 883793 | 28.8% | 44.84 | 5.47 |
| gsoc-2018 | deDUP+zstd | 434134 | 14.1% | 51.88 | 6.85 |
| gsoc-2018 | deDUP L4 | 396739 | 12.9% | 25.71 | 3.94 |
| gsoc-2018 | deDUP L4+zstd | 396532 | 12.9% | 26.74 | 4.62 |
| instruments | JSON | 108313 | 100.0% | 0.13 | 0.83 |
| instruments | JSON+gzip | 2958 | 2.7% | 0.41 | 0.90 |
| instruments | JSON+zstd | 3115 | 2.9% | 0.28 | 0.94 |
| instruments | MessagePack | 84565 | 78.1% | 0.08 | 0.74 |
| instruments | deDUP | 9184 | 8.5% | 0.26 | 0.22 |
| instruments | deDUP+zstd | 2516 | 2.3% | 0.36 | 0.31 |
| instruments | deDUP L4 | 2910 | 2.7% | 0.52 | 0.33 |
| instruments | deDUP L4+zstd | 2919 | 2.7% | 0.57 | 0.50 |
| marine_ik | JSON | 1846639 | 100.0% | 4.95 | 13.36 |
| marine_ik | JSON+gzip | 413525 | 22.4% | 56.86 | 17.87 |
| marine_ik | JSON+zstd | 438071 | 23.7% | 11.22 | 15.23 |
| marine_ik | MessagePack | 1549146 | 83.9% | 3.71 | 10.76 |
| marine_ik | deDUP | 787197 | 42.6% | 15.10 | 5.55 |
| marine_ik | deDUP+zstd | 443033 | 24.0% | 16.96 | 6.51 |
| marine_ik | deDUP L4 | 307252 | 16.6% | 15.25 | 9.67 |
| marine_ik | deDUP L4+zstd | 307267 | 16.6% | 16.37 | 9.55 |
| mesh | JSON | 650576 | 100.0% | 1.34 | 1.61 |
| mesh | JSON+gzip | 185393 | 28.5% | 22.94 | 3.31 |
| mesh | JSON+zstd | 184378 | 28.3% | 3.89 | 2.63 |
| mesh | MessagePack | 413633 | 63.6% | 0.39 | 1.12 |
| mesh | deDUP | 303863 | 46.7% | 3.80 | 1.05 |
| mesh | deDUP+zstd | 201853 | 31.0% | 4.84 | 1.34 |
| mesh | deDUP L4 | 124618 | 19.2% | 4.36 | 2.03 |
| mesh | deDUP L4+zstd | 124627 | 19.2% | 4.63 | 2.15 |
| numbers | JSON | 150122 | 100.0% | 0.24 | 0.30 |
| numbers | JSON+gzip | 68485 | 45.6% | 6.10 | 1.16 |
| numbers | JSON+zstd | 67750 | 45.1% | 1.04 | 0.48 |
| numbers | MessagePack | 90012 | 60.0% | 0.04 | 0.13 |
| numbers | deDUP | 79871 | 53.2% | 1.17 | 0.12 |
| numbers | deDUP+zstd | 67702 | 45.1% | 1.30 | 0.26 |
| numbers | deDUP L4 | 53659 | 35.7% | 1.06 | 0.41 |
| numbers | deDUP L4+zstd | 53668 | 35.7% | 1.11 | 0.54 |
| random | JSON | 461466 | 100.0% | 0.47 | 2.91 |
| random | JSON+gzip | 69563 | 15.1% | 6.17 | 3.71 |
| random | JSON+zstd | 65184 | 14.1% | 1.31 | 3.22 |
| random | MessagePack | 380054 | 82.4% | 0.36 | 2.46 |
| random | deDUP | 124749 | 27.0% | 5.56 | 1.33 |
| random | deDUP+zstd | 50518 | 10.9% | 6.19 | 1.67 |
| random | deDUP L4 | 44212 | 9.6% | 3.74 | 1.84 |
| random | deDUP L4+zstd | 43245 | 9.4% | 3.89 | 2.02 |
| semanticscholar-corpus | JSON | 8588350 | 100.0% | 7.52 | 25.72 |
| semanticscholar-corpus | JSON+gzip | 3516616 | 40.9% | 188.90 | 59.14 |
| semanticscholar-corpus | JSON+zstd | 3402671 | 39.6% | 44.44 | 37.91 |
| semanticscholar-corpus | MessagePack | 8020385 | 93.4% | 4.03 | 22.85 |
| semanticscholar-corpus | deDUP | 6055070 | 70.5% | 163.55 | 32.73 |
| semanticscholar-corpus | deDUP+zstd | 3738469 | 43.5% | 192.33 | 40.73 |
| semanticscholar-corpus | deDUP L4 | 2706216 | 31.5% | 91.95 | 24.27 |
| semanticscholar-corpus | deDUP L4+zstd | 2706285 | 31.5% | 93.54 | 25.20 |
| twitter | JSON | 466906 | 100.0% | 0.33 | 2.08 |
| twitter | JSON+gzip | 44225 | 9.5% | 3.25 | 2.63 |
| twitter | JSON+zstd | 40869 | 8.8% | 0.78 | 2.31 |
| twitter | MessagePack | 401510 | 86.0% | 0.21 | 1.83 |
| twitter | deDUP | 90298 | 19.3% | 12.24 | 0.86 |
| twitter | deDUP+zstd | 41525 | 8.9% | 12.58 | 1.13 |
| twitter | deDUP L4 | 37158 | 8.0% | 2.34 | 1.06 |
| twitter | deDUP L4+zstd | 37167 | 8.0% | 2.57 | 1.29 |
| update-center | JSON | 532959 | 100.0% | 0.45 | 2.72 |
| update-center | JSON+gzip | 118366 | 22.2% | 8.10 | 3.84 |
| update-center | JSON+zstd | 116695 | 21.9% | 1.84 | 3.08 |
| update-center | MessagePack | 475913 | 89.3% | 0.32 | 2.39 |
| update-center | deDUP | 245847 | 46.1% | 24.81 | 2.34 |
| update-center | deDUP+zstd | 127170 | 23.9% | 26.75 | 2.70 |
| update-center | deDUP L4 | 100101 | 18.8% | 5.36 | 1.88 |
| update-center | deDUP L4+zstd | 100110 | 18.8% | 5.72 | 1.97 |
