## typical: encoded sizes, 3 runs

### Fragments of about 2^4 commits

| | alex, no adoption | alex, tiered τ=10 | hybrid: one log, per-peak σ | single root | single root, lag 2 | MMR, σ per peak | single root, skew (compact, bag) | single root, skew (plain, bag) | single root, skew (compact, chained) | single root, skew (plain, chained) | skew, σ per tree (compact) | skew, σ per tree (plain) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| stored proofs per fragment | 366 B | 365 B | 366 B | 253 B | 242 B | 358 B | 237 B | 253 B | 237 B | 253 B | 382 B | 398 B |
| … σ per fragment | 2.64 | 2.63 | 2.63 | 1.00 | 1.00 | 2.63 | 1.00 | 1.00 | 1.00 | 1.00 | 2.64 | 2.64 |
| persisted per fragment (σ + openings) | 277 B | 276 B | 276 B | 120 B | 120 B | 250 B | 120 B | 120 B | 120 B | 120 B | 251 B | 251 B |
| … extra vs single root | +157 B | +156 B | +156 B | +0 B | +0 B | +131 B | +0 B | +0 B | +0 B | +0 B | +131 B | +131 B |
| … one-commit witnesses per fragment to break even | 2.2 | 2.2 | 2.2 | – | – | 1.6 | – | – | – | – | 3.1 | 4.9 |
| fragments rebuilt from commits + persisted, verified | 19891 / 19891 | 19891 / 19891 | 19891 / 19891 | 19891 / 19891 | 19891 / 19891 | 19891 / 19891 | 19891 / 19891 | 19891 / 19891 | 19891 / 19891 | 19891 / 19891 | 19891 / 19891 | 19891 / 19891 |
| one-commit witness | 244 B (max 591 B) | 245 B (max 591 B) | 245 B (max 622 B) | 317 B (max 673 B) | 353 B (max 769 B) | 235 B (max 611 B) | 357 B (max 1057 B) | 373 B (max 1089 B) | 387 B (max 1121 B) | 433 B (max 1217 B) | 274 B (max 899 B) | 290 B (max 931 B) |
| fork witness (straddling fragment) | 250 B (max 856 B) | 250 B (max 642 B) | 250 B (max 642 B) | 274 B (max 483 B) | 321 B (max 547 B) | 236 B (max 594 B) | 355 B (max 931 B) | 355 B (max 931 B) | 386 B (max 995 B) | 417 B (max 1059 B) | 347 B (max 880 B) | 348 B (max 880 B) |
| … cut commits whose count is revealed | 8 | 8 | 8 | 16 | 16 | 8 | 16 | 16 | 16 | 16 | 8 | 8 |
| extra stored per fragment vs single root | +114 B | +113 B | +114 B | +0 B | -10 B | +105 B | -16 B | +0 B | -16 B | +0 B | +129 B | +146 B |
| one-commit witnesses per fragment to break even | 1.6 | 1.6 | 1.6 | – | – | 1.3 | – | – | – | – | 3.0 | 5.5 |
| proofs built, decoded, verified | 99153 | 98874 | 99009 | 58454 | 58454 | 99009 | 58454 | 58454 | 58454 | 58454 | 99131 | 99131 |
| model ≠ encoded size | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| build / verify time | 2.89 s / 8.85 s | 3.80 s / 11.38 s | 3.63 s / 9.12 s | 1.29 s / 9.57 s | 1.39 s / 10.16 s | 1.37 s / 10.84 s | 1.41 s / 68.68 s | 1.42 s / 69.48 s | 1.78 s / 79.49 s | 1.60 s / 72.68 s | 1.91 s / 9.11 s | 1.82 s / 8.54 s |

### Fragments of about 2^8 commits

| | alex, no adoption | alex, tiered τ=10 | hybrid: one log, per-peak σ | single root | single root, lag 2 | MMR, σ per peak | single root, skew (compact, bag) | single root, skew (plain, bag) | single root, skew (compact, chained) | single root, skew (plain, chained) | skew, σ per tree (compact) | skew, σ per tree (plain) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| stored proofs per fragment | 659 B | 642 B | 642 B | 375 B | 373 B | 645 B | 357 B | 373 B | 357 B | 373 B | 822 B | 837 B |
| … σ per fragment | 4.85 | 4.66 | 4.61 | 1.00 | 1.00 | 4.61 | 1.00 | 1.00 | 1.00 | 1.00 | 4.56 | 4.56 |
| persisted per fragment (σ + openings) | 509 B | 489 B | 484 B | 179 B | 179 B | 456 B | 179 B | 179 B | 179 B | 179 B | 453 B | 453 B |
| … extra vs single root | +330 B | +310 B | +305 B | +0 B | +0 B | +277 B | +0 B | +0 B | +0 B | +0 B | +273 B | +273 B |
| … one-commit witnesses per fragment to break even | 2.4 | 2.2 | 2.3 | – | – | 1.9 | – | – | – | – | – | – |
| fragments rebuilt from commits + persisted, verified | 1214 / 1214 | 1214 / 1214 | 1214 / 1214 | 1214 / 1214 | 1214 / 1214 | 1214 / 1214 | 1214 / 1214 | 1214 / 1214 | 1214 / 1214 | 1214 / 1214 | 1214 / 1214 | 1214 / 1214 |
| one-commit witness | 364 B (max 591 B) | 365 B (max 591 B) | 372 B (max 624 B) | 504 B (max 769 B) | 563 B (max 833 B) | 361 B (max 611 B) | 658 B (max 1153 B) | 674 B (max 1185 B) | 745 B (max 1249 B) | 848 B (max 1409 B) | 517 B (max 995 B) | 533 B (max 995 B) |
| fork witness (straddling fragment) | 405 B (max 2061 B) | 371 B (max 1312 B) | 350 B (max 891 B) | 425 B (max 627 B) | 485 B (max 690 B) | 336 B (max 826 B) | 609 B (max 1123 B) | 609 B (max 1123 B) | 697 B (max 1251 B) | 785 B (max 1475 B) | 607 B (max 1062 B) | 607 B (max 1062 B) |
| … cut commits whose count is revealed | 132 | 138 | 140 | 270 | 270 | 140 | 270 | 270 | 270 | 270 | 142 | 142 |
| extra stored per fragment vs single root | +284 B | +267 B | +267 B | +0 B | -1 B | +270 B | -17 B | -1 B | -17 B | -1 B | +447 B | +463 B |
| one-commit witnesses per fragment to break even | 2.0 | 1.9 | 2.0 | – | – | 1.9 | – | – | – | – | – | – |
| proofs built, decoded, verified | 9369 | 8954 | 8799 | 3636 | 3636 | 8799 | 3636 | 3636 | 3636 | 3636 | 8724 | 8724 |
| model ≠ encoded size | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| build / verify time | 1.70 s / 1.93 s | 1.76 s / 1.95 s | 2.27 s / 2.19 s | 0.24 s / 6.45 s | 0.20 s / 5.17 s | 0.11 s / 1.90 s | 0.15 s / 20.47 s | 0.15 s / 19.09 s | 0.16 s / 20.84 s | 0.15 s / 18.79 s | 0.31 s / 2.26 s | 0.30 s / 2.12 s |

### Fragments of about 2^12 commits

| | alex, no adoption | alex, tiered τ=10 | hybrid: one log, per-peak σ | single root | single root, lag 2 | MMR, σ per peak | single root, skew (compact, bag) | single root, skew (plain, bag) | single root, skew (compact, chained) | single root, skew (plain, chained) | skew, σ per tree (compact) | skew, σ per tree (plain) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| stored proofs per fragment | 1593 B | 1051 B | 874 B | 473 B | 473 B | 894 B | 460 B | 478 B | 460 B | 478 B | 1374 B | 1392 B |
| … σ per fragment | 13.19 | 7.98 | 6.33 | 1.00 | 1.00 | 6.33 | 1.00 | 1.00 | 1.00 | 1.00 | 6.49 | 6.49 |
| persisted per fragment (σ + openings) | 1385 B | 837 B | 664 B | 237 B | 237 B | 641 B | 237 B | 237 B | 237 B | 237 B | 654 B | 654 B |
| … extra vs single root | +1148 B | +600 B | +427 B | +0 B | +0 B | +404 B | +0 B | +0 B | +0 B | +0 B | +417 B | +417 B |
| … one-commit witnesses per fragment to break even | 5.3 | 2.9 | 2.4 | – | – | 2.2 | – | – | – | – | – | – |
| fragments rebuilt from commits + persisted, verified | 83 / 83 | 83 / 83 | 83 / 83 | 83 / 83 | 83 / 83 | 83 / 83 | 83 / 83 | 83 / 83 | 83 / 83 | 83 / 83 | 83 / 83 | 83 / 83 |
| one-commit witness | 455 B (max 592 B) | 461 B (max 592 B) | 494 B (max 624 B) | 670 B (max 897 B) | 734 B (max 929 B) | 482 B (max 611 B) | 952 B (max 1185 B) | 967 B (max 1217 B) | 1088 B (max 1377 B) | 1240 B (max 1601 B) | 762 B (max 1059 B) | 777 B (max 1059 B) |
| fork witness (straddling fragment) | 1474 B (max 7245 B) | 642 B (max 1551 B) | 456 B (max 734 B) | 548 B (max 739 B) | 612 B (max 787 B) | 440 B (max 693 B) | 868 B (max 1091 B) | 868 B (max 1091 B) | 1003 B (max 1315 B) | 1138 B (max 1587 B) | 904 B (max 1524 B) | 904 B (max 1524 B) |
| … cut commits whose count is revealed | 960 | 1375 | 2013 | 3423 | 3423 | 2013 | 3423 | 3423 | 3423 | 3423 | 2016 | 2016 |
| extra stored per fragment vs single root | +1119 B | +578 B | +401 B | +0 B | +0 B | +420 B | -13 B | +5 B | -13 B | +5 B | +901 B | +919 B |
| one-commit witnesses per fragment to break even | 5.2 | 2.8 | 2.3 | – | – | 2.2 | – | – | – | – | – | – |
| proofs built, decoded, verified | 1695 | 971 | 755 | 249 | 249 | 755 | 249 | 249 | 249 | 249 | 765 | 765 |
| model ≠ encoded size | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| build / verify time | 0.74 s / 0.75 s | 1.10 s / 0.99 s | 1.49 s / 1.11 s | 0.01 s / 1.35 s | 0.01 s / 1.51 s | 0.01 s / 0.91 s | 0.01 s / 2.74 s | 0.01 s / 2.93 s | 0.01 s / 2.75 s | 0.01 s / 2.93 s | 0.03 s / 0.97 s | 0.03 s / 0.89 s |

