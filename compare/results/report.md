
## bot: 115746117 commits, 60 sessions (mean of runs)

### bot

| | alex, no adoption | alex, tiered τ=8 | alex, tiered τ=10 | alex, full adoption | hybrid: one log, per-peak σ | single root | single root, lag 1 | single root, lag 2 | MMR, σ per peak | single root, skew (compact, bag) | single root, skew (plain, bag) | single root, skew (compact, chained) | single root, skew (plain, chained) | skew, σ per tree (compact) | skew, σ per tree (plain) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| holder state | 52 KB | 33 KB | 28 KB | 1.0 KB | 1.0 KB | 275 B | 275 B | 275 B | 1.1 KB | 275 B | 275 B | 275 B | 275 B | 1.2 KB | 1.2 KB |
| sequences in state | 60.0 | 60.0 | 60.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |
| update per commit | 136 B | 136 B | 136 B | 136 B | 136 B | 88 B | 88 B | 88 B | 90 B | 88 B | 88 B | 88 B | 88 B | 90 B | 90 B |
| … without sibling hashes | 104 B | 104 B | 104 B | 104 B | 104 B | 88 B | 88 B | 88 B | 90 B | 88 B | 88 B | 88 B | 88 B | 90 B | 90 B |
| signatures per commit | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| re-salts per commit | 0.00 | 0.00 | 0.00 | 29.84 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| fragment proofs per commit, 2^12 | 0.2 B | 0.2 B | 0.2 B | 0.2 B | 0.2 B | 0.1 B | 0.1 B | 0.1 B | 0.2 B | 0.1 B | 0.1 B | 0.1 B | 0.1 B | 0.3 B | 0.3 B |
| σ per fragment, 2^12 | 6.57 | 6.57 | 6.57 | 6.55 | 6.55 | 1.00 | 1.00 | 1.00 | 6.55 | 1.00 | 1.00 | 1.00 | 1.00 | 6.56 | 6.56 |
| via fragment σ, 2^12: one commit | 498 B (max 828 B) | 498 B (max 828 B) | 498 B (max 827 B) | 499 B (max 924 B) | 499 B (max 924 B) | 695 B (max 1.1 KB) | 727 B (max 1.1 KB) | 759 B (max 1.2 KB) | 487 B (max 910 B) | 971 B (max 1.9 KB) | 987 B (max 1.9 KB) | 1.1 KB (max 2.1 KB) | 1.3 KB (max 2.3 KB) | 763 B (max 1.6 KB) | 779 B (max 1.6 KB) |
| via fragment σ, 2^12: fork witness | 751 B (max 1.9 KB) | 750 B (max 1.6 KB) | 751 B (max 1.6 KB) | 751 B (max 1.4 KB) | 751 B (max 1.4 KB) | 880 B (max 1.3 KB) | 913 B (max 1.3 KB) | 945 B (max 1.4 KB) | 439 B (max 949 B) | 908 B (max 1.6 KB) | 908 B (max 1.6 KB) | 1.0 KB (max 1.8 KB) | 1.2 KB (max 2.1 KB) | 895 B (max 2.0 KB) | 895 B (max 2.0 KB) |
| via fragment σ, 2^12: cut count exposed | 2048 | 2052 | 2049 | 2051 | 2054 | 4104 | 4104 | 4104 | 2054 | 4104 | 4104 | 4104 | 4104 | 2054 | 2054 |
| single proof, 0 back | 129 B | 140 B | 140 B | 150 B | 150 B | 172 B | 129 B | 129 B | 142 B | 140 B | 150 B | 140 B | 150 B | 110 B | 120 B |
| single proof, 1 back | 151 B | 151 B | 151 B | 215 B | 215 B | 246 B | 225 B | 161 B | 206 B | 182 B | 193 B | 182 B | 193 B | 131 B | 142 B |
| single proof, 2 back | 151 B | 162 B | 162 B | 226 B | 226 B | 268 B | 278 B | 225 B | 216 B | 214 B | 225 B | 214 B | 225 B | 152 B | 163 B |
| single proof, 3 back | 279 B | 204 B | 204 B | 226 B | 226 B | 268 B | 278 B | 246 B | 216 B | 225 B | 236 B | 236 B | 257 B | 152 B | 163 B |
| single proof, 10 back | 312 B | 280 B | 280 B | 301 B | 301 B | 364 B | 406 B | 417 B | 291 B | 332 B | 353 B | 374 B | 438 B | 227 B | 248 B |
| single proof, 100 back | 366 B | 355 B | 355 B | 398 B | 398 B | 492 B | 534 B | 598 B | 387 B | 769 B | 769 B | 865 B | 961 B | 611 B | 611 B |
| single proof, 1000 back | 431 B | 431 B | 431 B | 431 B | 431 B | 545 B | 588 B | 652 B | 419 B | 854 B | 854 B | 972 B | 1.1 KB | 675 B | 675 B |
| single proof, 10000 back | 559 B | 559 B | 559 B | 538 B | 538 B | 705 B | 748 B | 812 B | 526 B | 1.1 KB | 1.1 KB | 1.2 KB | 1.4 KB | 856 B | 888 B |
| fork witness, 1 missing | 68 KB | 44 KB | 37 KB | 1.3 KB | 1.3 KB | 324 B | 324 B | 324 B | 1.2 KB | 324 B | 324 B | 324 B | 324 B | 4.2 KB | 4.2 KB |
| … missing count exposed, 1 | 0 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 0 | 0 |
| fork witness, 10 missing | 68 KB | 44 KB | 37 KB | 1.3 KB | 1.3 KB | 409 B | 452 B | 484 B | 1.2 KB | 473 B | 473 B | 516 B | 559 B | 4.1 KB | 4.1 KB |
| … missing count exposed, 10 | 7 | 6 | 6 | 5 | 5 | 10 | 10 | 10 | 5 | 10 | 10 | 10 | 10 | 4 | 4 |
| fork witness, 100 missing | 68 KB | 44 KB | 37 KB | 1.3 KB | 1.3 KB | 505 B | 548 B | 612 B | 1.2 KB | 772 B | 772 B | 868 B | 964 B | 4.0 KB | 4.0 KB |
| … missing count exposed, 100 | 75 | 53 | 53 | 31 | 31 | 100 | 100 | 100 | 31 | 100 | 100 | 100 | 100 | 21 | 21 |
| fork witness, 1000 missing | 68 KB | 44 KB | 37 KB | 1.2 KB | 1.2 KB | 537 B | 580 B | 644 B | 1.2 KB | 868 B | 868 B | 985 B | 1.1 KB | 4.0 KB | 4.0 KB |
| … missing count exposed, 1000 | 506 | 398 | 569 | 675 | 675 | 1000 | 1000 | 1000 | 675 | 1000 | 1000 | 1000 | 1000 | 665 | 665 |
| fork witness, 10000 missing | 68 KB | 43 KB | 36 KB | 1.1 KB | 1.1 KB | 649 B | 692 B | 756 B | 1.1 KB | 1.0 KB | 1.0 KB | 1.2 KB | 1.4 KB | 3.6 KB | 3.6 KB |
| … missing count exposed, 10000 | 4386 | 4278 | 3766 | 5920 | 5920 | 10000 | 10000 | 10000 | 5920 | 10000 | 10000 | 10000 | 10000 | 5912 | 5912 |

## long-lived: 2284513 commits, 1000 sessions (mean of runs)

### long-lived

| | alex, no adoption | alex, tiered τ=8 | alex, tiered τ=10 | alex, full adoption | hybrid: one log, per-peak σ | single root | single root, lag 1 | single root, lag 2 | MMR, σ per peak | single root, skew (compact, bag) | single root, skew (plain, bag) | single root, skew (compact, chained) | single root, skew (plain, chained) | skew, σ per tree (compact) | skew, σ per tree (plain) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| holder state | 429 KB | 130 KB | 73 KB | 832 B | 832 B | 235 B | 235 B | 235 B | 926 B | 235 B | 235 B | 235 B | 235 B | 941 B | 941 B |
| sequences in state | 1000.0 | 841.8 | 609.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |
| update per commit | 136 B | 136 B | 136 B | 136 B | 136 B | 88 B | 88 B | 88 B | 90 B | 88 B | 88 B | 88 B | 88 B | 90 B | 90 B |
| … without sibling hashes | 104 B | 104 B | 104 B | 104 B | 104 B | 88 B | 88 B | 88 B | 90 B | 88 B | 88 B | 88 B | 88 B | 90 B | 90 B |
| signatures per commit | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| re-salts per commit | 0.00 | 0.06 | 0.20 | 482.65 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| fragment proofs per commit, 2^4 | 22.9 B | 22.9 B | 22.9 B | 22.9 B | 22.9 B | 15.8 B | 15.5 B | 15.2 B | 22.4 B | 14.8 B | 15.8 B | 14.8 B | 15.8 B | 23.8 B | 24.8 B |
| σ per fragment, 2^4 | 2.64 | 2.64 | 2.64 | 2.63 | 2.63 | 1.00 | 1.00 | 1.00 | 2.63 | 1.00 | 1.00 | 1.00 | 1.00 | 2.63 | 2.63 |
| fragment proofs per commit, 2^8 | 2.6 B | 2.5 B | 2.5 B | 2.5 B | 2.5 B | 1.5 B | 1.5 B | 1.5 B | 2.5 B | 1.4 B | 1.5 B | 1.4 B | 1.5 B | 3.2 B | 3.3 B |
| σ per fragment, 2^8 | 4.95 | 4.71 | 4.71 | 4.58 | 4.56 | 1.00 | 1.00 | 1.00 | 4.56 | 1.00 | 1.00 | 1.00 | 1.00 | 4.56 | 4.56 |
| fragment proofs per commit, 2^12 | 0.4 B | 0.3 B | 0.3 B | 0.2 B | 0.2 B | 0.1 B | 0.1 B | 0.1 B | 0.2 B | 0.1 B | 0.1 B | 0.1 B | 0.1 B | 0.3 B | 0.3 B |
| σ per fragment, 2^12 | 15.05 | 9.09 | 8.30 | 6.67 | 6.52 | 1.00 | 1.00 | 1.00 | 6.52 | 1.00 | 1.00 | 1.00 | 1.00 | 6.53 | 6.53 |
| via fragment σ, 2^4: one commit | 244 B (max 636 B) | 244 B (max 629 B) | 244 B (max 623 B) | 245 B (max 732 B) | 245 B (max 732 B) | 318 B (max 801 B) | 336 B (max 833 B) | 353 B (max 903 B) | 235 B (max 720 B) | 356 B (max 1.2 KB) | 372 B (max 1.2 KB) | 386 B (max 1.3 KB) | 432 B (max 1.4 KB) | 274 B (max 1.2 KB) | 290 B (max 1.2 KB) |
| via fragment σ, 2^4: fork witness | 357 B (max 1.1 KB) | 357 B (max 930 B) | 357 B (max 1016 B) | 357 B (max 1.1 KB) | 357 B (max 955 B) | 382 B (max 926 B) | 405 B (max 929 B) | 427 B (max 971 B) | 236 B (max 614 B) | 359 B (max 985 B) | 360 B (max 985 B) | 390 B (max 1.0 KB) | 422 B (max 1.1 KB) | 346 B (max 923 B) | 347 B (max 926 B) |
| via fragment σ, 2^4: cut count exposed | 8 | 8 | 8 | 8 | 8 | 16 | 16 | 16 | 8 | 16 | 16 | 16 | 16 | 8 | 8 |
| via fragment σ, 2^8: one commit | 361 B (max 630 B) | 361 B (max 630 B) | 362 B (max 605 B) | 365 B (max 758 B) | 369 B (max 758 B) | 502 B (max 891 B) | 533 B (max 916 B) | 563 B (max 980 B) | 359 B (max 745 B) | 652 B (max 1.4 KB) | 668 B (max 1.4 KB) | 741 B (max 1.6 KB) | 847 B (max 1.7 KB) | 508 B (max 1.3 KB) | 524 B (max 1.3 KB) |
| via fragment σ, 2^8: fork witness | 586 B (max 2.3 KB) | 567 B (max 1.5 KB) | 564 B (max 1.5 KB) | 562 B (max 1.4 KB) | 556 B (max 1.1 KB) | 625 B (max 1.0 KB) | 656 B (max 1.1 KB) | 687 B (max 1.1 KB) | 341 B (max 747 B) | 619 B (max 1.2 KB) | 619 B (max 1.2 KB) | 709 B (max 1.3 KB) | 799 B (max 1.5 KB) | 620 B (max 1.3 KB) | 620 B (max 1.3 KB) |
| via fragment σ, 2^8: cut count exposed | 117 | 117 | 116 | 115 | 126 | 253 | 253 | 253 | 126 | 253 | 253 | 253 | 253 | 126 | 126 |
| via fragment σ, 2^12: one commit | 451 B (max 618 B) | 452 B (max 618 B) | 452 B (max 630 B) | 462 B (max 707 B) | 499 B (max 733 B) | 695 B (max 987 B) | 726 B (max 987 B) | 759 B (max 1.0 KB) | 487 B (max 720 B) | 970 B (max 1.5 KB) | 986 B (max 1.5 KB) | 1.1 KB (max 1.7 KB) | 1.3 KB (max 2.0 KB) | 763 B (max 1.2 KB) | 779 B (max 1.2 KB) |
| via fragment σ, 2^12: fork witness | 1.6 KB (max 10 KB) | 1.0 KB (max 3.3 KB) | 932 B (max 2.3 KB) | 816 B (max 1.6 KB) | 749 B (max 1.1 KB) | 879 B (max 1.2 KB) | 910 B (max 1.2 KB) | 943 B (max 1.2 KB) | 439 B (max 763 B) | 890 B (max 1.3 KB) | 890 B (max 1.3 KB) | 1.0 KB (max 1.6 KB) | 1.2 KB (max 1.9 KB) | 888 B (max 1.6 KB) | 888 B (max 1.6 KB) |
| via fragment σ, 2^12: cut count exposed | 1120 | 1112 | 1182 | 1042 | 2035 | 4076 | 4076 | 4076 | 2035 | 4076 | 4076 | 4076 | 4076 | 2035 | 2035 |
| single proof, 0 back | 146 B | 140 B | 140 B | 146 B | 146 B | 167 B | 129 B | 129 B | 137 B | 155 B | 180 B | 155 B | 180 B | 125 B | 150 B |
| single proof, 1 back | 179 B | 172 B | 153 B | 160 B | 160 B | 193 B | 174 B | 161 B | 150 B | 199 B | 212 B | 199 B | 212 B | 163 B | 176 B |
| single proof, 2 back | 192 B | 185 B | 191 B | 198 B | 198 B | 238 B | 251 B | 251 B | 189 B | 231 B | 244 B | 231 B | 244 B | 189 B | 201 B |
| single proof, 3 back | 192 B | 186 B | 217 B | 224 B | 224 B | 276 B | 289 B | 302 B | 214 B | 251 B | 270 B | 263 B | 295 B | 195 B | 214 B |
| single proof, 10 back | 256 B | 263 B | 262 B | 249 B | 249 B | 315 B | 353 B | 366 B | 240 B | 321 B | 334 B | 347 B | 385 B | 253 B | 265 B |
| single proof, 100 back | 327 B | 327 B | 333 B | 346 B | 346 B | 443 B | 481 B | 494 B | 336 B | 571 B | 596 B | 641 B | 737 B | 457 B | 483 B |
| single proof, 1000 back | 405 B | 392 B | 411 B | 431 B | 463 B | 603 B | 641 B | 654 B | 451 B | 878 B | 897 B | 993 B | 1.1 KB | 720 B | 739 B |
| single proof, 10000 back | 469 B | 469 B | 469 B | 482 B | 591 B | 782 B | 820 B | 833 B | 579 B | 1.1 KB | 1.1 KB | 1.3 KB | 1.5 KB | 925 B | 944 B |
| fork witness, 1 missing | 554 KB | 158 KB | 86 KB | 1.1 KB | 1.1 KB | 282 B | 282 B | 282 B | 1012 B | 282 B | 282 B | 282 B | 282 B | 2.7 KB | 2.7 KB |
| … missing count exposed, 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| fork witness, 10 missing | 554 KB | 158 KB | 86 KB | 1.0 KB | 1.0 KB | 356 B | 394 B | 407 B | 970 B | 388 B | 388 B | 413 B | 439 B | 2.7 KB | 2.7 KB |
| … missing count exposed, 10 | 5 | 3 | 6 | 6 | 6 | 10 | 10 | 10 | 6 | 10 | 10 | 10 | 10 | 6 | 6 |
| fork witness, 100 missing | 554 KB | 158 KB | 86 KB | 995 B | 995 B | 432 B | 471 B | 484 B | 932 B | 573 B | 573 B | 644 B | 714 B | 2.6 KB | 2.6 KB |
| … missing count exposed, 100 | 64 | 72 | 70 | 80 | 80 | 100 | 100 | 100 | 80 | 100 | 100 | 100 | 100 | 72 | 72 |
| fork witness, 1000 missing | 553 KB | 158 KB | 86 KB | 926 B | 926 B | 535 B | 573 B | 586 B | 872 B | 816 B | 816 B | 932 B | 1.0 KB | 2.5 KB | 2.5 KB |
| … missing count exposed, 1000 | 210 | 366 | 570 | 622 | 622 | 1000 | 1000 | 1000 | 622 | 1000 | 1000 | 1000 | 1000 | 615 | 615 |
| fork witness, 10000 missing | 551 KB | 157 KB | 85 KB | 842 B | 842 B | 650 B | 688 B | 701 B | 802 B | 1.0 KB | 1.0 KB | 1.2 KB | 1.3 KB | 2.2 KB | 2.2 KB |
| … missing count exposed, 10000 | 2741 | 3631 | 3273 | 4502 | 4502 | 10000 | 10000 | 10000 | 4502 | 10000 | 10000 | 10000 | 10000 | 4497 | 4497 |

## typical: 80341 commits, 40 sessions (mean of runs)

### typical

| | alex, no adoption | alex, tiered τ=8 | alex, tiered τ=10 | alex, full adoption | hybrid: one log, per-peak σ | single root | single root, lag 1 | single root, lag 2 | MMR, σ per peak | single root, skew (compact, bag) | single root, skew (plain, bag) | single root, skew (compact, chained) | single root, skew (plain, chained) | skew, σ per tree (compact) | skew, σ per tree (plain) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| holder state | 17 KB | 5.5 KB | 3.2 KB | 708 B | 708 B | 210 B | 210 B | 210 B | 786 B | 210 B | 210 B | 210 B | 210 B | 798 B | 798 B |
| sequences in state | 40.0 | 33.1 | 23.8 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |
| update per commit | 136 B | 136 B | 136 B | 136 B | 136 B | 88 B | 88 B | 88 B | 90 B | 88 B | 88 B | 88 B | 88 B | 90 B | 90 B |
| … without sibling hashes | 104 B | 104 B | 104 B | 104 B | 104 B | 88 B | 88 B | 88 B | 90 B | 88 B | 88 B | 88 B | 88 B | 90 B | 90 B |
| signatures per commit | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| re-salts per commit | 0.00 | 0.07 | 0.26 | 19.01 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| fragment proofs per commit, 2^4 | 22.9 B | 22.9 B | 22.9 B | 22.9 B | 22.9 B | 15.8 B | 15.4 B | 15.1 B | 22.3 B | 14.8 B | 15.8 B | 14.8 B | 15.8 B | 23.8 B | 24.8 B |
| σ per fragment, 2^4 | 2.64 | 2.63 | 2.63 | 2.63 | 2.63 | 1.00 | 1.00 | 1.00 | 2.63 | 1.00 | 1.00 | 1.00 | 1.00 | 2.63 | 2.63 |
| fragment proofs per commit, 2^8 | 2.7 B | 2.5 B | 2.5 B | 2.5 B | 2.5 B | 1.5 B | 1.5 B | 1.5 B | 2.5 B | 1.4 B | 1.5 B | 1.4 B | 1.5 B | 3.2 B | 3.3 B |
| σ per fragment, 2^8 | 5.09 | 4.75 | 4.74 | 4.61 | 4.60 | 1.00 | 1.00 | 1.00 | 4.60 | 1.00 | 1.00 | 1.00 | 1.00 | 4.60 | 4.60 |
| fragment proofs per commit, 2^12 | 0.5 B | 0.3 B | 0.3 B | 0.2 B | 0.2 B | 0.1 B | 0.1 B | 0.1 B | 0.2 B | 0.1 B | 0.1 B | 0.1 B | 0.1 B | 0.3 B | 0.3 B |
| σ per fragment, 2^12 | 17.34 | 9.44 | 8.29 | 6.71 | 6.46 | 1.00 | 1.00 | 1.00 | 6.46 | 1.00 | 1.00 | 1.00 | 1.00 | 6.48 | 6.48 |
| via fragment σ, 2^4: one commit | 244 B (max 526 B) | 244 B (max 528 B) | 244 B (max 533 B) | 244 B (max 579 B) | 245 B (max 579 B) | 317 B (max 663 B) | 335 B (max 697 B) | 352 B (max 726 B) | 235 B (max 568 B) | 356 B (max 947 B) | 372 B (max 958 B) | 386 B (max 1003 B) | 432 B (max 1.1 KB) | 273 B (max 848 B) | 289 B (max 861 B) |
| via fragment σ, 2^4: fork witness | 357 B (max 872 B) | 356 B (max 817 B) | 356 B (max 826 B) | 357 B (max 827 B) | 357 B (max 814 B) | 381 B (max 723 B) | 405 B (max 758 B) | 426 B (max 781 B) | 236 B (max 529 B) | 352 B (max 788 B) | 352 B (max 788 B) | 383 B (max 852 B) | 415 B (max 942 B) | 346 B (max 805 B) | 347 B (max 808 B) |
| via fragment σ, 2^4: cut count exposed | 8 | 8 | 8 | 8 | 8 | 16 | 16 | 16 | 8 | 16 | 16 | 16 | 16 | 8 | 8 |
| via fragment σ, 2^8: one commit | 357 B (max 524 B) | 359 B (max 532 B) | 358 B (max 527 B) | 363 B (max 586 B) | 370 B (max 588 B) | 502 B (max 747 B) | 533 B (max 772 B) | 562 B (max 817 B) | 359 B (max 576 B) | 653 B (max 1.1 KB) | 669 B (max 1.1 KB) | 743 B (max 1.2 KB) | 849 B (max 1.4 KB) | 509 B (max 963 B) | 526 B (max 969 B) |
| via fragment σ, 2^8: fork witness | 603 B (max 1.6 KB) | 569 B (max 1.1 KB) | 569 B (max 1.1 KB) | 563 B (max 1.1 KB) | 552 B (max 929 B) | 619 B (max 873 B) | 649 B (max 903 B) | 679 B (max 925 B) | 339 B (max 624 B) | 596 B (max 937 B) | 596 B (max 937 B) | 686 B (max 1.1 KB) | 776 B (max 1.2 KB) | 609 B (max 1.0 KB) | 609 B (max 1.0 KB) |
| via fragment σ, 2^8: cut count exposed | 114 | 115 | 114 | 110 | 121 | 244 | 244 | 244 | 121 | 244 | 244 | 244 | 244 | 121 | 121 |
| via fragment σ, 2^12: one commit | 436 B (max 534 B) | 440 B (max 532 B) | 440 B (max 530 B) | 449 B (max 553 B) | 490 B (max 580 B) | 673 B (max 801 B) | 706 B (max 831 B) | 740 B (max 871 B) | 478 B (max 568 B) | 932 B (max 1.1 KB) | 950 B (max 1.1 KB) | 1.1 KB (max 1.3 KB) | 1.2 KB (max 1.5 KB) | 737 B (max 942 B) | 755 B (max 953 B) |
| via fragment σ, 2^12: fork witness | 1.8 KB (max 4.4 KB) | 1.1 KB (max 1.9 KB) | 995 B (max 1.6 KB) | 815 B (max 1.2 KB) | 709 B (max 903 B) | 832 B (max 997 B) | 864 B (max 1.0 KB) | 898 B (max 1.0 KB) | 429 B (max 557 B) | 844 B (max 1.0 KB) | 844 B (max 1.0 KB) | 995 B (max 1.2 KB) | 1.1 KB (max 1.4 KB) | 837 B (max 1.1 KB) | 837 B (max 1.1 KB) |
| via fragment σ, 2^12: cut count exposed | 974 | 974 | 978 | 920 | 1938 | 3852 | 3852 | 3852 | 1938 | 3852 | 3852 | 3852 | 3852 | 1936 | 1936 |
| single proof, 0 back | 141 B | 135 B | 135 B | 135 B | 135 B | 156 B | 129 B | 129 B | 126 B | 148 B | 167 B | 148 B | 167 B | 118 B | 137 B |
| single proof, 1 back | 166 B | 163 B | 169 B | 174 B | 174 B | 211 B | 199 B | 161 B | 165 B | 195 B | 209 B | 195 B | 209 B | 152 B | 166 B |
| single proof, 2 back | 171 B | 187 B | 192 B | 200 B | 200 B | 247 B | 257 B | 235 B | 190 B | 235 B | 252 B | 235 B | 252 B | 184 B | 201 B |
| single proof, 3 back | 201 B | 211 B | 218 B | 216 B | 216 B | 271 B | 281 B | 283 B | 206 B | 262 B | 281 B | 271 B | 300 B | 201 B | 221 B |
| single proof, 10 back | 250 B | 246 B | 253 B | 250 B | 250 B | 323 B | 345 B | 374 B | 240 B | 343 B | 361 B | 375 B | 425 B | 261 B | 278 B |
| single proof, 100 back | 338 B | 340 B | 340 B | 348 B | 354 B | 476 B | 503 B | 542 B | 344 B | 622 B | 635 B | 703 B | 798 B | 489 B | 502 B |
| single proof, 1000 back | 408 B | 410 B | 416 B | 421 B | 455 B | 620 B | 647 B | 686 B | 443 B | 796 B | 815 B | 927 B | 1.1 KB | 614 B | 633 B |
| single proof, 10000 back | 480 B | 482 B | 484 B | 497 B | 553 B | 772 B | 799 B | 838 B | 541 B | 1.1 KB | 1.1 KB | 1.3 KB | 1.5 KB | 870 B | 886 B |
| fork witness, 1 missing | 23 KB | 6.7 KB | 3.8 KB | 901 B | 901 B | 251 B | 251 B | 251 B | 836 B | 251 B | 251 B | 251 B | 251 B | 1.9 KB | 1.9 KB |
| … missing count exposed, 1 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 1 | 0 | 1 | 1 | 1 | 1 | 1 | 1 |
| fork witness, 10 missing | 22 KB | 6.6 KB | 3.7 KB | 831 B | 831 B | 321 B | 345 B | 376 B | 774 B | 360 B | 360 B | 392 B | 424 B | 1.8 KB | 1.8 KB |
| … missing count exposed, 10 | 4 | 4 | 5 | 5 | 5 | 10 | 10 | 10 | 5 | 10 | 10 | 10 | 10 | 5 | 5 |
| fork witness, 100 missing | 22 KB | 6.5 KB | 3.7 KB | 754 B | 754 B | 436 B | 463 B | 501 B | 709 B | 610 B | 610 B | 692 B | 773 B | 1.7 KB | 1.7 KB |
| … missing count exposed, 100 | 54 | 46 | 55 | 47 | 47 | 100 | 100 | 100 | 47 | 100 | 100 | 100 | 100 | 58 | 58 |
| fork witness, 1000 missing | 22 KB | 6.3 KB | 3.5 KB | 679 B | 679 B | 533 B | 560 B | 598 B | 644 B | 747 B | 747 B | 878 B | 1009 B | 1.5 KB | 1.5 KB |
| … missing count exposed, 1000 | 310 | 486 | 525 | 582 | 582 | 1000 | 1000 | 1000 | 582 | 1000 | 1000 | 1000 | 1000 | 578 | 578 |
| fork witness, 10000 missing | 19 KB | 5.4 KB | 3.1 KB | 575 B | 575 B | 646 B | 673 B | 712 B | 555 B | 974 B | 974 B | 1.1 KB | 1.3 KB | 1.2 KB | 1.2 KB |
| … missing count exposed, 10000 | 1641 | 1800 | 2466 | 4616 | 4616 | 10000 | 10000 | 10000 | 4616 | 10000 | 10000 | 10000 | 10000 | 4614 | 4614 |
