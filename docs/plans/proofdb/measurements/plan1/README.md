# Plan 1 measurements — B1 overlap census and store format

Execution session, 2026-12-15, host `06a1b06b0f59` ([`env.json`](env.json)):
aarch64, 8 CPUs (0–3 Icestorm, 4–7 Firestorm), 16 KB pages, cgroup quota 8,
rustc 1.100.1, LLVM 23.1.5. `make release` reproduces
`4a5d7e5b…c198fcc1`; `make test` green (lint, licence, workspace tests and 83
Python tests). Oracle built at `/tmp/470M1-oracle` (`provari 0.5.0`, `b87d179`,
sha256 `19816d03…`); data digests unchanged. One-thread runs are pinned to
CPU 4 (`taskset -c 4`). `atomic_solver` read from `/tmp/atomic-solver` at
`14abcf2` (MIT); no copy.

This is a no-product-code plan: the only changed paths are `docs/` (plus this
measurement directory). The census walker was a scratch `/tmp` worktree hook
on `format::walk`; its patch is [`census.patch`](census.patch). No repository
tool walks proofs for positions, which is why the one-off `census.py` exists.

## 1. Corpus proofs

[`proofs/`](proofs/) holds 29 runs: `make release` binary, `--threads 1`,
cap 10 s, 192 MB, seed 0, one proof per `best-v1` cell (strong 24 + held-out
5). **27 proved and all 27 accepted by both `470MI check` and
`provari check`; 2 unproved at the cap (`3004d09cef79`, `d5fc1d4aa522`,
recorded).** [summary.json](proofs/summary.json),
[results.json](proofs/results.json), driver [proofs.py](proofs.py). The
`id` order, wall and result JSON are in `results.json`; the proof header
`positions` equals the written-move count (checked below).

## 2. Overlap census

Raw position keys come from the scratch walker: `Position::hash` (board, side
to move, castling, legal en passant; no clocks). Every visited attacker (`a`)
and defender (`d`) position is one occurrence; `w` marks an attacker position
whose move is written in the `.pvr`. Evidence: [`overlap.json`](overlap.json),
per-cell sizes below, reproduction check [`census-repro.json`](census-repro.json)
(two walks byte-identical raw TSVs, analyzed totals identical, raw digest
`0b84a967…ba33977`).

| Subset | Occurrences | Distinct | Within-proof repeats | Keys in >=2 proofs | Shared occurrences | **Shared share** |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| **All visited (primary)** | 1,824,912 | 1,201,795 | 334,783 | 286,079 | 707,682 | **38.779%** |
| Attacker-only (`a`) | 1,620,239 | 1,043,409 | 320,326 | 254,433 | 641,106 | **39.569%** |
| Written attacker (`w`, header positions) | 204,673 | 164,569 | 6,259 | 33,622 | 68,537 | **33.486%** |

Primary share = occurrences of keys visited in >=2 distinct proofs over all
visited occurrences, as pre-registered. Distinct keys shared by >=2 proofs are
286,079 of 1,201,795 (**23.8%** of distinct keys); occurrence weighting is
higher because shared positions are revisited across proofs. Every proof has
>=1 position; written attacker occurrences total 204,673 equals the sum of
headers' `positions` (204,673), per-cell checks all true.

### Per-cell sizes (27 proved cells)

| Cell | Header moves | Header positions | Occurrences | Distinct | Repeats | Attacker `a` | Written `w` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `1051b3d28a27` | 35 | 20952 | 125830 | 88519 | 37311 | 104878 | 20952 |
| `18985b7b1ff9` | 26 | 9836 | 52918 | 40654 | 12264 | 43082 | 9836 |
| `1afa6ba696a7` | 35 | 10517 | 82050 | 71214 | 10836 | 71533 | 10517 |
| `1eb80b92f92c` | 23 | 175 | 2044 | 1825 | 219 | 1869 | 175 |
| `285455b84001` | 15 | 603 | 9520 | 7612 | 1908 | 8917 | 603 |
| `3f93a07c874f` | 18 | 2119 | 24143 | 20668 | 3475 | 22024 | 2119 |
| `4445f150cfad` | 14 | 268 | 3618 | 3057 | 561 | 3350 | 268 |
| `4610032faa96` | 15 | 1135 | 17178 | 13641 | 3537 | 16043 | 1135 |
| `61e7a0c5244b` | 26 | 5212 | 60208 | 49579 | 10629 | 54996 | 5212 |
| `62e7209914b8` | 26 | 6091 | 59865 | 52769 | 7096 | 53774 | 6091 |
| `69b38a99ef0a` | 16 | 2523 | 31674 | 26688 | 4986 | 29151 | 2523 |
| `889610a7f3d7` | 27 | 10541 | 97060 | 81439 | 15621 | 86519 | 10541 |
| `8ac94bdaadd9` | 37 | 14417 | 156670 | 132655 | 24015 | 142253 | 14417 |
| `9a8566095b1f` | 11 | 91 | 1351 | 1137 | 214 | 1260 | 91 |
| `9c659792e468` | 35 | 39910 | 380003 | 302124 | 77879 | 340093 | 39910 |
| `acb4a127c8c8` | 25 | 2744 | 19783 | 16378 | 3405 | 17039 | 2744 |
| `ae8763570b09` | 7 | 10 | 124 | 106 | 18 | 114 | 10 |
| `b9a7ed7eb368` | 28 | 14879 | 125714 | 98672 | 27042 | 110835 | 14879 |
| `c2bf494a61e0` | 34 | 16558 | 184943 | 156879 | 28064 | 168385 | 16558 |
| `c5809c3fdba1` | 13 | 312 | 1903 | 1482 | 421 | 1591 | 312 |
| `ca6a718431cc` | 30 | 23613 | 180445 | 149018 | 31427 | 156832 | 23613 |
| `core` | 15 | 2084 | 22634 | 19672 | 2962 | 20550 | 2084 |
| `db6a741c723f` | 20 | 5375 | 47703 | 41780 | 5923 | 42328 | 5375 |
| `dd3f89766a40` | 24 | 9157 | 103944 | 85475 | 18469 | 94787 | 9157 |
| `dfc0cc9f9cf8` | 31 | 5314 | 30497 | 24423 | 6074 | 25183 | 5314 |
| `e026f93c8241` | 7 | 6 | 89 | 89 | 0 | 83 | 6 |
| `faee216ab7f0` | 13 | 231 | 3001 | 2574 | 427 | 2770 | 231 |

### Verdict (pre-registered rule)

27 accepted proofs (>=15), primary cross-proof share **38.779% >= 20%**; the
attacker-only (39.569%) and written-header (33.486%) subsets are also above
20%. **Warm reuse is a speed candidate for B6**; the `proof-db` milestone
stays a product/data capability either way. No warm factor or ledger row is
claimed here.

## 3. Source read and fixed design

- [`source.md`](source.md): `atomic_solver` `14abcf2` proof events,
  `finalize`, validation, compact binary layout and exporter; take/reject list
  with MIT notice. No copied product code.
- [`design.md`](design.md): exact on-disk record/frame/checksum, commit,
  compaction, recovery, `prove --db`, `db stats/verify/export/compact` and
  B6 warm/cold workloads. No Detail choice is left to B2.

## Blind spots

Census counts final proof-walk positions, not every position the search table
retained or proved (warm reuse could hit more); one host, one thread, seed 0,
29 cells, 2 unproved excluded; keys are 64-bit hashes trusted by the proof
table (collision can fail a walk/checker, never make a claim). No warm/cold
timing was run: B1 fixes the workloads, B6 measures them. Cold proof runs used
`taskset -c 4` and no retries; 2 cells hit the 10 s cap.
