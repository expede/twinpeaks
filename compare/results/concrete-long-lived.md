## long-lived: encoded sizes, 1 runs

### Fragments of about 2^4 commits

| | alex, no adoption | alex, tiered τ=10 | hybrid: one log, per-peak σ | single root |
|---|---|---|---|---|
| stored proofs per fragment | 368 B | 366 B | 367 B | 243 B |
| … σ per fragment | 2.65 | 2.63 | 2.63 | 1.00 |
| persisted per fragment (σ + openings) | 278 B | 277 B | 276 B | 120 B |
| … extra vs single root | +158 B | +157 B | +157 B | +0 B |
| … one-commit witnesses per fragment to break even | 1.5 | 1.5 | 1.5 | – |
| fragments rebuilt from commits + persisted, verified | 131035 / 131035 | 131035 / 131035 | 131035 / 131035 | 131035 / 131035 |
| one-commit witness | 244 B (max 591 B) | 244 B (max 591 B) | 245 B (max 687 B) | 353 B (max 833 B) |
| fork witness (straddling fragment) | 357 B (max 1130 B) | 356 B (max 1062 B) | 357 B (max 912 B) | 426 B (max 945 B) |
| … cut commits whose count is revealed | 8 | 8 | 8 | 15 |
| extra stored per fragment vs single root | +125 B | +124 B | +124 B | +0 B |
| one-commit witnesses per fragment to break even | 1.1 | 1.1 | 1.2 | – |
| proofs built, decoded, verified | 654558 | 652235 | 651711 | 385058 |
| model ≠ encoded size | 0 | 0 | 0 | 0 |
| build / verify time | 6.03 s / 40.37 s | 6.15 s / 40.42 s | 9.86 s / 44.18 s | 6.18 s / 24.48 s |

### Fragments of about 2^8 commits

| | alex, no adoption | alex, tiered τ=10 | hybrid: one log, per-peak σ | single root |
|---|---|---|---|---|
| stored proofs per fragment | 671 B | 642 B | 632 B | 371 B |
| … σ per fragment | 4.95 | 4.67 | 4.53 | 1.00 |
| persisted per fragment (σ + openings) | 520 B | 490 B | 476 B | 178 B |
| … extra vs single root | +342 B | +312 B | +298 B | +0 B |
| … one-commit witnesses per fragment to break even | 1.7 | 1.6 | 1.5 | – |
| fragments rebuilt from commits + persisted, verified | 8290 / 8290 | 8290 / 8290 | 8290 / 8290 | 8290 / 8290 |
| one-commit witness | 360 B (max 592 B) | 364 B (max 592 B) | 369 B (max 751 B) | 563 B (max 961 B) |
| fork witness (straddling fragment) | 591 B (max 2175 B) | 562 B (max 1506 B) | 553 B (max 1112 B) | 683 B (max 1025 B) |
| … cut commits whose count is revealed | 116 | 122 | 125 | 250 |
| extra stored per fragment vs single root | +299 B | +270 B | +261 B | +0 B |
| one-commit witnesses per fragment to break even | 1.5 | 1.4 | 1.3 | – |
| proofs built, decoded, verified | 65035 | 61338 | 59570 | 24841 |
| model ≠ encoded size | 0 | 0 | 0 | 0 |
| build / verify time | 3.60 s / 7.73 s | 3.71 s / 7.54 s | 7.42 s / 10.66 s | 0.77 s / 4.51 s |

### Fragments of about 2^12 commits

| | alex, no adoption | alex, tiered τ=10 | hybrid: one log, per-peak σ | single root |
|---|---|---|---|---|
| stored proofs per fragment | 1898 B | 1093 B | 913 B | 498 B |
| … σ per fragment | 16.08 | 8.36 | 6.54 | 1.00 |
| persisted per fragment (σ + openings) | 1689 B | 878 B | 686 B | 241 B |
| … extra vs single root | +1448 B | +637 B | +445 B | +0 B |
| … one-commit witnesses per fragment to break even | 4.6 | 2.1 | 1.7 | – |
| fragments rebuilt from commits + persisted, verified | 485 / 485 | 485 / 485 | 485 / 485 | 485 / 485 |
| one-commit witness | 451 B (max 592 B) | 465 B (max 592 B) | 507 B (max 720 B) | 765 B (max 1057 B) |
| fork witness (straddling fragment) | 1904 B (max 9900 B) | 959 B (max 2426 B) | 757 B (max 1049 B) | 942 B (max 1282 B) |
| … cut commits whose count is revealed | 1297 | 1401 | 2149 | 4017 |
| extra stored per fragment vs single root | +1399 B | +594 B | +414 B | +0 B |
| one-commit witnesses per fragment to break even | 4.5 | 2.0 | 1.6 | – |
| proofs built, decoded, verified | 11735 | 5872 | 4482 | 1455 |
| model ≠ encoded size | 0 | 0 | 0 | 0 |
| build / verify time | 1.49 s / 2.89 s | 1.58 s / 2.60 s | 4.40 s / 4.70 s | 0.06 s / 2.45 s |

