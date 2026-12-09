# deDUP ablation on the simdjson-data corpus

Sizes relative to compact JSON. Level 4 drops value references and tokens: its legend holds keys and shapes only, like the "+ shapes" column, which is therefore the fair input for a byte compressor. Timings are encode times, the median of 5 run(s), summed over the documents; the zstd rows include the deDUP encoding.

| document | JSON bytes | keys in the legend | + shapes | + value references | + tokens (L3) | + columns and entropy (L4) | shapes + zstd-3 | shapes + zstd-19 | L3 + zstd-3 | L3 + zstd-19 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| amazon_cellphones | 276880 | 96.2% | 96.2% | 91.5% | 63.2% | 15.5% | 19.1% | 16.4% | 20.4% | 18.2% |
| apache_builds | 94653 | 78.3% | 75.6% | 71.4% | 45.6% | 8.4% | 13.3% | 11.8% | 14.3% | 12.7% |
| canada | 2063469 | 39.7% | 39.7% | 38.3% | 38.3% | 15.9% | 26.8% | 23.1% | 29.4% | 26.0% |
| citm_catalog | 500299 | 29.0% | 23.9% | 11.8% | 11.7% | 1.9% | 2.3% | 1.8% | 2.4% | 2.0% |
| github_events | 53329 | 78.2% | 76.7% | 69.4% | 53.0% | 16.8% | 18.2% | 17.1% | 20.4% | 19.2% |
| gsoc-2018 | 3070045 | 93.5% | 92.9% | 36.4% | 28.8% | 12.9% | 14.8% | 12.0% | 14.1% | 12.4% |
| instruments | 108313 | 16.6% | 10.7% | 8.5% | 8.5% | 2.7% | 2.2% | 2.1% | 2.3% | 2.1% |
| marine_ik | 1846639 | 50.9% | 48.9% | 42.6% | 42.6% | 16.6% | 22.5% | 18.0% | 24.0% | 19.7% |
| mesh | 650576 | 55.6% | 55.6% | 46.7% | 46.7% | 19.2% | 27.7% | 24.0% | 31.1% | 25.4% |
| numbers | 150122 | 53.2% | 53.2% | 53.2% | 53.2% | 35.7% | 45.1% | 39.6% | 45.1% | 39.6% |
| random | 461466 | 64.4% | 60.0% | 30.0% | 27.0% | 9.6% | 12.3% | 10.2% | 10.9% | 9.6% |
| semanticscholar-corpus | 8588350 | 83.0% | 81.4% | 80.2% | 70.5% | 31.5% | 38.9% | 33.2% | 43.5% | 36.9% |
| twitter | 466906 | 50.8% | 47.9% | 22.9% | 19.3% | 8.0% | 8.4% | 7.7% | 8.9% | 8.1% |
| update-center | 532959 | 70.1% | 67.4% | 61.1% | 46.1% | 18.8% | 21.7% | 19.2% | 23.5% | 21.3% |
| **whole corpus** | **18864006** | **72.4%** | **70.9%** | **58.1%** | **51.3%** | **22.1%** | **28.2%** | **23.9%** | **30.8%** | **26.3%** |

| encoding | encode ms |
|---|--:|
| shapes (keys and shapes) | 16.9 |
| L3 | 248.2 |
| L4 | 170.3 |
| shapes + zstd-3 | 60.9 |
| shapes + zstd-19 | 3601.0 |
| L3 + zstd-3 | 283.2 |
| L3 + zstd-19 | 3073.1 |
