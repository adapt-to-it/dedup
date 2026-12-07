# OpenZL on the simdjson-data corpus

OpenZL CLI `Demo CLI for OpenZL. Version 0.3.0`, mean of 5 iterations; encode and decode include serde_json, as for the other JSON rows of [bench_corpus.md](bench_corpus.md), from which the JSON, Brotli-11 and deDUP L4 columns are copied. OpenZL has no JSON parser: JSON goes through its generic graph (profile `serial`). *Trained* is trained on the document itself, which favours OpenZL; the training time is not in the encode time.

| document | JSON | OpenZL | OpenZL trained | Brotli-11 | deDUP L4 | smaller (bytes) | OpenZL trained enc ms | dec ms | training s | deDUP L4 enc ms | dec ms |
| --- | --: | --: | --: | --: | --: | --- | --: | --: | --: | --: | --: |
| amazon_cellphones | 277674 | 17.7% | 16.2% | 14.4% | 15.4% | deDUP L4 (42885 < 45094) | 2.6 | 0.7 | 9.5 | 2.35 | 0.67 |
| apache_builds | 94653 | 11.7% | 10.8% | 9.6% | 8.4% | deDUP L4 (7939 < 10194) | 0.8 | 0.4 | 7.6 | 0.68 | 0.28 |
| canada | 2063469 | 25.0% | 23.0% | 20.9% | 15.9% | deDUP L4 (327241 < 474303) | 32.1 | 7.7 | 59.3 | 11.1 | 5.63 |
| citm_catalog | 500299 | 2.8% | 1.9% | 1.6% | 1.9% | OpenZL (9393 <= 9543) | 1.4 | 3.8 | 10.9 | 1.65 | 0.97 |
| github_events | 53329 | 17.8% | 16.3% | 14.1% | 16.9% | OpenZL (8674 <= 8989) | 0.4 | 0.2 | 5.7 | 0.56 | 0.14 |
| gsoc-2018 | 3070045 | 13.6% | 13.0% | 11.3% | 12.9% | deDUP L4 (396739 < 397622) | 22.0 | 5.4 | 51.5 | 21.77 | 3.45 |
| instruments | 108313 | 3.0% | 2.3% | 2.0% | 2.7% | OpenZL (2503 <= 2910) | 0.3 | 0.8 | 6.9 | 0.57 | 0.18 |
| marine_ik | 1846639 | 22.6% | 21.0% | 16.4% | 16.6% | deDUP L4 (307252 < 387000) | 28.6 | 13.0 | 39.7 | 14.71 | 7.81 |
| mesh | 650576 | 29.0% | 26.3% | 21.7% | 19.2% | deDUP L4 (124618 < 171415) | 2.4 | 2.2 | 25.5 | 4.06 | 1.64 |
| numbers | 150122 | 44.6% | 41.8% | 40.5% | 35.7% | deDUP L4 (53659 < 62798) | 0.6 | 0.4 | 7.5 | 0.97 | 0.39 |
| random | 461466 | 13.4% | 12.0% | 9.5% | 9.6% | deDUP L4 (44212 < 55233) | 3.9 | 3.2 | 11.2 | 3.43 | 1.34 |
| semanticscholar-corpus | 8588350 | 38.6% | 36.1% | 30.1% | 31.5% | deDUP L4 (2706216 < 3104158) | 129.6 | 35.4 | 303.4 | 88.81 | 20.62 |
| twitter | 466906 | 9.0% | 8.1% | 6.8% | 8.0% | deDUP L4 (37158 < 37766) | 1.8 | 2.3 | 9.1 | 2.17 | 0.76 |
| update-center | 532959 | 20.9% | 19.7% | 17.2% | 18.8% | deDUP L4 (100101 < 105176) | 5.6 | 3.1 | 17.3 | 4.85 | 1.54 |
| **whole corpus** | 18864800 | 27.7% | 25.8% | 21.8% | 22.1% | deDUP L4 on 11 of 14 | 232.2 | 78.5 | 565.1 | 157.7 | 45.4 |

## Small messages

Same split as [bench_corpus_small.md](bench_corpus_small.md): OpenZL is trained on the even records and measured on the odd ones, like the zstd dictionary; the trained compressor is not counted.

| dataset | JSON | OpenZL | OpenZL trained | JSON+zstd-19+dict | deDUP L4 | OpenZL trained enc ms | dec ms |
| --- | --: | --: | --: | --: | --: | --: | --: |
| apache_builds | 46151 | 118.6% | 110.9% | 33.7% | 93.4% | 2.2 | 1.1 |
| citm_catalog | 226126 | 22.9% | 17.6% | 6.0% | 18.4% | 1.3 | 2.7 |
| instruments | 8773 | 127.4% | 126.9% | 37.1% | 84.7% | 0.4 | 0.2 |
| random | 230247 | 90.4% | 78.0% | 16.6% | 83.1% | 4.6 | 3.7 |
| semanticscholar-corpus | 1657719 | 62.2% | 57.5% | 36.4% | 64.5% | 24.0 | 12.5 |
| twitter | 237284 | 36.5% | 33.9% | 12.5% | 38.5% | 1.4 | 1.6 |
