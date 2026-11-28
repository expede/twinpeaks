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


## bot: 115746117 commits, 60 sessions (mean of runs)

### bot

|                                  | alex, no adoption | alex, tiered τ=8 | alex, tiered τ=10 | alex, full adoption | single root |
|----------------------------------|-------------------|------------------|-------------------|---------------------|-------------|
| holder state                     | 52 KB             | 33 KB            | 28 KB             | 1.0 KB              | 275 B       |
| sequences in state               | 60.0              | 60.0             | 60.0              | 1.0                 | 1.0         |
| update per commit                | 136 B             | 136 B            | 136 B             | 136 B               | 88 B        |
| … without sibling hashes         | 104 B             | 104 B            | 104 B             | 104 B               | 88 B        |
| signatures per commit            | 1.00              | 1.00             | 1.00              | 1.00                | 1.00        |
| re-salts per commit              | 0.00              | 0.00             | 0.00              | 29.84               | 0.00        |
| fragment proofs per commit, 2^12 | 0.2 B             | 0.2 B            | 0.2 B             | 0.2 B               | 0.1 B       |
| σ per fragment, 2^12             | 6.57              | 6.57             | 6.57              | 6.55                | 1.00        |
| single proof, 0 back             | 129 B             | 140 B            | 140 B             | 150 B               | 129 B       |
| single proof, 1 back             | 151 B             | 151 B            | 151 B             | 215 B               | 161 B       |
| single proof, 2 back             | 151 B             | 162 B            | 162 B             | 226 B               | 225 B       |
| single proof, 3 back             | 279 B             | 204 B            | 204 B             | 226 B               | 246 B       |
| single proof, 10 back            | 312 B             | 280 B            | 280 B             | 301 B               | 417 B       |
| single proof, 100 back           | 366 B             | 355 B            | 355 B             | 398 B               | 598 B       |
| single proof, 1000 back          | 431 B             | 431 B            | 431 B             | 431 B               | 652 B       |
| single proof, 10000 back         | 559 B             | 559 B            | 559 B             | 538 B               | 812 B       |
| fork witness, 1 missing          | 68 KB             | 44 KB            | 37 KB             | 1.3 KB              | 324 B       |
| … missing count exposed, 1       | 0                 | 1                | 1                 | 1                   | 1           |
| fork witness, 10 missing         | 68 KB             | 44 KB            | 37 KB             | 1.3 KB              | 484 B       |
| … missing count exposed, 10      | 7                 | 6                | 6                 | 5                   | 10          |
| fork witness, 100 missing        | 68 KB             | 44 KB            | 37 KB             | 1.3 KB              | 612 B       |
| … missing count exposed, 100     | 75                | 53               | 53                | 31                  | 100         |
| fork witness, 1000 missing       | 68 KB             | 44 KB            | 37 KB             | 1.2 KB              | 644 B       |
| … missing count exposed, 1000    | 506               | 398              | 569               | 675                 | 1000        |
| fork witness, 10000 missing      | 68 KB             | 43 KB            | 36 KB             | 1.1 KB              | 756 B       |
| … missing count exposed, 10000   | 4386              | 4278             | 3766              | 5920                | 10000       |

## long-lived: 2284513 commits, 1000 sessions (mean of runs)

### long-lived

|                                  | alex, no adoption | alex, tiered τ=8 | alex, tiered τ=10 | alex, full adoption | single root |
|----------------------------------|-------------------|------------------|-------------------|---------------------|-------------|
| holder state                     | 429 KB            | 130 KB           | 73 KB             | 832 B               | 235 B       |
| sequences in state               | 1000.0            | 841.8            | 609.0             | 1.0                 | 1.0         |
| update per commit                | 136 B             | 136 B            | 136 B             | 136 B               | 88 B        |
| … without sibling hashes         | 104 B             | 104 B            | 104 B             | 104 B               | 88 B        |
| signatures per commit            | 1.00              | 1.00             | 1.00              | 1.00                | 1.00        |
| re-salts per commit              | 0.00              | 0.06             | 0.20              | 482.65              | 0.00        |
| fragment proofs per commit, 2^4  | 22.9 B            | 22.9 B           | 22.9 B            | 22.9 B              | 15.2 B      |
| σ per fragment, 2^4              | 2.64              | 2.64             | 2.64              | 2.63                | 1.00        |
| fragment proofs per commit, 2^8  | 2.6 B             | 2.5 B            | 2.5 B             | 2.5 B               | 1.5 B       |
| σ per fragment, 2^8              | 4.95              | 4.71             | 4.71              | 4.58                | 1.00        |
| fragment proofs per commit, 2^12 | 0.4 B             | 0.3 B            | 0.3 B             | 0.2 B               | 0.1 B       |
| σ per fragment, 2^12             | 15.05             | 9.09             | 8.30              | 6.67                | 1.00        |
| single proof, 0 back             | 146 B             | 140 B            | 140 B             | 146 B               | 129 B       |
| single proof, 1 back             | 179 B             | 172 B            | 153 B             | 160 B               | 161 B       |
| single proof, 2 back             | 192 B             | 185 B            | 191 B             | 198 B               | 251 B       |
| single proof, 3 back             | 192 B             | 186 B            | 217 B             | 224 B               | 302 B       |
| single proof, 10 back            | 256 B             | 263 B            | 262 B             | 249 B               | 366 B       |
| single proof, 100 back           | 327 B             | 327 B            | 333 B             | 346 B               | 494 B       |
| single proof, 1000 back          | 405 B             | 392 B            | 411 B             | 431 B               | 654 B       |
| single proof, 10000 back         | 469 B             | 469 B            | 469 B             | 482 B               | 833 B       |
| fork witness, 1 missing          | 554 KB            | 158 KB           | 86 KB             | 1.1 KB              | 282 B       |
| … missing count exposed, 1       | 1                 | 1                | 1                 | 1                   | 1           |
| fork witness, 10 missing         | 554 KB            | 158 KB           | 86 KB             | 1.0 KB              | 407 B       |
| … missing count exposed, 10      | 5                 | 3                | 6                 | 6                   | 10          |
| fork witness, 100 missing        | 554 KB            | 158 KB           | 86 KB             | 995 B               | 484 B       |
| … missing count exposed, 100     | 64                | 72               | 70                | 80                  | 100         |
| fork witness, 1000 missing       | 553 KB            | 158 KB           | 86 KB             | 926 B               | 586 B       |
| … missing count exposed, 1000    | 210               | 366              | 570               | 622                 | 1000        |
| fork witness, 10000 missing      | 551 KB            | 157 KB           | 85 KB             | 842 B               | 701 B       |
| … missing count exposed, 10000   | 2741              | 3631             | 3273              | 4502                | 10000       |

## typical: 80341 commits, 40 sessions (mean of runs)

### typical

|                                  | alex, no adoption | alex, tiered τ=8 | alex, tiered τ=10 | alex, full adoption | single root |
|----------------------------------|-------------------|------------------|-------------------|---------------------|-------------|
| holder state                     | 17 KB             | 5.5 KB           | 3.2 KB            | 708 B               | 210 B       |
| sequences in state               | 40.0              | 33.1             | 23.8              | 1.0                 | 1.0         |
| update per commit                | 136 B             | 136 B            | 136 B             | 136 B               | 88 B        |
| … without sibling hashes         | 104 B             | 104 B            | 104 B             | 104 B               | 88 B        |
| signatures per commit            | 1.00              | 1.00             | 1.00              | 1.00                | 1.00        |
| re-salts per commit              | 0.00              | 0.07             | 0.26              | 19.01               | 0.00        |
| fragment proofs per commit, 2^4  | 22.9 B            | 22.9 B           | 22.9 B            | 22.9 B              | 15.1 B      |
| σ per fragment, 2^4              | 2.64              | 2.63             | 2.63              | 2.63                | 1.00        |
| fragment proofs per commit, 2^8  | 2.7 B             | 2.5 B            | 2.5 B             | 2.5 B               | 1.5 B       |
| σ per fragment, 2^8              | 5.09              | 4.75             | 4.74              | 4.61                | 1.00        |
| fragment proofs per commit, 2^12 | 0.5 B             | 0.3 B            | 0.3 B             | 0.2 B               | 0.1 B       |
| σ per fragment, 2^12             | 17.34             | 9.44             | 8.29              | 6.71                | 1.00        |
| single proof, 0 back             | 141 B             | 135 B            | 135 B             | 135 B               | 129 B       |
| single proof, 1 back             | 166 B             | 163 B            | 169 B             | 174 B               | 161 B       |
| single proof, 2 back             | 171 B             | 187 B            | 192 B             | 200 B               | 235 B       |
| single proof, 3 back             | 201 B             | 211 B            | 218 B             | 216 B               | 283 B       |
| single proof, 10 back            | 250 B             | 246 B            | 253 B             | 250 B               | 374 B       |
| single proof, 100 back           | 338 B             | 340 B            | 340 B             | 348 B               | 542 B       |
| single proof, 1000 back          | 408 B             | 410 B            | 416 B             | 421 B               | 686 B       |
| single proof, 10000 back         | 480 B             | 482 B            | 484 B             | 497 B               | 838 B       |
| fork witness, 1 missing          | 23 KB             | 6.7 KB           | 3.8 KB            | 901 B               | 251 B       |
| … missing count exposed, 1       | 0                 | 0                | 0                 | 0                   | 1           |
| fork witness, 10 missing         | 22 KB             | 6.6 KB           | 3.7 KB            | 831 B               | 376 B       |
| … missing count exposed, 10      | 4                 | 4                | 5                 | 5                   | 10          |
| fork witness, 100 missing        | 22 KB             | 6.5 KB           | 3.7 KB            | 754 B               | 501 B       |
| … missing count exposed, 100     | 54                | 46               | 55                | 47                  | 100         |
| fork witness, 1000 missing       | 22 KB             | 6.3 KB           | 3.5 KB            | 679 B               | 598 B       |
| … missing count exposed, 1000    | 310               | 486              | 525               | 582                 | 1000        |
| fork witness, 10000 missing      | 19 KB             | 5.4 KB           | 3.1 KB            | 575 B               | 712 B       |
| … missing count exposed, 10000   | 1641              | 1800             | 2466              | 4616                | 10000       |
