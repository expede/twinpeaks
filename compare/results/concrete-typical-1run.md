## typical: encoded sizes, 1 runs

### Fragments of about 2^4 commits

| | alex, no adoption | alex, tiered τ=10 | hybrid: one log, per-peak σ | single root |
|---|---|---|---|---|
| stored proofs per fragment | 365 B | 366 B | 366 B | 242 B |
| … σ per fragment | 2.63 | 2.63 | 2.62 | 1.00 |
| persisted per fragment (σ + openings) | 276 B | 276 B | 275 B | 120 B |
| … extra vs single root | +156 B | +157 B | +156 B | +0 B |
| … one-commit witnesses per fragment to break even | 1.5 | 1.5 | 1.5 | – |
| fragments rebuilt from commits + persisted, verified | 6665 / 6665 | 6665 / 6665 | 6665 / 6665 | 6665 / 6665 |
| one-commit witness | 244 B (max 526 B) | 244 B (max 591 B) | 244 B (max 558 B) | 351 B (max 769 B) |
| fork witness (straddling fragment) | 358 B (max 868 B) | 356 B (max 793 B) | 355 B (max 819 B) | 424 B (max 769 B) |
| … cut commits whose count is revealed | 8 | 7 | 8 | 15 |
| extra stored per fragment vs single root | +124 B | +124 B | +124 B | +0 B |
| one-commit witnesses per fragment to break even | 1.2 | 1.2 | 1.2 | – |
| proofs built, decoded, verified | 33211 | 33183 | 33099 | 19574 |
| model ≠ encoded size | 0 | 0 | 0 | 0 |
| build / verify time | 0.34 s / 2.20 s | 0.33 s / 2.12 s | 0.44 s / 2.37 s | 0.35 s / 1.42 s |

### Fragments of about 2^8 commits

| | alex, no adoption | alex, tiered τ=10 | hybrid: one log, per-peak σ | single root |
|---|---|---|---|---|
| stored proofs per fragment | 662 B | 625 B | 625 B | 370 B |
| … σ per fragment | 4.87 | 4.53 | 4.49 | 1.00 |
| persisted per fragment (σ + openings) | 512 B | 476 B | 471 B | 179 B |
| … extra vs single root | +332 B | +297 B | +292 B | +0 B |
| … one-commit witnesses per fragment to break even | 1.6 | 1.5 | 1.5 | – |
| fragments rebuilt from commits + persisted, verified | 398 / 398 | 398 / 398 | 398 / 398 | 398 / 398 |
| one-commit witness | 362 B (max 558 B) | 370 B (max 591 B) | 371 B (max 624 B) | 566 B (max 801 B) |
| fork witness (straddling fragment) | 591 B (max 1479 B) | 556 B (max 1155 B) | 551 B (max 962 B) | 685 B (max 946 B) |
| … cut commits whose count is revealed | 116 | 123 | 127 | 242 |
| extra stored per fragment vs single root | +292 B | +255 B | +255 B | +0 B |
| one-commit witnesses per fragment to break even | 1.4 | 1.3 | 1.3 | – |
| proofs built, decoded, verified | 3078 | 2869 | 2836 | 1190 |
| model ≠ encoded size | 0 | 0 | 0 | 0 |
| build / verify time | 0.21 s / 0.44 s | 0.24 s / 0.46 s | 0.29 s / 0.47 s | 0.04 s / 0.23 s |

### Fragments of about 2^12 commits

| | alex, no adoption | alex, tiered τ=10 | hybrid: one log, per-peak σ | single root |
|---|---|---|---|---|
| stored proofs per fragment | 1535 B | 1011 B | 886 B | 473 B |
| … σ per fragment | 12.68 | 7.68 | 6.42 | 1.00 |
| persisted per fragment (σ + openings) | 1331 B | 806 B | 674 B | 234 B |
| … extra vs single root | +1097 B | +572 B | +440 B | +0 B |
| … one-commit witnesses per fragment to break even | 3.7 | 2.0 | 1.8 | – |
| fragments rebuilt from commits + persisted, verified | 31 / 31 | 31 / 31 | 31 / 31 | 31 / 31 |
| one-commit witness | 438 B (max 592 B) | 451 B (max 592 B) | 490 B (max 592 B) | 732 B (max 865 B) |
| fork witness (straddling fragment) | 1676 B (max 5079 B) | 899 B (max 1584 B) | 706 B (max 909 B) | 871 B (max 1186 B) |
| … cut commits whose count is revealed | 735 | 1271 | 1391 | 2632 |
| extra stored per fragment vs single root | +1062 B | +537 B | +412 B | +0 B |
| one-commit witnesses per fragment to break even | 3.6 | 1.9 | 1.7 | – |
| proofs built, decoded, verified | 604 | 347 | 285 | 93 |
| model ≠ encoded size | 0 | 0 | 0 | 0 |
| build / verify time | 0.11 s / 0.20 s | 0.11 s / 0.17 s | 0.21 s / 0.26 s | 0.00 s / 0.18 s |

