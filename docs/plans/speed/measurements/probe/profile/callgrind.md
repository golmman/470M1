# Callgrind (exact Ir) — probe-lt, --seconds 600 --memory 192 --json, cpu 2-7

Diagnostic only: trees differ under valgrind (known gotcha). Node counts below compare the callgrind run vs the plain --seconds 10 run.

## db6a741c723f — 16,439,369,530 Ir total, 610,731 nodes (plain run: 610,730 nodes, +1)

| # | function | Ir | Ir/node | share % |
|---|---|---|---|---|
| 1 | `guide | change_rows` | 1,269,742,862 | 2079.1 | 7.72 |
| 2 | `guide | {closure#0}` | 1,100,214,976 | 1801.5 | 6.69 |
| 3 | `search | Dfpn::evaluate` | 805,776,872 | 1319.4 | 4.90 |
| 4 | `rules | <am::board::Board>::child_effect_with_occupancy` | 550,290,600 | 901.0 | 3.35 |
| 5 | `search | children<..>` | 477,417,230 | 781.7 | 2.90 |
| 6 | `rules | quiet` | 448,390,375 | 734.2 | 2.73 |
| 7 | `rules | bitand` | 393,891,978 | 645.0 | 2.40 |
| 8 | `guide | list` | 362,553,288 | 593.6 | 2.21 |
| 9 | `rules | type_of` | 338,160,567 | 553.7 | 2.06 |
| 10 | `search | combine<..>>` | 332,101,858 | 543.8 | 2.02 |
| 11 | `rules | bishop_attacks` | 323,518,063 | 529.7 | 1.97 |
| 12 | `rules | <a::moves::Mover>::exposes` | 306,203,471 | 501.4 | 1.86 |
| 13 | `rules | rook_attacks` | 273,718,656 | 448.2 | 1.67 |
| 14 | `rules | move_type` | 265,004,141 | 433.9 | 1.61 |
| 15 | `rules | lsb` | 234,662,698 | 384.2 | 1.43 |
| 16 | `rules | <a::moves::Mover>::gives_check` | 224,684,296 | 367.9 | 1.37 |
| 17 | `rules | push` | 222,224,526 | 363.9 | 1.35 |
| 18 | `rules | <a::moves::Mover>::legal` | 217,379,721 | 355.9 | 1.32 |
| 19 | `rules | from_sq` | 212,564,162 | 348.0 | 1.29 |
| 20 | `guide | <a::guide::nnue::stacks::Network>::follow` | 207,602,401 | 339.9 | 1.26 |
| 21 | `rules | to_sq` | 195,136,216 | 319.5 | 1.19 |
| 22 | `guide | products` | 191,565,824 | 313.7 | 1.17 |
| 23 | `search | features` | 186,565,675 | 305.5 | 1.13 |
| 24 | `rules | king_attacks` | 180,700,934 | 295.9 | 1.10 |
| 25 | `rules | <a::moves::Mover>::plain` | 180,275,854 | 295.2 | 1.10 |
| 26 | `guide | dot` | 179,975,728 | 294.7 | 1.09 |
| 27 | `rules | pawn_attacks` | 173,228,081 | 283.6 | 1.05 |
| 28 | `rules | next` | 170,218,590 | 278.7 | 1.04 |
| 29 | `rules | bitor` | 161,225,197 | 264.0 | 0.98 |
| 30 | `rules | am::board::castling_rights_after` | 155,566,897 | 254.7 | 0.95 |
| 31 | `rules | child_key_from_parts` | 143,899,445 | 235.6 | 0.88 |
| 32 | `search | Dfpn::mid` | 140,561,479 | 230.2 | 0.86 |
| 33 | `table | deref<core::sync::atomic::Atomic<u64>>` | 121,014,324 | 198.1 | 0.74 |
| 34 | `search | Dfpn::replay_threat` | 119,970,017 | 196.4 | 0.73 |
| 35 | `rules | square_bb` | 117,074,515 | 191.7 | 0.71 |
| 36 | `rules | from_u8` | 115,077,831 | 188.4 | 0.70 |
| 37 | `rules | castling_rights_after` | 114,728,750 | 187.9 | 0.70 |
| 38 | `rules | effect_with_occupancy` | 107,980,405 | 176.8 | 0.66 |
| 39 | `rules | contains` | 103,053,510 | 168.7 | 0.63 |
| 40 | `rules | legal_in<am::position::LegalNode>` | 102,143,751 | 167.2 | 0.62 |

## dfc0cc9f9cf8 — 51,726,697,926 Ir total, 1,753,940 nodes (plain run: 1,840,242 nodes, -86302)

| # | function | Ir | Ir/node | share % |
|---|---|---|---|---|
| 1 | `guide | change_rows` | 3,763,681,313 | 2145.8 | 7.28 |
| 2 | `guide | {closure#0}` | 3,680,370,104 | 2098.3 | 7.12 |
| 3 | `search | Dfpn::evaluate` | 2,713,194,193 | 1546.9 | 5.25 |
| 4 | `rules | <am::board::Board>::child_effect_with_occupancy` | 1,856,117,432 | 1058.3 | 3.59 |
| 5 | `search | children<..>` | 1,604,820,951 | 915.0 | 3.10 |
| 6 | `rules | quiet` | 1,270,251,192 | 724.2 | 2.46 |
| 7 | `rules | bitand` | 1,244,147,944 | 709.3 | 2.41 |
| 8 | `guide | list` | 1,176,687,708 | 670.9 | 2.27 |
| 9 | `search | combine<..>>` | 1,119,045,296 | 638.0 | 2.16 |
| 10 | `rules | bishop_attacks` | 1,089,594,298 | 621.2 | 2.11 |
| 11 | `rules | type_of` | 1,045,837,308 | 596.3 | 2.02 |
| 12 | `rules | <a::moves::Mover>::exposes` | 1,015,891,281 | 579.2 | 1.96 |
| 13 | `rules | rook_attacks` | 1,014,268,159 | 578.3 | 1.96 |
| 14 | `rules | move_type` | 860,003,075 | 490.3 | 1.66 |
| 15 | `rules | <a::moves::Mover>::gives_check` | 760,166,480 | 433.4 | 1.47 |
| 16 | `rules | from_sq` | 668,882,402 | 381.4 | 1.29 |
| 17 | `guide | <a::guide::nnue::stacks::Network>::follow` | 658,361,827 | 375.4 | 1.27 |
| 18 | `rules | lsb` | 637,137,514 | 363.3 | 1.23 |
| 19 | `search | features` | 625,373,573 | 356.6 | 1.21 |
| 20 | `guide | products` | 621,737,984 | 354.5 | 1.20 |
| 21 | `rules | <a::moves::Mover>::legal` | 602,557,078 | 343.5 | 1.16 |
| 22 | `rules | bitor` | 595,873,543 | 339.7 | 1.15 |
| 23 | `guide | dot` | 595,465,398 | 339.5 | 1.15 |
| 24 | `rules | king_attacks` | 591,237,902 | 337.1 | 1.14 |
| 25 | `rules | to_sq` | 586,253,311 | 334.2 | 1.13 |
| 26 | `rules | am::board::castling_rights_after` | 582,244,281 | 332.0 | 1.13 |
| 27 | `rules | push` | 581,756,054 | 331.7 | 1.12 |
| 28 | `rules | pawn_attacks` | 556,095,486 | 317.1 | 1.08 |
| 29 | `rules | <a::moves::Mover>::plain` | 549,191,935 | 313.1 | 1.06 |
| 30 | `rules | next` | 528,941,496 | 301.6 | 1.02 |
| 31 | `search | Dfpn::mid` | 464,131,601 | 264.6 | 0.90 |
| 32 | `rules | child_key_from_parts` | 451,969,964 | 257.7 | 0.87 |
| 33 | `table | deref<core::sync::atomic::Atomic<u64>>` | 399,916,662 | 228.0 | 0.77 |
| 34 | `search | Dfpn::replay_threat` | 361,308,521 | 206.0 | 0.70 |
| 35 | `rules | effect_with_occupancy` | 360,653,674 | 205.6 | 0.70 |
| 36 | `rules | castling_rights_after` | 351,974,738 | 200.7 | 0.68 |
| 37 | `rules | from_u8` | 349,790,239 | 199.4 | 0.68 |
| 38 | `rules | {closure#0}` | 339,024,439 | 193.3 | 0.66 |
| 39 | `rules | square_bb` | 334,805,770 | 190.9 | 0.65 |
| 40 | `rules | contains` | 330,518,295 | 188.4 | 0.64 |

