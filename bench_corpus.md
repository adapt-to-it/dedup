# deDUP benchmark on the simdjson-data corpus

Timings are the median of 5 run(s).

| dataset | format | bytes | % vs JSON | encode ms | decode ms |
|---|---|--:|--:|--:|--:|
| amazon_cellphones | JSON | 277674 | 100.0% | 0.19 | 0.89 |
| amazon_cellphones | JSON+gzip | 47961 | 17.3% | 4.06 | 1.14 |
| amazon_cellphones | JSON+zstd | 50439 | 18.2% | 1.00 | 0.98 |
| amazon_cellphones | MessagePack | 269513 | 97.1% | 0.08 | 0.44 |
| amazon_cellphones | deDUP | 175124 | 63.1% | 14.04 | 1.16 |
| amazon_cellphones | deDUP+zstd | 57176 | 20.6% | 14.36 | 1.35 |
| amazon_cellphones | deDUP L4 | 42885 | 15.4% | 2.37 | 0.66 |
| amazon_cellphones | deDUP L4+zstd | 42894 | 15.4% | 2.57 | 0.83 |
| apache_builds | JSON | 94653 | 100.0% | 0.08 | 0.38 |
| apache_builds | JSON+gzip | 10270 | 10.9% | 0.86 | 0.51 |
| apache_builds | JSON+zstd | 11569 | 12.2% | 0.25 | 0.44 |
| apache_builds | MessagePack | 84082 | 88.8% | 0.06 | 0.33 |
| apache_builds | deDUP | 43192 | 45.6% | 4.90 | 0.41 |
| apache_builds | deDUP+zstd | 13566 | 14.3% | 5.02 | 0.48 |
| apache_builds | deDUP L4 | 7939 | 8.4% | 0.69 | 0.27 |
| apache_builds | deDUP L4+zstd | 7790 | 8.2% | 0.76 | 0.30 |
| canada | JSON | 2063469 | 100.0% | 2.86 | 6.48 |
| canada | JSON+gzip | 547361 | 26.5% | 63.41 | 11.74 |
| canada | JSON+zstd | 563121 | 27.3% | 10.15 | 8.48 |
| canada | MessagePack | 1056793 | 51.2% | 1.17 | 4.18 |
| canada | deDUP | 790383 | 38.3% | 12.54 | 3.44 |
| canada | deDUP+zstd | 609619 | 29.5% | 16.16 | 4.63 |
| canada | deDUP L4 | 327241 | 15.9% | 11.01 | 6.09 |
| canada | deDUP L4+zstd | 327256 | 15.9% | 11.27 | 5.81 |
| citm_catalog | JSON | 500299 | 100.0% | 0.45 | 3.81 |
| citm_catalog | JSON+gzip | 16041 | 3.2% | 2.05 | 4.06 |
| citm_catalog | JSON+zstd | 12346 | 2.5% | 0.77 | 3.96 |
| citm_catalog | MessagePack | 342473 | 68.5% | 0.42 | 3.41 |
| citm_catalog | deDUP | 58534 | 11.7% | 1.39 | 0.63 |
| citm_catalog | deDUP+zstd | 12046 | 2.4% | 1.66 | 0.71 |
| citm_catalog | deDUP L4 | 9543 | 1.9% | 1.67 | 0.97 |
| citm_catalog | deDUP L4+zstd | 9552 | 1.9% | 1.75 | 1.02 |
| github_events | JSON | 53329 | 100.0% | 0.04 | 0.20 |
| github_events | JSON+gzip | 9501 | 17.8% | 0.49 | 0.31 |
| github_events | JSON+zstd | 9201 | 17.3% | 0.21 | 0.29 |
| github_events | MessagePack | 48969 | 91.8% | 0.02 | 0.17 |
| github_events | deDUP | 28284 | 53.0% | 2.18 | 0.15 |
| github_events | deDUP+zstd | 10856 | 20.4% | 2.39 | 0.23 |
| github_events | deDUP L4 | 8989 | 16.9% | 0.55 | 0.14 |
| github_events | deDUP L4+zstd | 8998 | 16.9% | 0.63 | 0.19 |
| gsoc-2018 | JSON | 3070045 | 100.0% | 1.73 | 4.03 |
| gsoc-2018 | JSON+gzip | 1022982 | 33.3% | 75.98 | 13.03 |
| gsoc-2018 | JSON+zstd | 456089 | 14.9% | 8.21 | 6.17 |
| gsoc-2018 | MessagePack | 2991956 | 97.5% | 0.97 | 2.98 |
| gsoc-2018 | deDUP | 883793 | 28.8% | 47.66 | 5.00 |
| gsoc-2018 | deDUP+zstd | 434134 | 14.1% | 51.90 | 6.11 |
| gsoc-2018 | deDUP L4 | 396739 | 12.9% | 23.01 | 3.49 |
| gsoc-2018 | deDUP L4+zstd | 396532 | 12.9% | 23.31 | 3.91 |
| instruments | JSON | 108313 | 100.0% | 0.11 | 0.78 |
| instruments | JSON+gzip | 2958 | 2.7% | 0.45 | 0.85 |
| instruments | JSON+zstd | 3115 | 2.9% | 0.26 | 0.87 |
| instruments | MessagePack | 84565 | 78.1% | 0.09 | 0.70 |
| instruments | deDUP | 9184 | 8.5% | 0.25 | 0.09 |
| instruments | deDUP+zstd | 2516 | 2.3% | 0.31 | 0.17 |
| instruments | deDUP L4 | 2910 | 2.7% | 0.42 | 0.18 |
| instruments | deDUP L4+zstd | 2919 | 2.7% | 0.57 | 0.32 |
| marine_ik | JSON | 1846639 | 100.0% | 4.78 | 12.77 |
| marine_ik | JSON+gzip | 413525 | 22.4% | 55.23 | 15.97 |
| marine_ik | JSON+zstd | 438071 | 23.7% | 10.79 | 13.49 |
| marine_ik | MessagePack | 1549146 | 83.9% | 1.98 | 9.24 |
| marine_ik | deDUP | 787197 | 42.6% | 12.41 | 3.62 |
| marine_ik | deDUP+zstd | 443033 | 24.0% | 15.22 | 4.69 |
| marine_ik | deDUP L4 | 307252 | 16.6% | 14.13 | 7.57 |
| marine_ik | deDUP L4+zstd | 307267 | 16.6% | 14.90 | 7.78 |
| mesh | JSON | 650576 | 100.0% | 1.25 | 1.46 |
| mesh | JSON+gzip | 185393 | 28.5% | 21.03 | 3.29 |
| mesh | JSON+zstd | 184378 | 28.3% | 3.74 | 2.39 |
| mesh | MessagePack | 413633 | 63.6% | 0.35 | 0.97 |
| mesh | deDUP | 303863 | 46.7% | 3.69 | 0.72 |
| mesh | deDUP+zstd | 201853 | 31.0% | 4.61 | 1.20 |
| mesh | deDUP L4 | 124618 | 19.2% | 4.08 | 1.71 |
| mesh | deDUP L4+zstd | 124627 | 19.2% | 4.15 | 1.83 |
| numbers | JSON | 150122 | 100.0% | 0.24 | 0.29 |
| numbers | JSON+gzip | 68485 | 45.6% | 6.11 | 0.78 |
| numbers | JSON+zstd | 67750 | 45.1% | 1.16 | 0.45 |
| numbers | MessagePack | 90012 | 60.0% | 0.04 | 0.11 |
| numbers | deDUP | 79871 | 53.2% | 1.07 | 0.09 |
| numbers | deDUP+zstd | 67702 | 45.1% | 1.31 | 0.27 |
| numbers | deDUP L4 | 53659 | 35.7% | 0.96 | 0.39 |
| numbers | deDUP L4+zstd | 53668 | 35.7% | 1.10 | 0.51 |
| random | JSON | 461466 | 100.0% | 0.44 | 2.82 |
| random | JSON+gzip | 69563 | 15.1% | 5.99 | 3.58 |
| random | JSON+zstd | 65184 | 14.1% | 1.20 | 3.09 |
| random | MessagePack | 380054 | 82.4% | 0.35 | 2.49 |
| random | deDUP | 124749 | 27.0% | 5.22 | 0.86 |
| random | deDUP+zstd | 50518 | 10.9% | 6.04 | 1.10 |
| random | deDUP L4 | 44212 | 9.6% | 3.54 | 1.38 |
| random | deDUP L4+zstd | 43245 | 9.4% | 3.57 | 1.38 |
| semanticscholar-corpus | JSON | 8588350 | 100.0% | 7.02 | 26.67 |
| semanticscholar-corpus | JSON+gzip | 3516616 | 40.9% | 185.68 | 58.02 |
| semanticscholar-corpus | JSON+zstd | 3402671 | 39.6% | 42.04 | 35.80 |
| semanticscholar-corpus | MessagePack | 8020385 | 93.4% | 3.83 | 22.50 |
| semanticscholar-corpus | deDUP | 6055070 | 70.5% | 161.78 | 29.63 |
| semanticscholar-corpus | deDUP+zstd | 3738469 | 43.5% | 192.94 | 37.73 |
| semanticscholar-corpus | deDUP L4 | 2706216 | 31.5% | 91.83 | 20.99 |
| semanticscholar-corpus | deDUP L4+zstd | 2706285 | 31.5% | 89.63 | 22.41 |
| twitter | JSON | 466906 | 100.0% | 0.31 | 2.07 |
| twitter | JSON+gzip | 44225 | 9.5% | 3.06 | 2.59 |
| twitter | JSON+zstd | 40869 | 8.8% | 1.15 | 2.22 |
| twitter | MessagePack | 401510 | 86.0% | 0.22 | 1.78 |
| twitter | deDUP | 90298 | 19.3% | 11.87 | 0.53 |
| twitter | deDUP+zstd | 41525 | 8.9% | 12.48 | 0.77 |
| twitter | deDUP L4 | 37158 | 8.0% | 2.74 | 0.77 |
| twitter | deDUP L4+zstd | 37167 | 8.0% | 2.32 | 0.87 |
| update-center | JSON | 532959 | 100.0% | 0.45 | 2.65 |
| update-center | JSON+gzip | 118366 | 22.2% | 8.02 | 3.67 |
| update-center | JSON+zstd | 116695 | 21.9% | 1.79 | 3.02 |
| update-center | MessagePack | 475913 | 89.3% | 0.36 | 2.29 |
| update-center | deDUP | 245847 | 46.1% | 24.59 | 1.92 |
| update-center | deDUP+zstd | 127170 | 23.9% | 26.09 | 2.25 |
| update-center | deDUP L4 | 100101 | 18.8% | 4.96 | 1.55 |
| update-center | deDUP L4+zstd | 100110 | 18.8% | 6.11 | 1.60 |
