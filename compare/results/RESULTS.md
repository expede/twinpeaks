# Results (2026-11-27, x86_64-linux, one core)

Reproduce: `cargo run --release --bin report -- results/report.json` and `cargo bench --bench ops`.

## CPU (criterion median)

| Benchmark                                                           | Time      |
|---------------------------------------------------------------------|-----------|
| primitive/ed25519 sign                                              | 12.565 µs |
| primitive/ed25519 verify_strict                                     | 31.611 µs |
| primitive/blake3 node hash                                          | 98.863 ns |
| writer per commit/alex                                              | 60.560 µs |
| writer per commit/single root                                       | 14.750 µs |
| full holder per commit/alex                                         | 10.147 ms |
| full holder per commit/single root                                  | 9.7084 ms |
| partial verifier, one commit k back/alex/0                          | 36.053 µs |
| partial verifier, one commit k back/single root/0                   | 35.111 µs |
| partial verifier, one commit k back/alex/1                          | 36.221 µs |
| partial verifier, one commit k back/single root/1                   | 35.462 µs |
| partial verifier, one commit k back/alex/100                        | 38.046 µs |
| partial verifier, one commit k back/single root/100                 | 36.902 µs |
| partial verifier, one commit k back/alex/10000                      | 39.672 µs |
| partial verifier, one commit k back/single root/10000               | 37.771 µs |
| verify a 256-commit fragment/alex (boundary slice of the 2^12 peak) | 156.78 µs |
| verify a 256-commit fragment/single root (exact σ)                  | 144.50 µs |
| build fork witness, 1000 missing/alex (redact straddling peak)      | 1.8364 ms |
| build fork witness, 1000 missing/single root                        | 34.303 µs |

> [!NOTE]
> `full holder per commit` and `verify a 256-commit fragment` are per batch (256 commits).
> Alex's writer time is as implemented: `complete_step` re-verifies each signature
> (+31.6 µs) and `prepare_step` derives every salt from the root (64 GGM hashes per leaf,
> about 13 µs). Neither is inherent to the design; spec §6.1 describes a frontier.
> The single-root fork benchmark reads cached MMR nodes; Alex's slicer replays the
> straddling peak (4,096 leaves here).



## Concrete construction (typical, 1 run)

Every proof below was built by the real implementations, encoded (`src/wire.rs`), decoded and verified. Reproduce: `cargo run --release --bin concrete -- typical 1`.

### Fragments of about 2^4 commits

|                                                 | alex, no adoption | alex, tiered τ=10 | hybrid: one log, per-peak σ | single root       |
|-------------------------------------------------|-------------------|-------------------|-----------------------------|-------------------|
| stored proofs per fragment                      | 365 B             | 366 B             | 366 B                       | 242 B             |
| … σ per fragment                                | 2.63              | 2.63              | 2.62                        | 1.00              |
| one-commit witness                              | 244 B (max 526 B) | 244 B (max 591 B) | 244 B (max 558 B)           | 351 B (max 769 B) |
| fork witness (straddling fragment)              | 358 B (max 868 B) | 356 B (max 793 B) | 355 B (max 819 B)           | 424 B (max 769 B) |
| … cut commits whose count is revealed           | 8                 | 7                 | 8                           | 15                |
| extra stored per fragment vs single root        | +124 B            | +124 B            | +124 B                      | +0 B              |
| one-commit witnesses per fragment to break even | 1.2               | 1.2               | 1.2                         | –                 |
| proofs built, decoded, verified                 | 33211             | 33183             | 33099                       | 19574             |
| model ≠ encoded size                            | 0                 | 0                 | 0                           | 0                 |
| build / verify time                             | 0.32 s / 1.23 s   | 0.33 s / 1.25 s   | 0.39 s / 1.23 s             | 0.31 s / 0.80 s   |

### Fragments of about 2^8 commits

|                                                 | alex, no adoption  | alex, tiered τ=10  | hybrid: one log, per-peak σ | single root       |
|-------------------------------------------------|--------------------|--------------------|-----------------------------|-------------------|
| stored proofs per fragment                      | 662 B              | 625 B              | 625 B                       | 370 B             |
| … σ per fragment                                | 4.87               | 4.53               | 4.49                        | 1.00              |
| one-commit witness                              | 362 B (max 558 B)  | 370 B (max 591 B)  | 371 B (max 624 B)           | 566 B (max 801 B) |
| fork witness (straddling fragment)              | 591 B (max 1479 B) | 556 B (max 1155 B) | 551 B (max 962 B)           | 685 B (max 946 B) |
| … cut commits whose count is revealed           | 116                | 123                | 127                         | 242               |
| extra stored per fragment vs single root        | +292 B             | +255 B             | +255 B                      | +0 B              |
| one-commit witnesses per fragment to break even | 1.4                | 1.3                | 1.3                         | –                 |
| proofs built, decoded, verified                 | 3078               | 2869               | 2836                        | 1190              |
| model ≠ encoded size                            | 0                  | 0                  | 0                           | 0                 |
| build / verify time                             | 0.21 s / 0.18 s    | 0.20 s / 0.17 s    | 0.27 s / 0.17 s             | 0.04 s / 0.13 s   |

### Fragments of about 2^12 commits

|                                                 | alex, no adoption   | alex, tiered τ=10  | hybrid: one log, per-peak σ | single root        |
|-------------------------------------------------|---------------------|--------------------|-----------------------------|--------------------|
| stored proofs per fragment                      | 1535 B              | 1011 B             | 886 B                       | 473 B              |
| … σ per fragment                                | 12.68               | 7.68               | 6.42                        | 1.00               |
| one-commit witness                              | 438 B (max 592 B)   | 451 B (max 592 B)  | 490 B (max 592 B)           | 732 B (max 865 B)  |
| fork witness (straddling fragment)              | 1676 B (max 5079 B) | 899 B (max 1584 B) | 706 B (max 909 B)           | 871 B (max 1186 B) |
| … cut commits whose count is revealed           | 735                 | 1271               | 1391                        | 2632               |
| extra stored per fragment vs single root        | +1062 B             | +537 B             | +412 B                      | +0 B               |
| one-commit witnesses per fragment to break even | 3.6                 | 1.9                | 1.7                         | –                  |
| proofs built, decoded, verified                 | 604                 | 347                | 285                         | 93                 |
| model ≠ encoded size                            | 0                   | 0                  | 0                           | 0                  |
| build / verify time                             | 0.10 s / 0.09 s     | 0.11 s / 0.08 s    | 0.18 s / 0.08 s             | 0.00 s / 0.09 s    |


## Structural model, all scenarios

## bot: 115746117 commits, 60 sessions (mean of runs)

### bot

|                                         | alex, no adoption  | alex, tiered τ=8   | alex, tiered τ=10  | alex, full adoption | hybrid: one log, per-peak σ | single root, lag 0 | single root, lag 1 | single root        |
|-----------------------------------------|--------------------|--------------------|--------------------|---------------------|-----------------------------|--------------------|--------------------|--------------------|
| holder state                            | 52 KB              | 33 KB              | 28 KB              | 1.0 KB              | 1.0 KB                      | 275 B              | 275 B              | 275 B              |
| sequences in state                      | 60.0               | 60.0               | 60.0               | 1.0                 | 1.0                         | 1.0                | 1.0                | 1.0                |
| update per commit                       | 136 B              | 136 B              | 136 B              | 136 B               | 136 B                       | 88 B               | 88 B               | 88 B               |
| … without sibling hashes                | 104 B              | 104 B              | 104 B              | 104 B               | 104 B                       | 88 B               | 88 B               | 88 B               |
| signatures per commit                   | 1.00               | 1.00               | 1.00               | 1.00                | 1.00                        | 1.00               | 1.00               | 1.00               |
| re-salts per commit                     | 0.00               | 0.00               | 0.00               | 29.84               | 0.00                        | 0.00               | 0.00               | 0.00               |
| fragment proofs per commit, 2^12        | 0.2 B              | 0.2 B              | 0.2 B              | 0.2 B               | 0.2 B                       | 0.1 B              | 0.1 B              | 0.1 B              |
| σ per fragment, 2^12                    | 6.57               | 6.57               | 6.57               | 6.55                | 6.55                        | 1.00               | 1.00               | 1.00               |
| via fragment σ, 2^12: one commit        | 498 B (max 828 B)  | 498 B (max 828 B)  | 498 B (max 827 B)  | 499 B (max 924 B)   | 499 B (max 924 B)           | 695 B (max 1.1 KB) | 727 B (max 1.1 KB) | 759 B (max 1.2 KB) |
| via fragment σ, 2^12: fork witness      | 751 B (max 1.9 KB) | 750 B (max 1.6 KB) | 751 B (max 1.6 KB) | 751 B (max 1.4 KB)  | 751 B (max 1.4 KB)          | 880 B (max 1.3 KB) | 913 B (max 1.3 KB) | 945 B (max 1.4 KB) |
| via fragment σ, 2^12: cut count exposed | 2048               | 2052               | 2049               | 2051                | 2054                        | 4104               | 4104               | 4104               |
| single proof, 0 back                    | 129 B              | 140 B              | 140 B              | 150 B               | 150 B                       | 172 B              | 129 B              | 129 B              |
| single proof, 1 back                    | 151 B              | 151 B              | 151 B              | 215 B               | 215 B                       | 246 B              | 225 B              | 161 B              |
| single proof, 2 back                    | 151 B              | 162 B              | 162 B              | 226 B               | 226 B                       | 268 B              | 278 B              | 225 B              |
| single proof, 3 back                    | 279 B              | 204 B              | 204 B              | 226 B               | 226 B                       | 268 B              | 278 B              | 246 B              |
| single proof, 10 back                   | 312 B              | 280 B              | 280 B              | 301 B               | 301 B                       | 364 B              | 406 B              | 417 B              |
| single proof, 100 back                  | 366 B              | 355 B              | 355 B              | 398 B               | 398 B                       | 492 B              | 534 B              | 598 B              |
| single proof, 1000 back                 | 431 B              | 431 B              | 431 B              | 431 B               | 431 B                       | 545 B              | 588 B              | 652 B              |
| single proof, 10000 back                | 559 B              | 559 B              | 559 B              | 538 B               | 538 B                       | 705 B              | 748 B              | 812 B              |
| fork witness, 1 missing                 | 68 KB              | 44 KB              | 37 KB              | 1.3 KB              | 1.3 KB                      | 324 B              | 324 B              | 324 B              |
| … missing count exposed, 1              | 0                  | 1                  | 1                  | 1                   | 1                           | 1                  | 1                  | 1                  |
| fork witness, 10 missing                | 68 KB              | 44 KB              | 37 KB              | 1.3 KB              | 1.3 KB                      | 409 B              | 452 B              | 484 B              |
| … missing count exposed, 10             | 7                  | 6                  | 6                  | 5                   | 5                           | 10                 | 10                 | 10                 |
| fork witness, 100 missing               | 68 KB              | 44 KB              | 37 KB              | 1.3 KB              | 1.3 KB                      | 505 B              | 548 B              | 612 B              |
| … missing count exposed, 100            | 75                 | 53                 | 53                 | 31                  | 31                          | 100                | 100                | 100                |
| fork witness, 1000 missing              | 68 KB              | 44 KB              | 37 KB              | 1.2 KB              | 1.2 KB                      | 537 B              | 580 B              | 644 B              |
| … missing count exposed, 1000           | 506                | 398                | 569                | 675                 | 675                         | 1000               | 1000               | 1000               |
| fork witness, 10000 missing             | 68 KB              | 43 KB              | 36 KB              | 1.1 KB              | 1.1 KB                      | 649 B              | 692 B              | 756 B              |
| … missing count exposed, 10000          | 4386               | 4278               | 3766               | 5920                | 5920                        | 10000              | 10000              | 10000              |

## long-lived: 2284513 commits, 1000 sessions (mean of runs)

### long-lived

|                                         | alex, no adoption  | alex, tiered τ=8    | alex, tiered τ=10  | alex, full adoption | hybrid: one log, per-peak σ | single root, lag 0 | single root, lag 1 | single root        |
|-----------------------------------------|--------------------|---------------------|--------------------|---------------------|-----------------------------|--------------------|--------------------|--------------------|
| holder state                            | 429 KB             | 130 KB              | 73 KB              | 832 B               | 832 B                       | 235 B              | 235 B              | 235 B              |
| sequences in state                      | 1000.0             | 841.8               | 609.0              | 1.0                 | 1.0                         | 1.0                | 1.0                | 1.0                |
| update per commit                       | 136 B              | 136 B               | 136 B              | 136 B               | 136 B                       | 88 B               | 88 B               | 88 B               |
| … without sibling hashes                | 104 B              | 104 B               | 104 B              | 104 B               | 104 B                       | 88 B               | 88 B               | 88 B               |
| signatures per commit                   | 1.00               | 1.00                | 1.00               | 1.00                | 1.00                        | 1.00               | 1.00               | 1.00               |
| re-salts per commit                     | 0.00               | 0.06                | 0.20               | 482.65              | 0.00                        | 0.00               | 0.00               | 0.00               |
| fragment proofs per commit, 2^4         | 22.9 B             | 22.9 B              | 22.9 B             | 22.9 B              | 22.9 B                      | 15.8 B             | 15.5 B             | 15.2 B             |
| σ per fragment, 2^4                     | 2.64               | 2.64                | 2.64               | 2.63                | 2.63                        | 1.00               | 1.00               | 1.00               |
| fragment proofs per commit, 2^8         | 2.6 B              | 2.5 B               | 2.5 B              | 2.5 B               | 2.5 B                       | 1.5 B              | 1.5 B              | 1.5 B              |
| σ per fragment, 2^8                     | 4.95               | 4.71                | 4.71               | 4.58                | 4.56                        | 1.00               | 1.00               | 1.00               |
| fragment proofs per commit, 2^12        | 0.4 B              | 0.3 B               | 0.3 B              | 0.2 B               | 0.2 B                       | 0.1 B              | 0.1 B              | 0.1 B              |
| σ per fragment, 2^12                    | 15.05              | 9.09                | 8.30               | 6.67                | 6.52                        | 1.00               | 1.00               | 1.00               |
| via fragment σ, 2^4: one commit         | 244 B (max 636 B)  | 244 B (max 629 B)   | 244 B (max 623 B)  | 245 B (max 732 B)   | 245 B (max 732 B)           | 318 B (max 801 B)  | 336 B (max 833 B)  | 353 B (max 903 B)  |
| via fragment σ, 2^4: fork witness       | 357 B (max 1.1 KB) | 357 B (max 930 B)   | 357 B (max 1016 B) | 357 B (max 1.1 KB)  | 357 B (max 955 B)           | 382 B (max 926 B)  | 405 B (max 929 B)  | 427 B (max 971 B)  |
| via fragment σ, 2^4: cut count exposed  | 8                  | 8                   | 8                  | 8                   | 8                           | 16                 | 16                 | 16                 |
| via fragment σ, 2^8: one commit         | 361 B (max 630 B)  | 361 B (max 630 B)   | 362 B (max 605 B)  | 365 B (max 758 B)   | 369 B (max 758 B)           | 502 B (max 891 B)  | 533 B (max 916 B)  | 563 B (max 980 B)  |
| via fragment σ, 2^8: fork witness       | 586 B (max 2.3 KB) | 567 B (max 1.5 KB)  | 564 B (max 1.5 KB) | 562 B (max 1.4 KB)  | 556 B (max 1.1 KB)          | 625 B (max 1.0 KB) | 656 B (max 1.1 KB) | 687 B (max 1.1 KB) |
| via fragment σ, 2^8: cut count exposed  | 117                | 117                 | 116                | 115                 | 126                         | 253                | 253                | 253                |
| via fragment σ, 2^12: one commit        | 451 B (max 618 B)  | 452 B (max 618 B)   | 452 B (max 630 B)  | 462 B (max 707 B)   | 499 B (max 733 B)           | 695 B (max 987 B)  | 726 B (max 987 B)  | 759 B (max 1.0 KB) |
| via fragment σ, 2^12: fork witness      | 1.6 KB (max 10 KB) | 1.0 KB (max 3.3 KB) | 932 B (max 2.3 KB) | 816 B (max 1.6 KB)  | 749 B (max 1.1 KB)          | 879 B (max 1.2 KB) | 910 B (max 1.2 KB) | 943 B (max 1.2 KB) |
| via fragment σ, 2^12: cut count exposed | 1120               | 1112                | 1182               | 1042                | 2035                        | 4076               | 4076               | 4076               |
| single proof, 0 back                    | 146 B              | 140 B               | 140 B              | 146 B               | 146 B                       | 167 B              | 129 B              | 129 B              |
| single proof, 1 back                    | 179 B              | 172 B               | 153 B              | 160 B               | 160 B                       | 193 B              | 174 B              | 161 B              |
| single proof, 2 back                    | 192 B              | 185 B               | 191 B              | 198 B               | 198 B                       | 238 B              | 251 B              | 251 B              |
| single proof, 3 back                    | 192 B              | 186 B               | 217 B              | 224 B               | 224 B                       | 276 B              | 289 B              | 302 B              |
| single proof, 10 back                   | 256 B              | 263 B               | 262 B              | 249 B               | 249 B                       | 315 B              | 353 B              | 366 B              |
| single proof, 100 back                  | 327 B              | 327 B               | 333 B              | 346 B               | 346 B                       | 443 B              | 481 B              | 494 B              |
| single proof, 1000 back                 | 405 B              | 392 B               | 411 B              | 431 B               | 463 B                       | 603 B              | 641 B              | 654 B              |
| single proof, 10000 back                | 469 B              | 469 B               | 469 B              | 482 B               | 591 B                       | 782 B              | 820 B              | 833 B              |
| fork witness, 1 missing                 | 554 KB             | 158 KB              | 86 KB              | 1.1 KB              | 1.1 KB                      | 282 B              | 282 B              | 282 B              |
| … missing count exposed, 1              | 1                  | 1                   | 1                  | 1                   | 1                           | 1                  | 1                  | 1                  |
| fork witness, 10 missing                | 554 KB             | 158 KB              | 86 KB              | 1.0 KB              | 1.0 KB                      | 356 B              | 394 B              | 407 B              |
| … missing count exposed, 10             | 5                  | 3                   | 6                  | 6                   | 6                           | 10                 | 10                 | 10                 |
| fork witness, 100 missing               | 554 KB             | 158 KB              | 86 KB              | 995 B               | 995 B                       | 432 B              | 471 B              | 484 B              |
| … missing count exposed, 100            | 64                 | 72                  | 70                 | 80                  | 80                          | 100                | 100                | 100                |
| fork witness, 1000 missing              | 553 KB             | 158 KB              | 86 KB              | 926 B               | 926 B                       | 535 B              | 573 B              | 586 B              |
| … missing count exposed, 1000           | 210                | 366                 | 570                | 622                 | 622                         | 1000               | 1000               | 1000               |
| fork witness, 10000 missing             | 551 KB             | 157 KB              | 85 KB              | 842 B               | 842 B                       | 650 B              | 688 B              | 701 B              |
| … missing count exposed, 10000          | 2741               | 3631                | 3273               | 4502                | 4502                        | 10000              | 10000              | 10000              |

## typical: 80341 commits, 40 sessions (mean of runs)

### typical

| | alex, no adoption | alex, tiered τ=8 | alex, tiered τ=10 | alex, full adoption | hybrid: one log, per-peak σ | single root, lag 0 | single root, lag 1 | single root |
|---|---|---|---|---|---|---|---|---|
| holder state | 17 KB | 5.5 KB | 3.2 KB | 708 B | 708 B | 210 B | 210 B | 210 B |
| sequences in state | 40.0 | 33.1 | 23.8 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |
| update per commit | 136 B | 136 B | 136 B | 136 B | 136 B | 88 B | 88 B | 88 B |
| … without sibling hashes | 104 B | 104 B | 104 B | 104 B | 104 B | 88 B | 88 B | 88 B |
| signatures per commit | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| re-salts per commit | 0.00 | 0.07 | 0.26 | 19.01 | 0.00 | 0.00 | 0.00 | 0.00 |
| fragment proofs per commit, 2^4 | 22.9 B | 22.9 B | 22.9 B | 22.9 B | 22.9 B | 15.8 B | 15.4 B | 15.1 B |
| σ per fragment, 2^4 | 2.64 | 2.63 | 2.63 | 2.63 | 2.63 | 1.00 | 1.00 | 1.00 |
| fragment proofs per commit, 2^8 | 2.7 B | 2.5 B | 2.5 B | 2.5 B | 2.5 B | 1.5 B | 1.5 B | 1.5 B |
| σ per fragment, 2^8 | 5.09 | 4.75 | 4.74 | 4.61 | 4.60 | 1.00 | 1.00 | 1.00 |
| fragment proofs per commit, 2^12 | 0.5 B | 0.3 B | 0.3 B | 0.2 B | 0.2 B | 0.1 B | 0.1 B | 0.1 B |
| σ per fragment, 2^12 | 17.34 | 9.44 | 8.29 | 6.71 | 6.46 | 1.00 | 1.00 | 1.00 |
| via fragment σ, 2^4: one commit | 244 B (max 526 B) | 244 B (max 528 B) | 244 B (max 533 B) | 244 B (max 579 B) | 245 B (max 579 B) | 317 B (max 663 B) | 335 B (max 697 B) | 352 B (max 726 B) |
| via fragment σ, 2^4: fork witness | 357 B (max 872 B) | 356 B (max 817 B) | 356 B (max 826 B) | 357 B (max 827 B) | 357 B (max 814 B) | 381 B (max 723 B) | 405 B (max 758 B) | 426 B (max 781 B) |
| via fragment σ, 2^4: cut count exposed | 8 | 8 | 8 | 8 | 8 | 16 | 16 | 16 |
| via fragment σ, 2^8: one commit | 357 B (max 524 B) | 359 B (max 532 B) | 358 B (max 527 B) | 363 B (max 586 B) | 370 B (max 588 B) | 502 B (max 747 B) | 533 B (max 772 B) | 562 B (max 817 B) |
| via fragment σ, 2^8: fork witness | 603 B (max 1.6 KB) | 569 B (max 1.1 KB) | 569 B (max 1.1 KB) | 563 B (max 1.1 KB) | 552 B (max 929 B) | 619 B (max 873 B) | 649 B (max 903 B) | 679 B (max 925 B) |
| via fragment σ, 2^8: cut count exposed | 114 | 115 | 114 | 110 | 121 | 244 | 244 | 244 |
| via fragment σ, 2^12: one commit | 436 B (max 534 B) | 440 B (max 532 B) | 440 B (max 530 B) | 449 B (max 553 B) | 490 B (max 580 B) | 673 B (max 801 B) | 706 B (max 831 B) | 740 B (max 871 B) |
| via fragment σ, 2^12: fork witness | 1.8 KB (max 4.4 KB) | 1.1 KB (max 1.9 KB) | 995 B (max 1.6 KB) | 815 B (max 1.2 KB) | 709 B (max 903 B) | 832 B (max 997 B) | 864 B (max 1.0 KB) | 898 B (max 1.0 KB) |
| via fragment σ, 2^12: cut count exposed | 974 | 974 | 978 | 920 | 1938 | 3852 | 3852 | 3852 |
| single proof, 0 back | 141 B | 135 B | 135 B | 135 B | 135 B | 156 B | 129 B | 129 B |
| single proof, 1 back | 166 B | 163 B | 169 B | 174 B | 174 B | 211 B | 199 B | 161 B |
| single proof, 2 back | 171 B | 187 B | 192 B | 200 B | 200 B | 247 B | 257 B | 235 B |
| single proof, 3 back | 201 B | 211 B | 218 B | 216 B | 216 B | 271 B | 281 B | 283 B |
| single proof, 10 back | 250 B | 246 B | 253 B | 250 B | 250 B | 323 B | 345 B | 374 B |
| single proof, 100 back | 338 B | 340 B | 340 B | 348 B | 354 B | 476 B | 503 B | 542 B |
| single proof, 1000 back | 408 B | 410 B | 416 B | 421 B | 455 B | 620 B | 647 B | 686 B |
| single proof, 10000 back | 480 B | 482 B | 484 B | 497 B | 553 B | 772 B | 799 B | 838 B |
| fork witness, 1 missing | 23 KB | 6.7 KB | 3.8 KB | 901 B | 901 B | 251 B | 251 B | 251 B |
| … missing count exposed, 1 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 1 |
| fork witness, 10 missing | 22 KB | 6.6 KB | 3.7 KB | 831 B | 831 B | 321 B | 345 B | 376 B |
| … missing count exposed, 10 | 4 | 4 | 5 | 5 | 5 | 10 | 10 | 10 |
| fork witness, 100 missing | 22 KB | 6.5 KB | 3.7 KB | 754 B | 754 B | 436 B | 463 B | 501 B |
| … missing count exposed, 100 | 54 | 46 | 55 | 47 | 47 | 100 | 100 | 100 |
| fork witness, 1000 missing | 22 KB | 6.3 KB | 3.5 KB | 679 B | 679 B | 533 B | 560 B | 598 B |
| … missing count exposed, 1000 | 310 | 486 | 525 | 582 | 582 | 1000 | 1000 | 1000 |
| fork witness, 10000 missing | 19 KB | 5.4 KB | 3.1 KB | 575 B | 575 B | 646 B | 673 B | 712 B |
| … missing count exposed, 10000 | 1641 | 1800 | 2466 | 4616 | 4616 | 10000 | 10000 | 10000 |
