# Plan 7 measurements — cold-store overhead and B6 re-read

Execution session, 2026-12-16, host `2dfe37a03b4b` ([`env.json`](env.json)):
aarch64, 8 CPUs (CPU 4 pinned), 16384 B pages, rustc 1.100.1 (20ddd0171 2026-11-25), cargo 1.100.1 (3acc79c0c 2026-11-05). Clean tree at `50f25c6`; `make test-full`, `make doc` and `make oracle` were green before the change. No ledger row, scoreboard change, factor or geomean is booked.

## Scope and build

Product change: `crates/atomic-470m1/src/store/coordinator.rs` (+ `batch.rs`, tests) and `src/app/commands/prove/db.rs` batch accepted facts at the app sink before one channel send; the writer commits each queued batch as one v1 frame. No format/record, checker, rules, search-default, dependency, `Cargo.lock`, proofs/dfpn or ledger change.

| Artifact | Value | Evidence |
| --- | --- | --- |
| Plain bundled release (evidence binary) | `00b3cc9a…4e70e9`, 74256256 bytes, no PGO, 0 warnings | [`build.json`](build.json) |
| Baseline plain build | `fdec2a3044ad…`, same digest as plan 6 plain | [`build-base.json`](build-base.json) |
| Shared PGO profile (trained on parent `50f25c6`) | `473bcf2de72d…`, 10 runs / 10 `.profraw` | [`pgo-shared.json`](pgo-shared.json) |
| A/B baseline / candidate | `fae4273835d7…` / `d9b806ebf9a5…`, same profile digest, 0 / 12 warnings (db/coordinator only) | [`build-ab-base.json`](build-ab-base.json), [`build-ab-cand.json`](build-ab-cand.json), [`ab.json`](ab.json) |
| Data digests / oracle | network `3d76258c…`, model `51be8f47…`; provari `v0.5.0` `19816d03…` | [`build.json`](build.json) |

## Probe — the cost is the per-fact sink mutex + channel

One-off [`probe/probe.py`](probe/probe.py) (PD22: it also runs scratch phase builds, so it is not a reusable workload; `bench/proofdb.py` stays the cold/warm driver). One thread, CPU 4, cap 10 s, 192 MB, seed 0, both report-6 misses; fresh DB removed before each run.

| Variant | 8ac94 wall (s) | c2bf wall (s) | What it keeps | Evidence |
| --- | ---: | ---: | --- | --- |
| base no-db (2 repeats) | 7.20–7.22 | 7.79–7.79 | current no-db path | [`probe/baseline.json`](probe/baseline.json) |
| base fresh-db (2 repeats) | 10.04–10.05, found false | 10.05–10.05, found false | whole path | [`probe/baseline.json`](probe/baseline.json) |
| scratch `drop` (writer drops every fact) | 9.98, found true, added 0 | 10.01, found false, added 0 | sink mutex + channel + writer wake/receive only | [`probe/drop.json`](probe/drop.json) |
| scratch `memory` (Store::add, no commit) | 10.05, found false | 10.06, found false | + HashMap dominance/validation | [`probe/memory.json`](probe/memory.json) |
| scratch `nosync` (full write, no fsync) | 10.05, found false | 10.06, found false | + frame encode/write | [`probe/nosync.json`](probe/nosync.json) |
| candidate fresh-db (2 repeats) | 7.51–7.51, found true | 8.12–8.12, found true | batched sink + writer | [`probe/cand1.json`](probe/cand1.json) |

`drop` removes `Store::add`, frame encoding, file writes and fsync and still hits ~10 s with zero entries added: the ~2.8 s cost was the search-to-writer channel wake/receive on the pinned CPU, not the store or sync. The change targets that seam: the app sink buffers into `Pending` (<= `BATCH_RECORDS = 4096` facts, or `BATCH_WAIT = 100 ms` after the first buffered fact checked on the next accept) and sends one `Coordinator::add_batch`; drain flushes the remainder before the result. The writer commits each queued batch as one frame; record bytes and v1 format are unchanged. The batching window is pinned by deterministic injected-clock tests (`pending_batches_at_the_record_limit_or_after_the_wait`, `batch_commits_at_the_record_limit_or_after_the_wait`, `add_batch_commits_each_batch_as_one_frame_and_drains`).

## Cold — defaults (all available CPUs, unpinned)

20/20 found; every found proof accepted by both checkers; every database verifies with `entries_added > 0`, `root_hits = 0`, `entries_used = 0`, `ignored_tail_bytes = 0`.

| Cell | Found | Mate | Wall [s] | Nodes | Added | DB bytes | Check |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| `1051b3d28a27` | True | 30 | 2.217 | 3878335 | 494354 | 9888544 | valid / valid |
| `18985b7b1ff9` | True | 22 | 0.609 | 1015703 | 104072 | 2081764 | valid / valid |
| `1afa6ba696a7` | True | 35 | 1.336 | 2322875 | 526771 | 10536980 | valid / valid |
| `1eb80b92f92c` | True | 14 | 0.041 | 16265 | 2632 | 52664 | valid / valid |
| `3f93a07c874f` | True | 18 | 0.170 | 197741 | 41349 | 827124 | valid / valid |
| `4445f150cfad` | True | 14 | 0.040 | 20977 | 3737 | 74764 | valid / valid |
| `4610032faa96` | True | 16 | 0.103 | 111288 | 27272 | 545536 | valid / valid |
| `61e7a0c5244b` | True | 22 | 0.543 | 844712 | 151082 | 3022096 | valid / valid |
| `69b38a99ef0a` | True | 17 | 0.235 | 283552 | 56086 | 1121900 | valid / valid |
| `889610a7f3d7` | True | 24 | 1.094 | 1713639 | 334232 | 6685636 | valid / valid |
| `8ac94bdaadd9` | True | 35 | 2.168 | 3567978 | 770399 | 15410260 | valid / valid |
| `9a8566095b1f` | True | 11 | 0.034 | 8441 | 1551 | 31044 | valid / valid |
| `ae8763570b09` | True | 7 | 0.016 | 3784 | 620 | 12424 | valid / valid |
| `b9a7ed7eb368` | True | 25 | 1.177 | 1941646 | 375856 | 7518236 | valid / valid |
| `c2bf494a61e0` | True | 29 | 1.954 | 3056511 | 775882 | 15519932 | valid / valid |
| `c5809c3fdba1` | True | 13 | 0.055 | 60296 | 4556 | 91156 | valid / valid |
| `db6a741c723f` | True | 20 | 0.489 | 650456 | 166356 | 3327624 | valid / valid |
| `dd3f89766a40` | True | 24 | 0.955 | 1448481 | 266773 | 5336264 | valid / valid |
| `dfc0cc9f9cf8` | True | 31 | 1.010 | 1921545 | 219737 | 4395400 | valid / valid |
| `e026f93c8241` | True | 7 | 0.009 | 403 | 76 | 1544 | valid / valid |

## Cold — one thread (`--threads 1`, CPU 4)

20/20 found (the two report-6 misses `8ac94bdaadd9` 7.911 s and `c2bf494a61e0` 8.668 s now finish under 10 s); every found proof accepted by both checkers; every database verifies with the same zero-hit/used/tail conditions.

| Cell | Found | Mate | Wall [s] | Nodes | Added | DB bytes | Check |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| `1051b3d28a27` | True | 35 | 6.419 | 2584018 | 329756 | 6596140 | valid / valid |
| `18985b7b1ff9` | True | 26 | 2.609 | 1159378 | 108504 | 2170440 | valid / valid |
| `1afa6ba696a7` | True | 35 | 5.071 | 2150149 | 469447 | 9390344 | valid / valid |
| `1eb80b92f92c` | True | 23 | 0.040 | 8255 | 1923 | 38484 | valid / valid |
| `3f93a07c874f` | True | 18 | 0.468 | 184344 | 45872 | 917596 | valid / valid |
| `4445f150cfad` | True | 14 | 0.049 | 11631 | 2705 | 54124 | valid / valid |
| `4610032faa96` | True | 15 | 0.193 | 67184 | 21836 | 436804 | valid / valid |
| `61e7a0c5244b` | True | 26 | 1.590 | 657708 | 130924 | 2618876 | valid / valid |
| `69b38a99ef0a` | True | 16 | 0.715 | 267947 | 55545 | 1111080 | valid / valid |
| `889610a7f3d7` | True | 27 | 3.270 | 1301782 | 279031 | 5581460 | valid / valid |
| `8ac94bdaadd9` | True | 37 | 7.911 | 3206543 | 710524 | 14212592 | valid / valid |
| `9a8566095b1f` | True | 11 | 0.028 | 4670 | 1182 | 23664 | valid / valid |
| `ae8763570b09` | True | 7 | 0.012 | 1282 | 230 | 4624 | valid / valid |
| `b9a7ed7eb368` | True | 28 | 4.452 | 1889924 | 374555 | 7492216 | valid / valid |
| `c2bf494a61e0` | True | 34 | 8.668 | 3480266 | 809325 | 16188900 | valid / valid |
| `c5809c3fdba1` | True | 13 | 0.106 | 34030 | 2692 | 53864 | valid / valid |
| `db6a741c723f` | True | 20 | 1.393 | 537086 | 146646 | 2933364 | valid / valid |
| `dd3f89766a40` | True | 24 | 2.859 | 1086448 | 226368 | 4528044 | valid / valid |
| `dfc0cc9f9cf8` | True | 31 | 3.028 | 1241427 | 145773 | 2915916 | valid / valid |
| `e026f93c8241` | True | 7 | 0.021 | 170 | 40 | 824 | valid / valid |

Full per-cell db counters, stats/verify and proof digests are in [`cold/results.json`](cold/results.json); proofs are under [`cold/proofs/`](cold/proofs/) (40 files). No factor is computed.

## Prefill

All 20 one-thread source DBs verified; frames unioned in sorted cell order; union verified; compacted twice. Counts add up; second compact byte-identical.

| Item | Value |
| --- | ---: |
| source_entries_sum | 3862878 |
| source_records_sum | 3862878 |
| union_entries | 3110837 |
| union_records | 3862878 |
| compact_entries | 3110837 |
| Union bytes | 77269128 |
| First compact bytes before → after | 77269128 → 62216788 |
| Dead dropped | 752041 |
| Second compact byte-identical | True |
| Base sha256 | `2dec210755c6f85125fa0983f835ac5aa64348cbc492ecc766106ffcb71a45ea` |

Details in [`prefill.json`](prefill.json).

## Warm

Base sha256 unchanged before/after all warm runs: `True` (`2dec210755c6f85125fa0983f835ac5aa64348cbc492ecc766106ffcb71a45ea`). Violations: `[]`. Every warm run used a fresh copy of the compacted prefill.

### Held-out 5 (`best-v1` held-out, search) — defaults

| Cell | Found | Mate | Wall [s] | Nodes | Root hits | Inner hits | Added | Used | DB unchanged | Check |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| `285455b84001` | True | 15 | 1.430 | 2718 | 0/1 | 2614/12453 | 367 | 711 | False | valid / valid |
| `61e7a0c5244b` | True | 26 | 1.502 | 0 | 1/1 | 5221/5221 | 0 | 5176 | True | valid / valid |
| `9a8566095b1f` | True | 11 | 1.375 | 0 | 1/1 | 100/100 | 0 | 90 | True | valid / valid |
| `c2bf494a61e0` | True | 33 | 1.913 | 0 | 1/1 | 16443/16443 | 0 | 16253 | True | valid / valid |
| `db6a741c723f` | True | 20 | 1.532 | 0 | 1/1 | 5380/5380 | 0 | 5311 | True | valid / valid |

### Held-out 5 (`best-v1` held-out, search) — one-thread

| Cell | Found | Mate | Wall [s] | Nodes | Root hits | Inner hits | Added | Used | DB unchanged | Check |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| `285455b84001` | True | 15 | 1.396 | 646 | 0/1 | 956/2512 | 307 | 678 | False | valid / valid |
| `61e7a0c5244b` | True | 26 | 1.497 | 0 | 1/1 | 5214/5214 | 0 | 5176 | True | valid / valid |
| `9a8566095b1f` | True | 11 | 1.380 | 0 | 1/1 | 93/93 | 0 | 90 | True | valid / valid |
| `c2bf494a61e0` | True | 33 | 1.891 | 0 | 1/1 | 16436/16436 | 0 | 16253 | True | valid / valid |
| `db6a741c723f` | True | 20 | 1.512 | 0 | 1/1 | 5373/5373 | 0 | 5311 | True | valid / valid |

### Root-hit pass (`goal-v1` strong 20) — defaults

| Cell | Found | Mate | Wall [s] | Nodes | Root hits | Inner hits | Added | Used | DB unchanged | Check |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| `1051b3d28a27` | True | 35 | 1.697 | 0 | 1/1 | 20961/20961 | 0 | 19269 | True | valid / valid |
| `18985b7b1ff9` | True | 26 | 1.507 | 0 | 1/1 | 9845/9845 | 0 | 9177 | True | valid / valid |
| `1afa6ba696a7` | True | 35 | 1.631 | 0 | 1/1 | 10527/10527 | 0 | 10308 | True | valid / valid |
| `1eb80b92f92c` | True | 23 | 1.389 | 0 | 1/1 | 184/184 | 0 | 171 | True | valid / valid |
| `3f93a07c874f` | True | 18 | 1.423 | 0 | 1/1 | 2128/2128 | 0 | 2094 | True | valid / valid |
| `4445f150cfad` | True | 14 | 1.398 | 0 | 1/1 | 277/277 | 0 | 265 | True | valid / valid |
| `4610032faa96` | True | 15 | 1.391 | 0 | 1/1 | 1144/1144 | 0 | 1133 | True | valid / valid |
| `61e7a0c5244b` | True | 26 | 1.531 | 0 | 1/1 | 5221/5221 | 0 | 5176 | True | valid / valid |
| `69b38a99ef0a` | True | 16 | 1.460 | 0 | 1/1 | 2532/2532 | 0 | 2508 | True | valid / valid |
| `889610a7f3d7` | True | 25 | 1.639 | 0 | 1/1 | 10365/10365 | 0 | 10192 | True | valid / valid |
| `8ac94bdaadd9` | True | 32 | 1.820 | 0 | 1/1 | 13965/13965 | 0 | 13784 | True | valid / valid |
| `9a8566095b1f` | True | 11 | 1.379 | 0 | 1/1 | 100/100 | 0 | 90 | True | valid / valid |
| `ae8763570b09` | True | 7 | 1.394 | 0 | 1/1 | 19/19 | 0 | 10 | True | valid / valid |
| `b9a7ed7eb368` | True | 28 | 1.683 | 0 | 1/1 | 14888/14888 | 0 | 14578 | True | valid / valid |
| `c2bf494a61e0` | True | 33 | 1.922 | 0 | 1/1 | 16443/16443 | 0 | 16253 | True | valid / valid |
| `c5809c3fdba1` | True | 13 | 1.375 | 0 | 1/1 | 321/321 | 0 | 310 | True | valid / valid |
| `db6a741c723f` | True | 20 | 1.536 | 0 | 1/1 | 5380/5380 | 0 | 5311 | True | valid / valid |
| `dd3f89766a40` | True | 24 | 1.622 | 0 | 1/1 | 8903/8903 | 0 | 8782 | True | valid / valid |
| `dfc0cc9f9cf8` | True | 31 | 1.434 | 0 | 1/1 | 5323/5323 | 0 | 4967 | True | valid / valid |
| `e026f93c8241` | True | 7 | 1.376 | 0 | 1/1 | 15/15 | 0 | 6 | True | valid / valid |

### Root-hit pass (`goal-v1` strong 20) — one-thread

| Cell | Found | Mate | Wall [s] | Nodes | Root hits | Inner hits | Added | Used | DB unchanged | Check |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| `1051b3d28a27` | True | 35 | 1.639 | 0 | 1/1 | 20954/20954 | 0 | 19269 | True | valid / valid |
| `18985b7b1ff9` | True | 26 | 1.470 | 0 | 1/1 | 9838/9838 | 0 | 9177 | True | valid / valid |
| `1afa6ba696a7` | True | 35 | 1.579 | 0 | 1/1 | 10520/10520 | 0 | 10308 | True | valid / valid |
| `1eb80b92f92c` | True | 23 | 1.355 | 0 | 1/1 | 177/177 | 0 | 171 | True | valid / valid |
| `3f93a07c874f` | True | 18 | 1.411 | 0 | 1/1 | 2121/2121 | 0 | 2094 | True | valid / valid |
| `4445f150cfad` | True | 14 | 1.369 | 0 | 1/1 | 270/270 | 0 | 265 | True | valid / valid |
| `4610032faa96` | True | 15 | 1.394 | 0 | 1/1 | 1137/1137 | 0 | 1133 | True | valid / valid |
| `61e7a0c5244b` | True | 26 | 1.478 | 0 | 1/1 | 5214/5214 | 0 | 5176 | True | valid / valid |
| `69b38a99ef0a` | True | 16 | 1.421 | 0 | 1/1 | 2525/2525 | 0 | 2508 | True | valid / valid |
| `889610a7f3d7` | True | 25 | 1.635 | 0 | 1/1 | 10358/10358 | 0 | 10192 | True | valid / valid |
| `8ac94bdaadd9` | True | 32 | 1.805 | 0 | 1/1 | 13958/13958 | 0 | 13784 | True | valid / valid |
| `9a8566095b1f` | True | 11 | 1.355 | 0 | 1/1 | 93/93 | 0 | 90 | True | valid / valid |
| `ae8763570b09` | True | 7 | 1.353 | 0 | 1/1 | 12/12 | 0 | 10 | True | valid / valid |
| `b9a7ed7eb368` | True | 28 | 1.654 | 0 | 1/1 | 14881/14881 | 0 | 14578 | True | valid / valid |
| `c2bf494a61e0` | True | 33 | 1.887 | 0 | 1/1 | 16436/16436 | 0 | 16253 | True | valid / valid |
| `c5809c3fdba1` | True | 13 | 1.333 | 0 | 1/1 | 314/314 | 0 | 310 | True | valid / valid |
| `db6a741c723f` | True | 20 | 1.492 | 0 | 1/1 | 5373/5373 | 0 | 5311 | True | valid / valid |
| `dd3f89766a40` | True | 24 | 1.609 | 0 | 1/1 | 8896/8896 | 0 | 8782 | True | valid / valid |
| `dfc0cc9f9cf8` | True | 31 | 1.425 | 0 | 1/1 | 5316/5316 | 0 | 4967 | True | valid / valid |
| `e026f93c8241` | True | 7 | 1.352 | 0 | 1/1 | 8/8 | 0 | 6 | True | valid / valid |

All 90 evidence `.pvr` files: 40 cold + 50 warm, each accepted by `470MI check` and `provari check` (`cold/results.json`, `warm/results.json`; files under `cold/proofs/` and `warm/proofs/`). Warm is reported apart: no warm-vs-cold or warm-vs-provari factor, no mixed geomean, no ledger row.

## Regression

- `make test-full` green including ignored crash/kill tests, unsafe-feature gate and veto.
- `bench/identity.py --expect bench/golden/tree-v2.json --cpu 4`: **48/48** matched, 0 mismatches, 0 censored ([`identity.json`](identity.json)).
- No-db long-band A/B (`3f93a07c874f`, `db6a741c723f`, `core`; 5 repeats; CPU 4; shared profile `473bcf2de72d…`): candidate/base geomean **1.00095** (<= 1.01), every cell counters identical and proof bytes equal ([`ab.json`](ab.json)).
- One-thread no-db vs fresh-db identity ([`fresh-db.json`](fresh-db.json)):
  - `4445f150cfad`: counters equal True, `.pvr` bytes equal True, added 2705, no-db 0.0522 s / fresh-db 0.0491 s, both checkers valid.
  - `8ac94bdaadd9`: counters equal True, `.pvr` bytes equal True, added 710524, no-db 7.6282 s / fresh-db 7.9248 s, both checkers valid.
  - `c2bf494a61e0`: counters equal True, `.pvr` bytes equal True, added 809325, no-db 8.2885 s / fresh-db 8.6405 s, both checkers valid.

## Blind spots

One host, one binary, one cap; no timing factor or ledger row. The probe is one process at a time on CPU 4; the scratch phase builds are diagnostic. Process-kill and power-loss durability remain B3 evidence; the sink batching window is bounded by 4096 accepted facts or 100 ms after the first buffered fact on the next accept, with the remainder flushed by drain before the result. A/B candidate carries 12 PGO mismatch warnings in db/coordinator functions only; the no-db hot path counters and `.pvr` bytes matched base on every cell.
