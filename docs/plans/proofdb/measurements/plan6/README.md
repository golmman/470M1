# Plan 6 measurements — B6: warm and cold readings

Execution session, 2026-12-16, host `2dfe37a03b4b` ([`env.json`](env.json)): aarch64, 8 CPUs (CPU 4 pinned), 16384 B pages, rustc 1.100.1 (20ddd0171 2026-11-25), cargo 1.100.1 (3acc79c0c 2026-11-05). Preflight tree was clean at `d9752d6`; `make test`, `make doc` and `make oracle` were green. No ledger row, scoreboard change, factor or geomean is booked.

## Scope and build

Only `bench/proofdb.py`, `bench/test_tools.py`, `bench/README.md`, docs and this directory changed. No `src/**`, `crates/**`, format, checker, rules, search-default, ledger, dependency or `Cargo.lock` change; no copied code or provenance row.

| Artifact | Value | Evidence |
| --- | --- | --- |
| Plain bundled release | `fdec2a30…1c866b3`, 74255352 bytes, no PGO, 0 warnings | [`build.json`](build.json) |
| Data digests | network `3d76258c…`, model `51be8f47…` | [`build.json`](build.json) |
| Oracle | provari `v0.5.0` `19816d03…` at `/tmp/470M1-oracle` | [`build.json`](build.json) |
| Evidence binary | `fdec2a30…` (the plain bundled release above) | `cold/results.json`, `warm/results.json`, `fresh-db.json`, `identity.json` |

The driver is [`bench/proofdb.py`](../../../../../bench/proofdb.py) with stub tests in [`bench/test_tools.py`](../../../../../bench/test_tools.py): `cold`, `prefill` and `warm`, one process at a time, one-thread runs pinned to CPU 4, defaults unpinned on all available CPUs, effective `config.threads` recorded and mismatch refused, both checkers on every found proof, no factor/geomean fields.

## Tool checks

`python3 -m unittest discover -s bench -p 'test_*.py'`: 86 tests pass, including `ProofdbTests`: both configurations and argv, one-thread CPU 4 pinning, thread mismatch refusal, checker disagreement veto, frame-union source order, and rejected non-header concatenation input; results recursively contain no factor/geomean key.

### Cold — defaults (all available CPUs, unpinned)

Cap 10 s, memory 192 MB, seed 0, fresh empty `--db` per cell; defaults has `config.threads = 8`, one-thread 1. Coverage 20/20; every found proof accepted by both checkers.

| Cell | Found | Mate | Wall [s] | Nodes | `child_evals` | Expansions | Added | Used | Root hits | DB bytes | Check |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `1051b3d28a27` | True | 35 | 2.283 | 3894601 | 54592449 | 2910648 | 511161 | 0 | 0 | 10224732 | valid / valid |
| `18985b7b1ff9` | True | 23 | 0.608 | 1023143 | 11826089 | 800767 | 103104 | 0 | 0 | 2062404 | valid / valid |
| `1afa6ba696a7` | True | 35 | 1.242 | 2076467 | 26167318 | 1303565 | 479734 | 0 | 0 | 9596108 | valid / valid |
| `1eb80b92f92c` | True | 14 | 0.032 | 15908 | 194012 | 9503 | 2875 | 0 | 0 | 57524 | valid / valid |
| `3f93a07c874f` | True | 18 | 0.179 | 216669 | 2666470 | 133242 | 47515 | 0 | 0 | 950456 | valid / valid |
| `4445f150cfad` | True | 14 | 0.041 | 20529 | 209431 | 11595 | 3713 | 0 | 0 | 74284 | valid / valid |
| `4610032faa96` | True | 15 | 0.112 | 123693 | 1319278 | 67267 | 32020 | 0 | 0 | 640508 | valid / valid |
| `61e7a0c5244b` | True | 25 | 0.551 | 830969 | 10280702 | 527407 | 147068 | 0 | 0 | 2941804 | valid / valid |
| `69b38a99ef0a` | True | 16 | 0.247 | 293473 | 3913813 | 187382 | 58312 | 0 | 0 | 1166432 | valid / valid |
| `889610a7f3d7` | True | 24 | 1.150 | 1677355 | 19374077 | 997658 | 336429 | 0 | 0 | 6729588 | valid / valid |
| `8ac94bdaadd9` | True | 31 | 1.898 | 2966023 | 39118177 | 1860456 | 664923 | 0 | 0 | 13300428 | valid / valid |
| `9a8566095b1f` | True | 11 | 0.037 | 9300 | 124614 | 5673 | 1538 | 0 | 0 | 30784 | valid / valid |
| `ae8763570b09` | True | 7 | 0.012 | 2589 | 33208 | 1821 | 350 | 0 | 0 | 7024 | valid / valid |
| `b9a7ed7eb368` | True | 30 | 1.334 | 2091343 | 24139451 | 1425040 | 391551 | 0 | 0 | 7832184 | valid / valid |
| `c2bf494a61e0` | True | 40 | 2.556 | 4007287 | 52362490 | 2514514 | 883768 | 0 | 0 | 17677964 | valid / valid |
| `c5809c3fdba1` | True | 13 | 0.065 | 60041 | 1006263 | 48410 | 4807 | 0 | 0 | 96176 | valid / valid |
| `db6a741c723f` | True | 20 | 0.516 | 640233 | 8029823 | 390478 | 163167 | 0 | 0 | 3263832 | valid / valid |
| `dd3f89766a40` | True | 23 | 0.964 | 1371442 | 15861572 | 816175 | 260206 | 0 | 0 | 5204900 | valid / valid |
| `dfc0cc9f9cf8` | True | 30 | 1.218 | 2221152 | 31856593 | 1529696 | 254604 | 0 | 0 | 5092848 | valid / valid |
| `e026f93c8241` | True | 7 | 0.009 | 419 | 5564 | 269 | 44 | 0 | 0 | 904 | valid / valid |

All 20 databases exist and pass `db verify` (ignored_tail 0): True. Every cold run has `root_hits = 0`, `entries_used = 0`, `ignored_tail_bytes = 0`; every found run has `entries_added > 0`. The two one-thread unproved cells are recorded coverage, never dropped or retried at a new cap.

### Cold — one thread (`--threads 1`, CPU 4)

Cap 10 s, memory 192 MB, seed 0, fresh empty `--db` per cell; defaults has `config.threads = 1`, one-thread 1. Coverage 18/20; every found proof accepted by both checkers.

| Cell | Found | Mate | Wall [s] | Nodes | `child_evals` | Expansions | Added | Used | Root hits | DB bytes | Check |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `1051b3d28a27` | True | 35 | 7.932 | 2584018 | 36038814 | 1959339 | 329756 | 0 | 0 | 6596212 | valid / valid |
| `18985b7b1ff9` | True | 26 | 3.166 | 1159378 | 12996735 | 919637 | 108504 | 0 | 0 | 2170464 | valid / valid |
| `1afa6ba696a7` | True | 35 | 6.907 | 2150149 | 26228053 | 1411188 | 469447 | 0 | 0 | 9390344 | valid / valid |
| `1eb80b92f92c` | True | 23 | 0.045 | 8255 | 92469 | 5052 | 1923 | 0 | 0 | 38484 | valid / valid |
| `3f93a07c874f` | True | 18 | 0.644 | 184344 | 2223382 | 112430 | 45872 | 0 | 0 | 917596 | valid / valid |
| `4445f150cfad` | True | 14 | 0.056 | 11631 | 128079 | 7177 | 2705 | 0 | 0 | 54124 | valid / valid |
| `4610032faa96` | True | 15 | 0.268 | 67184 | 710414 | 36527 | 21836 | 0 | 0 | 436804 | valid / valid |
| `61e7a0c5244b` | True | 26 | 2.148 | 657708 | 8015237 | 411975 | 130924 | 0 | 0 | 2618876 | valid / valid |
| `69b38a99ef0a` | True | 16 | 0.948 | 267947 | 3512593 | 170887 | 55545 | 0 | 0 | 1111080 | valid / valid |
| `889610a7f3d7` | True | 27 | 4.421 | 1301782 | 14546387 | 784543 | 279031 | 0 | 0 | 5581460 | valid / valid |
| `8ac94bdaadd9` | False | — | 10.060 | 3089408 | 41488544 | 1936818 | 698929 | 0 | 0 | 13980656 | — |
| `9a8566095b1f` | True | 11 | 0.036 | 4670 | 64889 | 2819 | 1182 | 0 | 0 | 23664 | valid / valid |
| `ae8763570b09` | True | 7 | 0.016 | 1282 | 18506 | 987 | 230 | 0 | 0 | 4624 | valid / valid |
| `b9a7ed7eb368` | True | 28 | 6.024 | 1889924 | 21503145 | 1287858 | 374555 | 0 | 0 | 7492216 | valid / valid |
| `c2bf494a61e0` | False | — | 10.057 | 3016704 | 40648854 | 1794219 | 759040 | 0 | 0 | 15183044 | — |
| `c5809c3fdba1` | True | 13 | 0.124 | 34030 | 549141 | 27802 | 2692 | 0 | 0 | 53876 | valid / valid |
| `db6a741c723f` | True | 20 | 1.949 | 537086 | 6672482 | 324986 | 146646 | 0 | 0 | 2933364 | valid / valid |
| `dd3f89766a40` | True | 24 | 3.741 | 1086448 | 12635948 | 648111 | 226368 | 0 | 0 | 4528044 | valid / valid |
| `dfc0cc9f9cf8` | True | 31 | 3.676 | 1241427 | 18031017 | 864218 | 145773 | 0 | 0 | 2915940 | valid / valid |
| `e026f93c8241` | True | 7 | 0.011 | 170 | 2988 | 112 | 40 | 0 | 0 | 824 | valid / valid |

All 20 databases exist and pass `db verify` (ignored_tail 0): True. Every cold run has `root_hits = 0`, `entries_used = 0`, `ignored_tail_bytes = 0`; every found run has `entries_added > 0`. The two one-thread unproved cells are recorded coverage, never dropped or retried at a new cap.

## Prefill

Verified all 20 one-thread cold databases; concatenated their frames in sorted cell order behind one 12-byte header into scratch `goal-strong-20.proofdb`; verified the union; compacted twice.

| Item | Value |
| --- | ---: |
| Sources | 20 |
| Source entries sum | 3800998 |
| Source records sum | 3800998 |
| Union live entries | 3085165 |
| Union records | 3800998 |
| First compact: entries / dropped | 3085165 / 715833 |
| First compact: bytes before → after | 76031468 → 61703348 |
| Second compact: entries / dropped | 3085165 / 0 |
| Second compact: bytes | 61703348 |
| Base sha256 (before → after both compacts) | `08f7ad2ab089…` → `08f7ad2ab089…` |
| Second compact byte-identical | True |

Counts add up: union records equal the source record sum; compaction keeps the union live entry count, drops only dead records, and the second compact is byte-identical (`prefill.json`). The base sha256 stayed unchanged before and after all warm runs (`08f7ad2ab089…`, `base.unchanged = True`).

## Warm

Every warm run copied the compacted prefill to a fresh path under scratch before prove; no run fed another. Wall includes the snapshot load of 3,085,165 entries.

### Warm held-out 5 (`best-v1` held-out, search) — defaults

5/5 found; every found proof accepted by both checkers.

| Cell | Found | Mate | Wall [s] | Nodes | Root lookups/hits | Inner lookups/hits | Added | Used | DB unchanged | Check |
| --- | --- | ---: | ---: | ---: | --- | --- | ---: | ---: | --- | --- |
| `285455b84001` | True | 15 | 1.400 | 1889 | 1/0 | 9264/2149 | 364 | 724 | False | valid / valid |
| `61e7a0c5244b` | True | 26 | 1.511 | 0 | 1/1 | 5221/5221 | 0 | 5176 | True | valid / valid |
| `9a8566095b1f` | True | 11 | 1.364 | 0 | 1/1 | 100/100 | 0 | 90 | True | valid / valid |
| `c2bf494a61e0` | True | 36 | 2.882 | 1150824 | 1/0 | 6157204/618497 | 63025 | 115596 | False | valid / valid |
| `db6a741c723f` | True | 20 | 1.508 | 0 | 1/1 | 5380/5380 | 0 | 5311 | True | valid / valid |

### Warm held-out 5 (`best-v1` held-out, search) — one thread

5/5 found; every found proof accepted by both checkers.

| Cell | Found | Mate | Wall [s] | Nodes | Root lookups/hits | Inner lookups/hits | Added | Used | DB unchanged | Check |
| --- | --- | ---: | ---: | ---: | --- | --- | ---: | ---: | --- | --- |
| `285455b84001` | True | 15 | 1.371 | 646 | 1/0 | 2512/956 | 307 | 678 | False | valid / valid |
| `61e7a0c5244b` | True | 26 | 1.451 | 0 | 1/1 | 5214/5214 | 0 | 5176 | True | valid / valid |
| `9a8566095b1f` | True | 11 | 1.332 | 0 | 1/1 | 93/93 | 0 | 90 | True | valid / valid |
| `c2bf494a61e0` | True | 38 | 5.361 | 872620 | 1/0 | 3008067/442033 | 53085 | 113324 | False | valid / valid |
| `db6a741c723f` | True | 20 | 1.494 | 0 | 1/1 | 5373/5373 | 0 | 5311 | True | valid / valid |

### Warm root-hit pass (`goal-v1` strong 20) — defaults

20/20 found; every found proof accepted by both checkers.

| Cell | Found | Mate | Wall [s] | Nodes | Root lookups/hits | Inner lookups/hits | Added | Used | DB unchanged | Check |
| --- | --- | ---: | ---: | ---: | --- | --- | ---: | ---: | --- | --- |
| `1051b3d28a27` | True | 35 | 1.670 | 0 | 1/1 | 20961/20961 | 0 | 19269 | True | valid / valid |
| `18985b7b1ff9` | True | 26 | 1.488 | 0 | 1/1 | 9845/9845 | 0 | 9177 | True | valid / valid |
| `1afa6ba696a7` | True | 35 | 1.615 | 0 | 1/1 | 10527/10527 | 0 | 10308 | True | valid / valid |
| `1eb80b92f92c` | True | 23 | 1.370 | 0 | 1/1 | 184/184 | 0 | 171 | True | valid / valid |
| `3f93a07c874f` | True | 18 | 1.395 | 0 | 1/1 | 2128/2128 | 0 | 2094 | True | valid / valid |
| `4445f150cfad` | True | 14 | 1.359 | 0 | 1/1 | 277/277 | 0 | 265 | True | valid / valid |
| `4610032faa96` | True | 15 | 1.367 | 0 | 1/1 | 1144/1144 | 0 | 1133 | True | valid / valid |
| `61e7a0c5244b` | True | 26 | 1.486 | 0 | 1/1 | 5221/5221 | 0 | 5176 | True | valid / valid |
| `69b38a99ef0a` | True | 16 | 1.411 | 0 | 1/1 | 2532/2532 | 0 | 2508 | True | valid / valid |
| `889610a7f3d7` | True | 25 | 1.654 | 0 | 1/1 | 10365/10365 | 0 | 10192 | True | valid / valid |
| `8ac94bdaadd9` | True | 38 | 2.628 | 994375 | 1/0 | 5286240/509354 | 51071 | 88743 | False | valid / valid |
| `9a8566095b1f` | True | 11 | 1.363 | 0 | 1/1 | 100/100 | 0 | 90 | True | valid / valid |
| `ae8763570b09` | True | 7 | 1.335 | 0 | 1/1 | 19/19 | 0 | 10 | True | valid / valid |
| `b9a7ed7eb368` | True | 28 | 1.653 | 0 | 1/1 | 14888/14888 | 0 | 14578 | True | valid / valid |
| `c2bf494a61e0` | True | 38 | 2.766 | 1042980 | 1/0 | 5584266/546988 | 54996 | 98237 | False | valid / valid |
| `c5809c3fdba1` | True | 13 | 1.367 | 0 | 1/1 | 321/321 | 0 | 310 | True | valid / valid |
| `db6a741c723f` | True | 20 | 1.500 | 0 | 1/1 | 5380/5380 | 0 | 5311 | True | valid / valid |
| `dd3f89766a40` | True | 24 | 1.645 | 0 | 1/1 | 8903/8903 | 0 | 8782 | True | valid / valid |
| `dfc0cc9f9cf8` | True | 31 | 1.448 | 0 | 1/1 | 5323/5323 | 0 | 4967 | True | valid / valid |
| `e026f93c8241` | True | 7 | 1.379 | 0 | 1/1 | 15/15 | 0 | 6 | True | valid / valid |

### Warm root-hit pass (`goal-v1` strong 20) — one thread

20/20 found; every found proof accepted by both checkers.

| Cell | Found | Mate | Wall [s] | Nodes | Root lookups/hits | Inner lookups/hits | Added | Used | DB unchanged | Check |
| --- | --- | ---: | ---: | ---: | --- | --- | ---: | ---: | --- | --- |
| `1051b3d28a27` | True | 35 | 1.637 | 0 | 1/1 | 20954/20954 | 0 | 19269 | True | valid / valid |
| `18985b7b1ff9` | True | 26 | 1.477 | 0 | 1/1 | 9838/9838 | 0 | 9177 | True | valid / valid |
| `1afa6ba696a7` | True | 35 | 1.574 | 0 | 1/1 | 10520/10520 | 0 | 10308 | True | valid / valid |
| `1eb80b92f92c` | True | 23 | 1.346 | 0 | 1/1 | 177/177 | 0 | 171 | True | valid / valid |
| `3f93a07c874f` | True | 18 | 1.392 | 0 | 1/1 | 2121/2121 | 0 | 2094 | True | valid / valid |
| `4445f150cfad` | True | 14 | 1.337 | 0 | 1/1 | 270/270 | 0 | 265 | True | valid / valid |
| `4610032faa96` | True | 15 | 1.378 | 0 | 1/1 | 1137/1137 | 0 | 1133 | True | valid / valid |
| `61e7a0c5244b` | True | 26 | 1.461 | 0 | 1/1 | 5214/5214 | 0 | 5176 | True | valid / valid |
| `69b38a99ef0a` | True | 16 | 1.424 | 0 | 1/1 | 2525/2525 | 0 | 2508 | True | valid / valid |
| `889610a7f3d7` | True | 25 | 1.629 | 0 | 1/1 | 10358/10358 | 0 | 10192 | True | valid / valid |
| `8ac94bdaadd9` | True | 47 | 4.842 | 775115 | 1/0 | 2594755/332991 | 45061 | 87609 | False | valid / valid |
| `9a8566095b1f` | True | 11 | 1.361 | 0 | 1/1 | 93/93 | 0 | 90 | True | valid / valid |
| `ae8763570b09` | True | 7 | 1.349 | 0 | 1/1 | 12/12 | 0 | 10 | True | valid / valid |
| `b9a7ed7eb368` | True | 28 | 1.629 | 0 | 1/1 | 14881/14881 | 0 | 14578 | True | valid / valid |
| `c2bf494a61e0` | True | 38 | 5.347 | 872620 | 1/0 | 3008067/442033 | 53085 | 113324 | False | valid / valid |
| `c5809c3fdba1` | True | 13 | 1.344 | 0 | 1/1 | 314/314 | 0 | 310 | True | valid / valid |
| `db6a741c723f` | True | 20 | 1.478 | 0 | 1/1 | 5373/5373 | 0 | 5311 | True | valid / valid |
| `dd3f89766a40` | True | 24 | 1.602 | 0 | 1/1 | 8896/8896 | 0 | 8782 | True | valid / valid |
| `dfc0cc9f9cf8` | True | 31 | 1.404 | 0 | 1/1 | 5316/5316 | 0 | 4967 | True | valid / valid |
| `e026f93c8241` | True | 7 | 1.340 | 0 | 1/1 | 8/8 | 0 | 6 | True | valid / valid |

Root-hit result: 18/20 at each configuration, not the pre-registered 20/20. The two cold one-thread unproved cells (`8ac94bdaadd9`, `c2bf494a61e0`) have no stored root fact, so their warm root-hit runs search using inner hits, add entries and change their copy. All 50 warm proofs (10 held-out + 40 root-hit) pass both checkers; the 4 root-hit violations are recorded in `warm/results.json` (`violations`) and below in the report.

## Regression and gates evidence

| Gate | Result | Evidence |
| --- | --- | --- |
| 1 Boundary | pass: only bench/proofdb.py, bench/test_tools.py, bench/README.md, docs and measurements/plan6 changed; `make test`, `make doc`, licence green | `git status`; test log |
| 2 Tool | pass: 86 unit tests green including ProofdbTests | `test_tools.py` |
| 3 Cold | pass: 20×2 cells, fresh DB each, both checkers 38/38 found accepted, DBs verify, zero hits/used, coverage 20/20 defaults, 18/20 one-thread | `cold/results.json`, `cold/proofs/` |
| 4 Prefill | pass: 20 sources verify, union verify, compact counts add up, second compact byte-identical, base `08f7ad2ab089…` | `prefill.json` |
| 5 Warm | **not met on root hits**: 18/20 each configuration (not 20/20); held-out 5/5 both, all found proofs accepted, base sha unchanged, no factor/geomean/row | `warm/results.json`, `warm/proofs/`; violations below |
| 6 No regression | pass: `make test-full` green; identity 48/48; one-thread `4445f150cfad` no-db vs fresh-DB counters and `.pvr` bytes equal | `identity.json`, `fresh-db.json` |
| 7 Closure | report, README, env/build/results/prefill/proofs, initiative history and dashboard updated | `report6.md`; docs |

### Root-hit violations

- `root-hit root-hit defaults 8ac94bdaadd9: root_hits=0, entries_added=51071, copied database changed`
- `root-hit root-hit defaults c2bf494a61e0: root_hits=0, entries_added=54996, copied database changed`
- `root-hit root-hit one-thread 8ac94bdaadd9: root_hits=0, entries_added=45061, copied database changed`
- `root-hit root-hit one-thread c2bf494a61e0: root_hits=0, entries_added=53085, copied database changed`

### One-thread fresh-DB identity (`4445f150cfad`)

Counters equal: True; `.pvr` bytes equal: True. No-db and fresh-DB: mate 14, nodes 11631, `child_evals` 128079, expansions 7177; fresh DB added 2705 entries, `root_hits = 0`, verify ok.

`bench/identity.py --expect bench/golden/tree-v2.json --cpu 4`: **48/48** matched (`identity.json`). `make test-full` green including slow tests, unsafe-feature gate and veto.

## Blind spots

One host, one binary, one cap; no timing factor or ledger row. Root-hit misses are attributed to the cold one-thread `--db` runs missing two roots within 10 s, not to a wrong export: every exported proof is accepted by both checkers. Process-kill and power-loss durability remain B3 evidence; warm runs are functional store evidence, not a speed claim.
