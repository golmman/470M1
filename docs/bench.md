# Bench — performance ledger vs. provari

Status: **standing document, independent of any initiative.** It fixes the
bench set, the metric and the reading rules, and appends one row per executed
plan, each at the cap it was measured at. It is not a plan and not a report:
plans live in `docs/plans/<initiative>/planN.md`, their evidence in
`reportN.md` and `measurements/planN/`.

| If you want | Read |
| --- | --- |
| the product goal and its reference | [`product.md`](product.md) and [`decisions.md`](decisions.md) (`PD1`) |
| an initiative's gates and budgets | its `initiative.md` |
| the reasoning behind a number or a convention | the initiative's `decisions.md` |
| what happened, plan by plan | the initiative's `history.md` and the plan's `reportN.md` |
| to measure or re-run a row yourself | [`../bench/README.md`](../bench/README.md) |

This file states no goal and no rung: it fixes the columns, the sets, the
metric, the canonical cap and the `N` rule, and records what was measured at
each row's cap. The scoreboard names each line's target and its source; this
file claims no milestone.

## Glossary

Plain meanings for owner-facing text (`PD18`); the exact rules are in the
sections below.

| Term | Meaning |
| --- | --- |
| score, factor | `470MI`'s time divided by provari's: 2.84 means 2.84 times as long, below 1.0 means faster. A score is the geometric mean over the positions both sides prove |
| position, cell | one test position whose win is to be proved |
| coverage | how many positions each side proves within the time limit, e.g. 15/20 |
| cap | the time limit per position: 10 s |
| ruler, reference | the provari setup a score is measured against; changing it moves the number without changing the product |
| single-thread score | both sides on one thread; the next milestone (`beat-provari`) is below 1.0. The dashboard headline |
| multi-thread score | provari at its best thread count, `470MI` with defaults; the goal is 0.5 or less |
| defaults | `470MI` with no flags, as a user runs it; milestones count only here |
| opt-in | a `470MI` setting that is not yet a default, e.g. the learned guide |
| guide: hand, model | how the search picks which moves to try first: hand-written rules, or provari's learned model |
| memo | the learned guide's saved per-position network value and last scoring step, so a repeated position costs that work once |
| tablebases | precomputed results for endgames with up to five pieces |
| claimed, accepted | a win counts only when both proof checkers accept its proof file |
| veto | either checker rejecting a proof; one rejection kills the claim |
| stall | a threaded run that finds no win within the cap on a position it usually proves; counted beside the medians, never hidden in them |
| censored | not proved within the cap; gives a lower bound, never a score |
| unstable | provari's own times on a position vary by 20% or more; that position gets no score |
| strong, held-out | the positions are split once: we improve on `strong`; `held-out` is only measured, to check a gain is general |
| `goal-v1`, `matched-v1`, `best-v1` | frozen lists of test positions, one per ruler |
| guard | the oldest ruler (provari with its hand guide), kept to catch slowdowns |
| `m1t`, `m1`, `h1`, `m2t`, `m4t`, `m8t` | provari setups: `m` model guide, `h` hand guide, the digit is threads, `t` with tablebases |
| nodes, `child_evals` | work counters: how much the search examined; identical on every one-thread run |
| row, ledger | a row is one dated measurement; the ledger lists them and is never rewritten |
| time per node | a side's time divided by its nodes; a score is time per node times the node ratio |
| short, long positions | positions provari proves in under 0.2 s, or in 0.5 s or more; the short ones are mostly a fixed cost per run |
| threads | how many processor cores one search uses at once; `--threads 1` is one core, and only one-thread runs repeat exactly |
| host, bench host | the machine a score is measured on; scores compare only within one host. No host is fixed: each plan uses the machine it runs on (`PD19`) |
| memory pages, large pages | the units the operating system hands memory out in: 4 KB normally, 2 MB when large; reading data spread over many small pages costs more time per node |
| dense layers, kernels | the learned guide's last scoring step; kernels are its hand-vectorised versions for one CPU family |
| profile-guided build | the program compiled a second time using a record of where its own runs spent their time; same search, same proofs, less time per node |
| same search | a change that leaves every one-thread counter and proof file exactly as before; only the time can move |
| search constants | the ten fixed numbers the search starts every new move's estimate from (nine starting numbers and ε); inherited from provari, probed by `tune` |
| seed | a number that changes only how the search breaks exact ties; seed 0 is the product's, other seeds give the same position a different but equally valid search |
| proof table, proof store | the search's in-memory list of proven positions, which ends a run when full; the store keeps them on disk across runs |
| top tree, job, manager | decomposed proving: the manager keeps the first moves of a proof on disk (the top tree) and hands its unproven ends to separate bounded searches (jobs) |

## Scoreboard

`470MI` wall / provari wall, geomean over cells both win; `< 1.0` means
`470MI` is faster. Coverage = cells won by `470MI` / by provari. Reference
provari `v0.5.0`, 192 MB, 3-4-5 tablebases, 10 s. A plan that appends a
ledger row updates its line and the [dashboard](plans/README.md); each
value must match its row. The dashboard headline is the single-thread line
(the next milestone); the multi-thread line is the goal. Each line names
its host: the single-thread line was re-read on aarch64 Linux by guided
plans 14 and 15, re-baselined on the macOS VM by plans 19 and 20 (plan 11's
x86_64 1.0664 row stays in the ledger) and on the 4-core VM by `parallel`
plan 1 and re-read with `--threads 1` by plan 2, and the multi-thread line
was read on the M1 aarch64 platform by plans 4, 8 and 9, re-read by
`parallel` plan 1 and read with the all-core default by plan 2; both, and
the guard, were re-baselined on the 8-core VM by `parallel` plan 3, while the
`guided` step keeps the 4-core VM; both one-thread lines and the guard were
re-baselined on the CPU-4 host by `speed` plan 2 (the host's CPU 1 is an
efficiency core, so the pin is CPU 4); a plan on another host
re-reads the lines it compares against first
([`PD19`](decisions.md#pd19--no-fixed-bench-host)).

| Score | 1.0 = provari … | `470MI` runs | Target | Latest | Coverage | From |
| --- | --- | --- | --- | ---: | --- | --- |
| **multi-thread** | best, `N` chosen (`G12`): model + 3-4-5, `N = 1` on this host | defaults: all cores (8 here) | `<= 0.5` | 0.2354 | 17/24 vs 20/24 | speed plan6 (CPU-4 host) |
| **single-thread** (`beat-provari`) | model + 3-4-5, 1 thread (`goal-v1`) | defaults, `--threads 1` | `< 1.0` | 0.7345 | 18/20 vs 20/20 | speed plan6 (CPU-4 host) |
| `guided` step | model, 1 thread (`matched-v1`) | defaults, `--threads 1` | `< 1.0` | 1.0374 | 20/20 vs 20/20 | parallel plan2 (4-core VM) |
| held-out | as the `guided` step | as the `guided` step | `<= 1.742` | 0.9881 | 5/5 | guided plan20 (macOS VM) |
| guard | hand, 1 thread | `--guide hand --threads 1` | `<= 1.05` | 0.9396 | 3/3 vs 3/3 | speed plan6 (CPU-4 host) |

### Provari ladder (`G12`)

Reference-only, the `goal-v1` strong 20, cap 10 s, memory 192 MB, seed 0;
wall vs the chosen best (geomean over the cells both prove, in cell-id
order). The `G12` grid chose `m1t`: threads 2 and 4 gave lower walls on the
stable cells but made 9 and 5 cells unstable, over the pre-registered limit
of 4, so they were out before the walk ([plan8](plans/guided/plan8.md)).

| provari configuration | threads | tablebases | wall vs best | Coverage | Source |
| --- | ---: | --- | ---: | --- | --- |
| `m1t` (the chosen best) | 1 | 3-4-5 | 1.000 | 20/20 | plan 8 grid |
| `m1` | 1 | none | 1.006 | 20/20 | plan 8 grid |
| `h1` | 1 | none | 2.675 | 14/20 | plan 8 grid |

## Columns (`PD1`, `F1`, 2026-11-24)

The columns share the rules below; a factor compares only within one column,
cap and `N`.

| Column | Reference | Candidate | Books a factor? |
| --- | --- | --- | --- |
| `guard` | provari `--guide hand --threads 1` | `470MI --guide hand --threads 1` | yes; the historical 1.000 side |
| `matched-v1` | provari `--guide model`, one thread, no tablebases | `470MI` defaults (model), `--threads 1` | yes; the rows before `G11` used `--guide hand` as the candidate |
| `goal-v1` | `matched-v1` plus `--threads N --tablebases 3-4-5`; the single-thread score's reference ([`PD16`](decisions.md#pd16--best-against-best)) | `470MI` defaults, `--threads 1` | yes at the row's `N`; a candidate without tablebases writes no tablebase verdict, so both checkers check it (`PD14`) |
| `best-v1` | best provari at its chosen `N`; selected by the `G12` grid as `model`, `N = 1`, 3-4-5 on this host | `470MI` defaults | yes; the multi-thread score ([`PD16`](decisions.md#pd16--best-against-best)) |

The guard column is the historical ledger; every row before `foundation`
plan1 belongs to it and is not rewritten. `goal-v1` sizes the distance to the
product goal; its walls and coverage sit beside a row, never inside another
column's geomean.

## The metric

```
factor(cell) = median candidate wall [s] / median reference wall [s]
```

- **Each column owns its reference command, `N`, tablebase set, memory and
  cap.** In the hand guard column provari `--guide hand` is 1.000 by
  definition; model, threaded and tablebase readings belong to `matched-v1`,
  `goal-v1` or `best-v1` and are never mixed into it.
- **`< 1.0` means the candidate is faster than the row's reference on that
  cell.**
- **Ledger score** = geometric mean of `factor(cell)` over the row's
  *claimed cells* — cells where both sides prove a win at the row's `Cap` and
  the claim passes the checker protocol. Unclaimed cells have no factor: they
  count in **coverage**, not in the mean, and the mean names its cell count.
- **Censoring.** A cell that is not a claimed win at **the row's own cap** is
  *censored*; a meaningful bound is printed as `>= cap / reference_wall`, a
  *lower* bound on the factor, never a factor. A run that reaches a mate whose
  claim fails (e.g. an export refused as `store-full`) is *not claimed
  (`<verdict>`)* with the found wall. A censored cell is never dropped and
  never converted into a win.
- **`--guide none` is a standing diagnostic control**, never a column: it
  isolates the guide's contribution and, with proof length as the axis,
  separates a badly ordered guide from genuinely long proofs. It is never a
  bench cell and never a factor.
- **Rungs are not a column.** The active initiative decides which rung a set
  of measurements reaches; rows keep their own session and are never
  rewritten.
- **Deterministic accompaniment.** Every row also records `child_evals` (the
  candidate's, deterministic per stack) and provari's `nodes` for the same
  cell. They are not comparable one-to-one: evals per expansion against
  provari's nodes is a diagnostic, not a ratio to optimise.
- **Proof length is a companion column, and it is compared.** Every row
  records the candidate's `length` (attacker moves) beside the *same-session*
  reference `mate` for that cell, and states the delta. It is not a factor — a
  longer proof is a sound proof — but it is the tree's depth, and depth drives
  expansions superlinearly. A row that cannot state both numbers is
  incomplete.
- **A measurement states what it cannot see.** Any census, profile or
  differential row names the structure it is blind to, so the next agenda is
  not the previous instrument's field of view.

### Measurement protocol

| Item | Value |
| --- | --- |
| Reference side, `guard` | `provari prove "<FEN>" --guide hand --threads 1 --seconds 10 --memory 192 --json` |
| Reference side, `matched-v1` | `provari prove "<FEN>" --guide model --threads 1 --seed 0 --seconds 10 --memory 192 --json` |
| Reference side, `goal-v1` | `matched-v1` plus `--threads N --tablebases DIR` |
| Reference side, `best-v1` | the `G12` grid's choice: `--guide model --threads 1 --tablebases DIR` on this host |
| Candidate side | `470MI prove "<FEN>" --seconds 10 --memory 192 --json`; product rows use the `bundled-data` binary from `make release` (profile-guided where `pgo/<arch>.profdata` exists; `build.json` records the profile digest) and name no guide (the learned guide is the default). The guard row adds `--guide hand`. Single-thread rows (`guard`, `matched-v1`, `goal-v1`) add `--threads 1` (`--candidate-threads 1`) under `taskset -c 1`; the multi-thread row (`best-v1`) names no threads and runs under `taskset -c 0-(P-1)`, never a one-CPU pin (`PD24`). The driver records each run's effective `config.threads` and fails a row whose runs disagree. No tablebase flag yet |
| Canonical cap | **10 s** per search, **192 MB** per search (`N` threads share it); a 60 s row is a later column version |
| Repeats | 3 per cell per side, interleaved `ref,cand`; medians and spread `(max-min)/median`; one process at a time |
| Session | a row's reference and candidate runs are measured back to back on one host |
| Oracle | provari `v0.5.0` at `b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`, `--release --features bundled`, rebuilt from source per row, never committed; frozen (`PD17`) |
| Data | `data/fetch.sh` digests: `network.nnue` `3d76258c…40b1`, `model.json` `51be8f47…882b`; the driver records them |
| Corpus | `corpus-v1` = `bench/corpus.json`, sha256 `9cd0169a30bb7d5b162b6a1ec119fe194b776c8a24a46cdf1582c07062847d0e`, plus `bench/high200.jsonl`, sha256 `857496451612904ef4eddc77a93ae4328f00d603b7755c49b8ae114d89682af6`; the driver refuses any other digest |
| Tablebases | Lichess Atomic 3-4-5 `.atbw`, manifest sha256 `a0c7a69bc720dae8c77a776810d2f33486c153655cebdef229e27a40fdeefc37`; `make tablebases` verifies every md5 and the driver gates the manifest. `6-wdl`/`6-dtz` are out |
| Unstable | a reference spread `>= 20%` marks the cell `unstable`: no factor |

The driver is [`../bench/run_bench.py`](../bench/README.md); it gates the
digests above and the reference `--version`. A plan may use its own driver
under `measurements/planN/` and records that in its report.

**Data digests are evidence, not search input.** The driver hashes
`network.nnue` and `model.json` once per session in `data_digests()` and
records them in `env.json`; a timed candidate run never hashes them. `470MI
--json` prints `model_sha256`/`network_sha256` only with `--data-digest`, and
the driver's candidate argv never carries that flag. The rows measured before
the flag (`foundation` plan1, `guided` plan1 and plan3) paid the hash inside
the run and are **not** rewritten; `guided` plan4 measures without it and says
so in its footnote.

## Protocol and set

**Universe.** `core` + the 200 `high200` cells = **201**. The calibration
cells are `high200` 1-based lines 3, 23, …, 143 (8 cells, none in
`corpus-v1`); they are excluded from every set forever, leaving **193
eligible** cells. `high200` is White-to-move, engine-rated wins; it is not a
position-type sample and membership is cap-boundary sensitive.

**Selection** precedes any candidate run and uses the reference side only
(`--guide model --seed 0`, one repeat). A prove under 9.0 s joins at 1/1; a
slower prove or a failure is retried, and a cell joins iff proved in **2 of
3** (a 1-of-3 cell is flaky and out; two failures eliminate it). It runs once
per column — `goal-v1` (reference `N`, tablebases) and `matched-v1` (`N=1`,
none) — and each yields that column's set. A row uses only its own column's
set.

**Held-out.** Members sorted by cell id; every 5th (1-based ≡ 0 mod 5) is
`held-out`, the rest is `strong`. The split is fixed with the set,
content-blind and never tuned on. Sets are `bench/sets/goal-v1.json`,
`bench/sets/matched-v1.json` and `bench/sets/best-v1.json` (sha256
`0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`,
`810289f052183a70d131b5d43eabf6c476bf635ef6106541d9f6d60f755d83d1` and
`202b225d57fec0826a58f6b8bf42b08e8a2e5a07f216196f71419485e861bd40`),
driver-gated; sets are never edited. `best-v1` was selected with the `G12`
choice on 2026-12-01: 29 members, 24 strong and 5 held-out, a superset of
`goal-v1` (four cap-boundary cells joined on the faster host). A changed
command, `N`, cap or tablebase set makes a new `-v2`. The guard cells are `bench/sets/guard.json`
(`core`, `easy-win`, `deep-win`; the historical set, not a selection).

**`N` per host.** `P = nproc` (affinity and container-quota aware),
`Nmax = min(8, P)`. For `N in {1,2,4,8} ∩ [1,Nmax]`, ascending, the driver
runs the eight calibration cells three times each; `r(N)` is the geomean of
the per-cell median walls. The choice is the largest `N` with
`r(N)/r(1) <= 0.8` and `r(N)/r(prev) <= 0.9`, else `N = 1`. `P`, `Nmax`,
every `r(N)` and the choice are recorded per row; `N` is part of a row.
**Suspended for `beat-provari` (`PD13`, 2026-11-30):** its rows use `N = 1`;
report 1's calibration never proved a cell, so the rule cannot pick `N > 1`.
Superseded by the `G12` grid ([`PD16`](decisions.md#pd16--best-against-best)):
reference-side configurations on the `goal-v1` strong 20, three repeats at
one thread and five above. On the plan 8 host (`P = 4`) the grid chose
`m1t` (`N = 1`): `m2t` and `m4t` proved 20/20 and were faster on the stable
cells (0.711 / 0.474 of `m1t`) but made 9 and 5 cells unstable, over the
limit of 4, so both were out. A row records the chosen configuration, not
only `N`.

## Names and ids (read this first)

Three kinds of identifier appear here and in the measurement files; **only one
of them is a git commit**.

| Kind | Example | Meaning |
| --- | --- | --- |
| Cell short name | `core`, `easy-win`, `deep-win` | use this in prose, plans, reports and ledger rows; defined in [Protocol and set](#protocol-and-set) |
| Cell id | `1eb80b92f92c` | provari's record id in its corpus file — **not** a git hash: the first 12 hex of `sha256(FEN)` at the pinned commit, unique inside that file. Tooling and `corpus.json` key by it |
| Commit pin | `470MI@<sha>`, `provari-v0.4.0` | a real commit: the oracle build, or the tree a row was measured at; full sha in the [pins](#pins) table |

Rule of thumb: prose uses short names, tooling uses cell ids, rows record the
commit pins. A cell id is stable forever; a short name is stable as long as the
cell is in the set.

## Reading rules (do not violate these when appending a row)

1. **Same session, same host.** A factor compares two walls measured back to
   back on one host. Cross-host precision is not enough to call a lever. The
   host is probed, not assumed (`PD19`); `env.json` records it.
2. **Wall is the product metric; `child_evals` is the mechanism metric.** A
   child-eval cut that does not move the wall is a mechanism finding, not a
   speed win — and a wall win at identical evals is a per-node cost effect.
3. **Censored is a result — at the row's cap.** `>= cap/reference` bounds and
   coverage counts are the honest form. A longer run is **its own row** with
   its own `Cap`; a cap is never chosen to drop a difficult cell (cap
   shopping, rule 6).
4. **Opt-in is not shipped.** The `Stack` column is part of the result: only
   a default-switch plan (a passed stack gate, or `G11`'s explicit switch
   with its own gates) turns a stack row into a product row. Until then every
   stack row stays visible; after it, the old stack row remains in the ledger.
5. **Correctness gates precede the number.** A row is written only after the
   plan's gates passed and, for new proof shapes, after the claim protocol
   accepted the exported proof.
6. **Coverage is stated in every row, and geomeans are compared only within
   one cap.** State `(cap, coverage, geomean)` together. The geomean is
   **non-monotone in the cap** — a longer cap claims more cells, hence more
   factors in the mean — so a cross-cap comparison is a reading error and a
   cap picked per plan to improve the headline is cap shopping. A rung is
   reached only through what the active initiative says.

## Ledger

**Convention.** The ledger is a **results history**: one row per executed
plan, each with the budget it was measured at. A refactor-only guard row that
proves counters, `child_evals` and `.pvr` bytes unchanged is **not** a ledger
row; it lives in the plan's report and `measurements/planN/`. `Cap` is part of the result, so
`censored` always means "not claimed at this cap". A factor itself needs no
budget — it is `candidate wall / the row's reference wall`, and the reference
is re-measured per row inside its own cap. Decisions append no row.

### Hand guard factors (historical rows, unchanged)

| Plan | Date | Host | Stack | `core` | `easy-win` | `deep-win` | Geomean | Cap |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| plan2 | 2026-11-17 | `8f5ca2f2750a` | hand, single-thread | **1.091** | **0.987** | **0.887** | **0.985** | 120 s |
| plan3 | 2026-11-17 | `8f5ca2f2750a` | hand, single-thread | **1.062** | **0.988** | **0.854** | **0.964** | 10 s |
| plan4 | 2026-11-17 | `8f5ca2f2750a` | hand, tie-break seed (0–2) | **1.055** | **1.106** | **0.900** | **1.016** | 10 s |
| plan5 | 2026-11-17 | `8f5ca2f2750a` | hand, product default (seed 0) | **0.936** | **0.962** | **0.938** | **0.945** | 10 s |
| movegen plan2 | 2026-11-18 | `f043976fff92` | hand, product default (seed 0) | **0.981** | **0.978** | **0.958** | **0.972** | 10 s |
| movegen plan3 | 2026-11-19 | `c90face26537` | hand, product default (seed 0) | **1.352** | **1.250** | **1.038** | **1.206** | 10 s |
| movegen plan5 | 2026-11-19 | `c90face26537` | hand, product default (seed 0) | **1.208** | **1.158** | **0.936** | **1.094** | 10 s |
| movegen plan7 | 2026-11-19 | `c90face26537` | hand, product default (seed 0) | **1.200** | **1.096** | **0.895** | **1.056** | 10 s |
| movegen plan10 | 2026-11-20 | `c90face26537` | hand, product default (seed 0) | **1.131** | **1.083** | **0.862** | **1.018** | 10 s |
| movegen plan11 | 2026-11-20 | `c90face26537` | hand, product default (seed 0) | **1.093** | **1.066** | **0.867** | **1.003** | 10 s |
| movegen plan12 | 2026-11-20 | `c90face26537` | hand, product default (seed 0) | **1.116** | **1.059** | **0.849** | **1.001** | 10 s |


Plan2 footnote: coverage 3/3, seeds 0–2, three repeats, every proof accepted
by `470m1 check` and `provari check`. Candidate proof lengths 17/15/19 against
same-session reference mates 17/15/22; `child_evals` 3,823,775 / 897,937 /
38,205,943. A same-session 10 s matrix (not this row) gave factors 1.049 /
0.975 / 0.887, geomean 0.968, 9/9 accepted per cell; plan3 owns the 10 s gate.
See `plans/parity/measurements/plan2/`.

Plan3 footnote: coverage 3/3, seeds 0–2, three repeats, every proof accepted
by `470m1 check` and `provari check` (9/9 per cell). Candidate proof lengths
15/20/20 at the median-seed run against same-session reference mates
17/15/22 (seed 0 found 17/15/22); `child_evals` 4,160,024 / 906,543 /
56,461,476, the counters of the same median-seed run. **This row is one of
four same-session 10 s passes** (0.992 / 1.013 / 0.974 / 0.964, median 0.983):
the reference's own wall drifted ~10% between passes, so the 10 s gate is at
the edge of the instrument's resolution. The same pass under two other
protocols: both sides exporting a proof 0.988, and search wall only 0.918. A
120 s cap row reads 0.975 (3/3; `deep-win` 0.831).
See `plans/parity/report3.md` and `plans/parity/measurements/plan3/`.

Plan4 footnote: **regression row, not a speed claim.** Coverage 3/3, seeds
0–2, three repeats, every proof accepted by `470m1 check` and `provari check`
(9/9 per cell), `D14` timed and untimed counters identical for all 9
cell-seed pairs. This row measures the D8 correction: a seed now perturbs
only exact tie-breaks. Seed 0 (the product default) reads 0.965 / 1.012 /
0.931, geomean 0.965; seeds 1–2 still reorder `core`'s many equally scored
children (1.147 / 1.055) and `easy-win` (1.106 / 1.118). Candidate proof
lengths at the median run 17 / 18 / 21 against same-session reference mates
17 / 15 / 22 (seed 0: 17 / 15 / 22); `child_evals` 4,619,153 / 981,405 /
56,145,712. No cap, cell or memory split changed. See
`plans/parity/report4.md` and `plans/parity/measurements/plan4/`.

Plan5 footnote: **`P5` closure, product default.** Coverage 3/3, seed 0,
three repeats, every proof accepted by `470m1 check` and `provari check`
(9/9), `D14` timed and untimed counters identical for all three cells.
Candidate proof lengths 17 / 15 / 22 against same-session reference mates
17 / 15 / 22; `child_evals` 3,823,765 / 897,937 / 58,229,418. No cap, cell,
memory split or source changed. See `plans/parity/report5.md` and
`plans/parity/measurements/plan5/`.

Movegen plan2 footnote: **en-passant immediate-explosion fix, product
default.** Coverage 3/3, seed 0, three repeats, protocol `a`, every proof
accepted by `470m1 check` and `provari check` (9/9), `D14` timed and untimed
counters identical for all three cells. Candidate proof lengths 17 / 15 / 19
against same-session reference mates 17 / 15 / 22; `child_evals` 3,823,720 /
897,937 / 54,633,842. The pre-fix binary in the same session reads 1.016 /
0.992 / 1.025, geomean 1.011, with `deep-win` at mate 22; the corrected EP
explosion finds the accepted 19-move proof there. No cap, cell, memory split,
hash, checker or proof format changed. See `plans/movegen/report2.md` and
`plans/movegen/measurements/plan2/`.

Movegen plan3 footnote: **regression row, not an adoption claim.**
Coverage 3/3, seed 0, three repeats, protocol `a`, every proof accepted by
`470MI check` and `provari check` (9/9), `D14` timed and untimed counters
identical. Candidate proof lengths 14 / 18 / 20 against same-session reference
mates 17 / 15 / 22; `child_evals` 3,896,430 / 904,368 / 44,828,946. The native
keys moved the tree (the `core` proof is 14, not 17), but the wall regressed:
factors 1.352 / 1.250 / 1.038, geomean **1.206** against the plan 2 row's
0.972 (per-cell delta +0.371 / +0.272 / +0.080, cross-session, not a factor).
A same-session plan 2 binary reads 0.998 / 1.007 / 0.958, geomean 0.987, so
the loss is the adapter's per-node cost, not host drift or proof export. The
plan's adoption bar (`<= 1.0`) did not hold; no search or eval tuning was
made. See `plans/movegen/report3.md` and
`plans/movegen/measurements/plan3/`.

Movegen plan5 footnote: **`M1` decision row, not a pass.** Measures the tree
adopted in plan 4 (`atomic-movegen` 2.10.0); plan 4 appended no row. Coverage
3/3, seed 0, three repeats, protocol `a`, every proof accepted by `470MI check`
and `provari check` (9/9), `D14` timed and untimed counters identical.
Candidate proof lengths 14 / 18 / 20 against same-session reference mates
17 / 15 / 22; `child_evals` 3,896,430 / 904,368 / 44,828,946. The same-session
plan 2 binary (`470m1`, rebuilt bit-identical from `2f629fd`) reads 1.014 /
1.015 / 0.962, geomean **0.997** (anchor 0.972). Candidate/old is 1.208 / 1.149
/ 0.978, geomean **1.107**: `MD6` is **not held**, and the row is classified as
a regression against the bar, at the pre-recorded crate-led ceiling
(~1.12×). `core` instructions are 8.004e9 against plan 2's 6.569e9; the per-call
`W7` (121.9) and `W8` (215.2) targets are still missed. No search, evaluation,
proof, checker or rules change; the adoption stays (`MD1`). See
`plans/movegen/report5.md` and `plans/movegen/measurements/plan5/`.

Movegen plan7 footnote: **`M12` eval-geometry row, not a pass.** Coverage
3/3, seed 0, three repeats, protocol `a`, every proof accepted by `470MI check`
and `provari check` (9/9), `D14` timed and untimed counters identical.
Candidate proof lengths 14 / 18 / 20 against same-session reference mates
17 / 15 / 22; `child_evals` 3,896,430 / 904,368 / 44,828,946. The same-session
plan 2 binary (`470m1`, rebuilt bit-identical from `2f629fd`) reads 1.031 /
0.978 / 0.955, geomean **0.987** (anchor 0.972). Candidate/old is 1.164 / 1.121
/ 0.937, geomean **1.070** (was 1.107 in plan 5), so `MD6` is still **not
held**. `core` falls 8.0041e9 -> **7.8162e9** instructions (−0.1879e9, −2.35%,
outside both spreads) with identical counters, mate and `.pvr` bytes; gap to
plan 2 is now **1.190×**. No rules, format, checker, search or scoring change.
See `plans/movegen/report7.md` and `plans/movegen/measurements/plan7/`.

Movegen plan10 footnote: **`W10` adoption row, not an `MD6` pass.** Coverage
3/3, seed 0, three repeats, protocol `a`, every proof accepted by `470MI check`
and `provari check` (9/9), `D14` timed and untimed counters identical.
Candidate proof lengths 14 / 18 / 20 against same-session reference mates
17 / 15 / 22; `child_evals` 3,896,430 / 904,368 / 44,828,946. The same-session
plan 2 binary (`470m1`, rebuilt bit-identical from `2f629fd`) reads 0.998 /
1.015 / 0.960, geomean **0.991** (anchor 0.972). Candidate/old is 1.133 / 1.067
/ 0.898, geomean **1.028** (was 1.070 in plan 7), so `MD6` is still **not
held**. The row pins `atomic-movegen` 2.11.0 (`0aaf958`, `W10`) and one
`legality_context_with_state` call; `core` falls 7.8162e9 -> **7.1476e9**
instructions (−0.6686e9, −8.554%) with identical counters, mate and `.pvr`
bytes; gap to plan 2 is now **1.088×**. Host identity is the base binary
sha256 `b7c16c94…`, the platform string and the base `core` reading (the
container's UTS name is not the owner's host label). See
`plans/movegen/report10.md` and `plans/movegen/measurements/plan10/`.

Movegen plan11 footnote: **`unsafe-optimizations` adoption row, not an
`MD6` pass.** Coverage 3/3, seed 0, three repeats, protocol `a`, every proof
accepted by `470MI check` and `provari check` (9/9), `D14` timed and untimed
counters identical. Candidate proof lengths 14 / 18 / 20 against same-session
reference mates 17 / 15 / 22; `child_evals` 3,896,430 / 904,368 / 44,828,946.
The same-session plan 2 binary (`470m1`, rebuilt bit-identical from `2f629fd`)
reads 1.002 / 1.015 / 0.957, geomean **0.991** (anchor 0.972).
Candidate/old is 1.091 / 1.050 / 0.906, geomean **1.012** (was 1.028 in plan
10), so `MD6` is still **not held**. Plan 11 enables `atomic-movegen` 2.11.0's
audited `unsafe-optimizations` feature (`MD9`); `core` falls 7.1476e9 ->
**7.0573e9** instructions (−0.0903e9, −1.263%) with identical counters, mate
and `.pvr` bytes; gap to plan 2 is now **1.074×**. Host identity is the base
binary sha256 `b287d7eb…`, the platform string and the base `core` reading
(the container's UTS name is not the owner's host label). See
`plans/movegen/report11.md` and `plans/movegen/measurements/plan11/`.

Movegen plan12 footnote: **`M8` removal row, not an `MD6` pass.** Coverage
3/3, seed 0, three repeats, protocol `a`, every proof accepted by `470MI check`
and `provari check` (9/9), `D14` timed and untimed counters identical.
Candidate proof lengths 14 / 18 / 20 against same-session reference mates
17 / 15 / 22; `child_evals` 3,896,430 / 904,368 / 44,828,946. The same-session
plan 2 binary (`470m1`, rebuilt bit-identical from `2f629fd`) reads 0.998 /
1.007 / 0.961, geomean **0.988** (anchor 0.972). Candidate/old is 1.118 / 1.052
/ 0.883, geomean **1.013**, so `MD6` is still **not held**. Plan 12 removes
shakmaty from the prover (`M8`): parser, FEN display, value/attack vocabulary,
proof paths and line output are `atomic-movegen`; `src/check.rs` is untouched.
The three `.pvr` files are byte-identical to plans 10/11 and instructions are
parity against the plan 11 product (`core` +0.061%, `easy-win` −0.260%,
`deep-win` −0.162%). Host identity is the plan 11 product binary sha256
`b287d7eb…`, the platform string and the base `core` reading. See
`plans/movegen/report12.md` and `plans/movegen/measurements/plan12/`.

Plan 13 footnote (no row): the export split shows the with/without `--proofs`
delta is the rules layer's walk, not format logic. Walk to walk on `core` the
plan 12 product is **0.770e9** instructions against plan 2's **0.486e9** and
the oracle's **0.492e9** (1.58x / 1.57x). The oracle always walks — `--proofs`
only writes the bytes — so this row is walk-for-walk. Re-derivable work is at
most **0.08e9** and the one byte-identical memo measured is slower; the row
letter is unchanged. See `plans/movegen/report13.md`.

Cell syntax: a **bold number** is a claimed factor (candidate wall / the
row's reference wall, both from the row's own session). `censored` means no claimed win
at the row's cap. A seed fraction (`1/3`, `2/3`) means proved on that many of
seeds 0–2, hence censored and carrying no factor; `not claimed` means the mate
was found but the claim failed the checker protocol (verdict in the row's
note). Walls, `child_evals`, proof lengths and checker verdicts of each row
belong in its footnote or in the plan's `measurements/planN/README.md`.


### Full-feature, matched and guard rows

| Plan | Date | Column | Set | N | TB | Cap | Coverage | Geomean |
| --- | --- | --- | --- | ---: | --- | ---: | ---: | ---: |
| foundation plan1 | 2026-11-24 | `matched-v1` | `strong-matched-v1` (20) | 1 | none | 10 s | 9/20 | **3.104** |
| foundation plan1 | 2026-11-24 | `guard` | `guard` (3) | 1 | none | 10 s | 3/3 | **1.023** |
| guided plan1 | 2026-11-30 | `matched-v1` | `strong-matched-v1` (20) | 1 | none | 10 s | 19/20 | **3.435** |
| guided plan4 | 2026-11-30 | `matched-v1` | `strong-matched-v1` (20) | 1 | none | 10 s | 19/20 | **1.592** |
| guided plan8 | 2026-12-01 | `best-v1` | `strong-best-v1` (24) | 1 | 3-4-5 | 10 s | 15/24 | **2.280** |
| guided plan8 | 2026-12-01 | `goal-v1` | `strong-goal-v1` (20) | 1 | 3-4-5 | 10 s | 15/20 | **2.837** |
| guided plan9 | 2026-12-02 | `best-v1` | `strong-best-v1` (24) | 1 | 3-4-5 | 10 s | 19/24 | **1.5188** |
| guided plan9 | 2026-12-02 | `goal-v1` | `strong-goal-v1` (20) | 1 | 3-4-5 | 10 s | 19/20 | **1.5785** |
| guided plan11 | 2026-12-02 | `goal-v1` | `strong-goal-v1` (20) | 1 | 3-4-5 | 10 s | 19/20 | **1.0664** |
| guided plan14 | 2026-12-03 | `goal-v1` | `strong-goal-v1` (20) | 1 | 3-4-5 | 10 s | 19/20 | **1.5716** |
| guided plan15 | 2026-12-06 | `goal-v1` | `strong-goal-v1` (20) | 1 | 3-4-5 | 10 s | 19/20 | **1.0919** |
| guided plan16 | 2026-12-06 | `goal-v1` | `strong-goal-v1` (20) | 1 | 3-4-5 | 10 s | 19/20 | **1.0698** |
| guided plan19 | 2026-12-07 | `matched-v1` | `strong-matched-v1` (20) | 1 | none | 10 s | 20/20 | **1.1077** |
| guided plan19 | 2026-12-07 | `goal-v1` | `strong-goal-v1` (20) | 1 | 3-4-5 | 10 s | 20/20 | **1.1056** |
| guided plan19 | 2026-12-07 | `guard` | `guard` (3) | 1 | none | 10 s | 3/3 | **0.9326** |
| guided plan20 | 2026-12-07 | `matched-v1` | `strong-matched-v1` (20) | 1 | none | 10 s | 20/20 | **1.0675** |
| guided plan20 | 2026-12-07 | `goal-v1` | `strong-goal-v1` (20) | 1 | 3-4-5 | 10 s | 20/20 | **1.0477** |
| guided plan20 | 2026-12-07 | `guard` | `guard` (3) | 1 | none | 10 s | 3/3 | **0.9228** |
| parallel plan1 | 2026-12-08 | `goal-v1` | `strong-goal-v1` (20) | 1 | 3-4-5 | 10 s | 20/20 | **1.0407** |
| parallel plan1 | 2026-12-08 | `best-v1` | `strong-best-v1` (24) | 1 | 3-4-5 | 10 s | 21/24 | **1.0124** |
| parallel plan2 | 2026-12-08 | `best-v1` | `strong-best-v1` (24) | 1 (ours 4) | 3-4-5 | 10 s | 23/24 | **0.3867** |
| parallel plan2 | 2026-12-08 | `goal-v1` | `strong-goal-v1` (20) | 1 | 3-4-5 | 10 s | 20/20 | **1.0340** |
| parallel plan2 | 2026-12-08 | `matched-v1` | `strong-matched-v1` (20) | 1 | none | 10 s | 20/20 | **1.0374** |
| parallel plan2 | 2026-12-08 | `guard` | `guard` (3) | 1 | none | 10 s | 3/3 | **0.9414** |
| parallel plan3 | 2026-12-08 | `best-v1` | `strong-best-v1` (24) | 1 (ours 8) | 3-4-5 | 10 s | 23/24 | **0.2447** |
| parallel plan3 | 2026-12-08 | `goal-v1` | `strong-goal-v1` (20) | 1 | 3-4-5 | 10 s | 20/20 | **1.0828** |
| parallel plan3 | 2026-12-08 | `guard` | `guard` (3) | 1 | none | 10 s | 3/3 | **0.9427** |
| solo plan4 | 2026-12-09 | `goal-v1` | `strong-goal-v1` (20) | 1 | 3-4-5 | 10 s | 20/20 | **0.9791** |
| solo plan4 | 2026-12-09 | `guard` | `guard` (3) | 1 | none | 10 s | 3/3 | **0.9417** |
| solo plan5 | 2026-12-09 | `best-v1` | `strong-best-v1` (24) | 1 (ours 8) | 3-4-5 | 10 s | 24/24 | **0.2448** |
| solo plan5 | 2026-12-09 | `goal-v1` | `strong-goal-v1` (20) | 1 | 3-4-5 | 10 s | 20/20 | **0.9860** |
| solo plan5 | 2026-12-09 | `guard` | `guard` (3) | 1 | none | 10 s | 3/3 | **0.9439** |
| speed plan1 | 2026-12-09 | `best-v1` | `strong-best-v1` (24) | 1 (ours 8) | 3-4-5 | 10 s | 24/24 | **0.2065** |
| speed plan1 | 2026-12-09 | `goal-v1` | `strong-goal-v1` (20) | 1 | 3-4-5 | 10 s | 20/20 | **0.8866** |
| speed plan1 | 2026-12-09 | `guard` | `guard` (3) | 1 | none | 10 s | 3/3 | **0.8024** |
| tune plan2 | 2026-12-10 | `best-v1` | `strong-best-v1` (24) | 1 (ours 8) | 3-4-5 | 10 s | 24/24 | **0.1908** |
| tune plan2 | 2026-12-10 | `goal-v1` | `strong-goal-v1` (20) | 1 | 3-4-5 | 10 s | 20/20 | **0.7380** |
| tune plan2 | 2026-12-10 | `guard` | `guard` (3) | 1 | none | 10 s | 3/3 | **0.9205** |
| speed plan2 | 2026-12-12 | `best-v1` | `strong-best-v1` (24) | 1 (ours 8) | 3-4-5 | 10 s | 15/24 | **0.2377** |
| speed plan2 | 2026-12-12 | `goal-v1` | `strong-goal-v1` (20) | 1 | 3-4-5 | 10 s | 17/20 | **0.8263** |
| speed plan2 | 2026-12-12 | `guard` | `guard` (3) | 1 | none | 10 s | 3/3 | **1.1021** |
| speed plan6 | 2026-12-13 | `best-v1` | `strong-best-v1` (24) | 1 (ours 8) | 3-4-5 | 10 s | 17/24 | **0.2354** |
| speed plan6 | 2026-12-13 | `goal-v1` | `strong-goal-v1` (20) | 1 | 3-4-5 | 10 s | 18/20 | **0.7345** |
| speed plan6 | 2026-12-13 | `guard` | `guard` (3) | 1 | none | 10 s | 3/3 | **0.9396** |

Foundation plan1 footnote. **Row A (`matched-v1`)**: reference `--guide model`,
one thread, no tablebases; candidate `--guide hand`, same cap and memory;
three interleaved repeats; every candidate claim accepted by `470MI check` and
`provari check` (9/9), every reference proof by `provari check` (9/9). Set
members 25 = `strong` 20 + `held-out` 5; the row measures `strong` only.
Factors 2.392 / 2.576 / 4.801 / 2.162 / 1.634 / 2.457 / 11.119 / 4.089 /
2.291; geomean **3.104**. Censored 8, bounds 1.12–6.35; unstable 3
(`9a8566095b1f`, `ae8763570b09`, `e026f93c8241`; reference spread
67/50/28%), no factor. Candidate lengths 35/18/18/13/17/21/12/20/46 against
reference mates 23/23/18/15/17/21/13/19/32; `child_evals`
57.0M/0.9M/18.0M/1.8M/2.6M/15.7M/17.4M/44.8M/60.0M. **Row B (`guard`)**:
coverage 3/3, both sides `--guide hand`, three repeats, claims 3/3 by both
checkers; factors `core` 1.053, `easy-win` 1.233, `deep-win` 0.825, geomean
**1.023** (`<= 1.05` gate held; cross-session vs movegen plan12's 1.001).
Lengths 14/18/20 against mates 17/15/22; `child_evals` 3,896,430 / 904,368 /
44,828,946. **Goal distance**: `goal-v1` reference (same `N`, 3-4-5
tablebases) proves **20/20** strong cells, every claim accepted by `provari
check` with tablebases; the candidate proves 9/20, so the distance factor is
**2.971** over those 9, with 8 bounds 1.12–6.32 and 3 unstable. `N = 1` by
calibration (`r(1) 10.024`, `r(2) 10.0237`, `r(4) 10.025`; `P = 4`,
`Nmax = 4`), cap 10 s, memory 192 MB. Host identity is the candidate binary
sha256 `25cc08d8…`, the platform string and the `core` reading (the
container's UTS name is not the owner's host label). Completed candidate
searches have identical `nodes`/`child_evals`/`mate` across repeats; the 8
censored searches differ only in the counters at the 10 s wall cut (an
`--evals`-fixed probe is identical). See `plans/foundation/report1.md` and
`plans/foundation/measurements/plan1/`.

Guided plan1 footnote. **Port row, not a speed claim.** The learned guide is
opt-in on both sides: reference `provari prove --guide model --threads 1
--seed 0`, candidate `470MI prove --guide model --seed 0`, same cap and
memory, three interleaved repeats. The candidate stack is the opt-in model
(plan1's pre-registered port row), not the historical matched candidate
`--guide hand`. Coverage **19/20**; the reference proves 20/20. Geomean **3.4348** over the 19 claimed cells; factors in cell-id order
1.948 / 1.625 / 10.401 / 2.224 / 5.006 / 3.488 / 2.373 / 2.041 / 2.103 /
1.177 / 12.739 / 17.901 / 2.333 / 2.005 / 4.057 / 2.069 / 2.232 / 2.538 /
19.574. Censored `1051b3d28a27` (bound 1.5679); no unstable cell (largest
reference spread 10.1%). Candidate/ref mate pairs in the same order 28/23,
37/37, 23/23, 18/18, 13/15, 17/17, 29/25, 17/21, 31/24, 27/35, 11/11, 7/7,
31/31, 37/36, 13/13, 20/19, 24/24, 34/32, 7/7. `child_evals` 15.66M, 31.42M,
0.10M, 1.84M, 0.39M, 0.87M, 11.59M, 3.75M, 22.86M, 30.11M, 0.08M, 0.02M,
31.93M, 47.48M, 0.78M, 8.03M, 19.76M, 28.08M, 0.002M. Every candidate claim
(19/19) was accepted by `470MI check` and `provari check`; every reference
proof (19/19) by `provari check`. **Held-out beside the row, not in its
geomean**: 5/5, geomean **3.3336**, delta −0.1012 vs strong (gate `<= strong
+ 0.15`), every claim accepted. **Guard**: `--guide hand` 3/3, geomean
**0.9443**; counters, mates and `.pvr` bytes identical to the pre-plan
binary; callgrind instructions on `core` +0.17% (298.500M -> 299.018M; `perf`
had no hardware events). **Port stop**: `deep-win` model, seed 0, capped at
10 s, proves in **1.86 s** (1.52 s search), mate 20, both checkers accept.
**Goal distance**: the `goal-v1` reference (same `N`, 3-4-5 tablebases) finds
20/20; the candidate finds 19/20, distance **3.4298** over 19, `1051…` bound
1.5447; no unstable cell. The nine `foundation`-claimed common cells remain
1.95–10.40, above the plan's 1.5 finding line. The port is bit-exact
(`tests/model_parity.rs`) but the inference cost leaves it above the 1.5 port
gate; this is the expected lever finding (L1/L2), not a correctness failure.
Host identity is the candidate binary sha256 `4a740d95…ee4d92`, the platform
string and the `core` reading (the container's UTS name is not the owner's
host label). See `plans/guided/report1.md` and
`plans/guided/measurements/plan1/`.

Guided plan4 footnote. **Edge-cost row, not a search win.** The candidate is
the same opt-in model guide as guided plan1, built with `--features
bundled-data` and run as `--candidate-bundled`: the network and model are
embedded as the reference embeds them, and the candidate argv names no path
and carries no `--data-digest`. Both binaries live on `/tmp` (tmpfs): the
reference by convention, the candidate by copy, because an exec of the 73 MB
bundled binary on the repository's overlay filesystem costs ≈40 ms per run
more (page faults) — that variant reads **2.1441** and is kept as the
finding, not the row. Coverage **19/20**; reference 20/20; geomean **1.5924**
over the 19 claimed cells in cell-id order 1.9962 / 1.5803 / 1.2510 /
1.3762 / 1.3700 / 1.5548 / 2.0989 / 1.4728 / 2.0281 / 1.1170 / 1.2143 /
1.0827 / 2.2549 / 1.9270 / 1.5704 / 1.8240 / 2.1351 / 2.4199 / 1.0081;
censored `1051b3d28a27` (bound 1.6309); no unstable cell. Every candidate
claim (19/19) was accepted by `470MI check` and `provari check`; every
reference proof (19/19) by `provari check`. **Decomposition, same session:**
the candidate's `--evals 1` floor is 5.5 ms (`none`) / 32.3 ms (file, no
digest) / **10.7 ms** (bundled) against the reference's ≈12 ms; a
candidate-only repeat with the file build reads geomean **1.8292**, with the
bundled build **1.5924**. Counters, mates and `.pvr` bytes are plan 3's
exactly (`core` model 15 / 304,690 / 3,929,183; `deep-win` 20 / 610,730 /
8,025,821), so no search trajectory moved. Candidate lengths vs same-session
reference mates 23/28, 37/37, 23/23, 18/18, 15/13, 17/17, 25/29, 21/17,
24/31, 35/27, 11/11, 7/7, 31/31, 36/37, 13/13, 19/20, 24/24, 32/34, 7/7;
`child_evals` in the same order 15.66M, 31.42M, 0.10M, 1.84M, 0.39M, 0.87M,
11.59M, 3.75M, 22.86M, 30.11M, 0.08M, 0.02M, 31.93M, 47.48M, 0.78M, 8.03M,
19.76M, 28.08M, 0.002M. **Held-out, after strong:** 5/5, geomean **1.4607**,
delta **−0.1317** vs strong (gate `<= strong + 0.15`), every claim accepted.
**Guard:** `--guide hand` 3/3, geomean **1.0055**; counters and `.pvr` bytes
identical to the plan 3 tree; callgrind `core` +0.0067%. Host identity is
the candidate binary sha256 `ea18febc…0882`, the platform string and the
`core` reading. See `plans/guided/report4.md` and
`plans/guided/measurements/plan4/`.

Guided plan8 footnote. **The first multi-thread score, and the single-thread
refresh.** Reference-only choice first: the `goal-v1` strong 20 were run
round-robin over five provari configurations at cap 10 s, 192 MB, seed 0,
three repeats at one thread and five above; `choice.json` was written at
**2026-12-01T15:33:01Z**, before any candidate run
([`plans/guided/measurements/plan8/`](plans/guided/measurements/plan8/)).
`h1` proved 14/20, `m1` 20/20, `m1t` 20/20, `m2t` 20/20 with **9 unstable**,
`m4t` 20/20 with **5 unstable** (spread `>= 20%`); the pre-registered limit
is 4, so `m2t` and `m4t` were out before the upward walk and the choice is
**`m1t`** (model, one thread, 3-4-5). Threads did not help provari in the
rule's sense: on the cells not marked unstable, `m2t` read 0.711 and `m4t`
0.474 of `m1t`, but their walls varied by 22–417% and 24–41% on 9 and 5
cells. `m1` (no tablebases) proved 20/20 at 1.0062 × `m1t`, not the 0.95 × a
single-thread swap needs, so `m1t` stays the single-thread reference and no
new decision entry is proposed.

**`best-v1`.** Selected with the chosen `m1t` command over the 193 eligible
cells (same 1/1 under 9.0 s, else 2 of 3): **29 members, 24 strong, 5
held-out**, sha256 `202b225d…861bd40`; 27 joined at 1/1, two at 2 of 3. It
is a superset of `goal-v1`: the four cap-boundary cells `3004d09cef79`,
`9c659792e468`, `ca6a718431cc`, `d5fc1d4aa522` joined on this faster host.
The set is frozen and driver-gated.

**Multi-thread row (`best-v1` strong, 5 interleaved repeats).** Reference
`m1t`; candidate `470MI` defaults (`--guide hand`, one thread, no
tablebases). Coverage **15/24**, geomean **2.2801** over the 15 claimed
cells in cell-id order 2.4174 / 2.8069 / 4.8916 / 2.2810 / 1.6839 / 3.7199 /
2.4269 / 3.4608 / 4.0379 / 1.4266 / 12.3224 / 0.6967 / 2.2893 / 0.6875 /
0.7547; censored 9 with bounds 1.0143–4.9322 (`1051b3d28a27` 1.5983,
`1afa6ba696a7` 2.5469, `3004d09cef79` 1.0547, `8ac94bdaadd9` 2.0259,
`9c659792e468` 1.0143, `b9a7ed7eb368` 3.1531, `ca6a718431cc` 1.2279,
`d5fc1d4aa522` 1.2690, `dd3f89766a40` 4.9322); no unstable cell. Candidate
lengths vs same-session reference mates 35/23, 18/23, 18/18, 13/15, 17/17,
31/19, 21/21, 28/24, 26/28, 7/7, 12/13, 14/15, 46/32, 7/7, 7/11;
`child_evals` 57,049,872 / 904,368 / 17,973,738 / 1,843,561 / 2,597,103 /
59,430,688 / 15,673,008 / 103,524,058 / 22,380,935 / 131,327 / 17,386,638 /
3,896,430 / 60,040,497 / 527 / 127,044. Every candidate claim (15/15) was
accepted by `470MI check` and `provari check`; every reference proof (15/15)
by `provari check` with tablebases. **Held-out, after strong:** 4/5, geomean
**3.5932**, delta **+1.3131** vs strong; `c2bf494a61e0` censored (bound
2.2329); every claim accepted. The row is recorded as measured; `G11` is not
run, so defaults are still `--guide hand`.

**Single-thread refresh (`goal-v1` strong, 3 interleaved repeats, same
session).** Reference `m1t`, candidate defaults: coverage **15/20**, geomean
**2.8373** over 15 claimed cells 2.3536 / 2.8723 / 4.7750 / 2.3669 / 1.6933
/ 6.9946 / 2.4532 / 3.4822 / 2.2655 / 1.4510 / 3.0116 / 12.1334 / 4.1680 /
2.3118 / 0.6947; censored 5 with bounds 1.5254 (`1051b3d28a27`), 2.5987
(`1afa6ba696a7`), 2.0123 (`8ac94bdaadd9`), 2.1675 (`c2bf494a61e0`), 4.9630
(`dd3f89766a40`); no unstable cell. Lengths vs mates 35/23, 18/23, 18/18,
13/15, 17/17, 27/25, 21/21, 28/24, 11/11, 7/7, 28/31, 12/13, 20/19, 46/32,
7/7; `child_evals` 57,049,872 / 904,368 / 17,973,738 / 1,843,561 /
2,597,103 / 97,249,433 / 15,673,008 / 103,524,058 / 548,622 / 131,327 /
114,975,668 / 17,386,638 / 44,828,946 / 60,040,497 / 527. Every claim
(15/15) accepted by both checkers; every reference proof (15/15) by
`provari check` with tablebases. `N = 1`, `P = 4`, cap 10 s, memory 192 MB.
**Guard:** `--guide hand` 3/3, geomean **0.9526**; candidate mates 18/14/20
and `child_evals` 904,368 / 3,896,430 / 44,828,946 identical to the plan
4/plan 6 tree, `.pvr` sha256 `32ffb30d…8684` / `71472321…54b3` /
`50f062de…f5d0`. Host identity is the container UTS name `9e7adb19a83e`, the
platform string and the candidate binary sha256 `cf99c426…c81d`. See
`plans/guided/report8.md` and `plans/guided/measurements/plan8/`.

Guided plan9 footnote. **Default-switch row (`G11`), not a search change.**
The learned guide is the product default (`ProveConfig::default().guide` =
model), so the candidate argv names no guide, seed, model or network. Both
rows use a `/tmp` copy of the release binary built with `--features
bundled-data` (sha256 `081adb77…c3a1`): the data is in the binary and the
default finds it without `data/`. The reference is the `G12` choice `m1t`
(`model`, one thread, 3-4-5). No set, digest, cap or memory changed; the hand
guard is `--guide hand`.

**Multi-thread (`best-v1` strong, 5 interleaved repeats).** Coverage
**19/24**; geomean **1.5188** over the 19 claimed cells in cell-id order
1.7788 / 1.5670 / 1.2230 / 1.3637 / 1.3366 / 1.5531 / 1.5987 / 1.4785 /
1.9563 / 1.1214 / 1.7635 / 1.0726 / 1.9018 / 1.5430 / 1.5436 / 2.1343 /
2.3652 / 1.0375 / 1.2516. Censored 5: `1051b3d28a27` bound 1.6058,
`3004d09cef79` 1.0708, `ca6a718431cc` 1.1385, `d5fc1d4aa522` 1.1609, and
`9c659792e468` with no bound because the reference also missed it
(reference coverage 23/24, not 24/24); no unstable cell. Candidate lengths
vs same-session reference mates 28/23, 37/37, 23/23, 18/18, 13/15, 17/17,
27/19, 17/21, 31/24, 27/35, 27/28, 7/7, 31/31, 13/13, 15/15, 24/24, 34/32,
7/7, 13/11; `child_evals` in the same order 15,660,342 / 31,416,081 /
102,854 / 1,843,794 / 386,576 / 870,476 / 10,682,416 / 3,753,655 /
22,864,604 / 30,110,809 / 4,115,841 / 15,543 / 31,933,575 / 778,764 /
3,929,183 / 19,762,478 / 28,082,237 / 2,947 / 94,300. Every candidate claim
(19/19) was accepted by `470MI check` and `provari check`; every reference
proof (19/19) by `provari check` with tablebases. **Held-out, after strong:**
4/5 claimed, geomean **1.6853**, delta **+0.1665**; `285455b84001` is
unstable (reference spread 103.9%), no factor; the four claimed factors are
2.0907 / 1.2442 / 1.9169 / 1.6177, every claim accepted. The row is
recorded as measured; the default is not flipped back.

**Single-thread (`goal-v1` strong, 3 interleaved repeats).** Coverage
**19/20**; geomean **1.5785** over the 19 claimed cells in cell-id order
1.9828 / 1.5604 / 1.2654 / 1.3582 / 1.3315 / 1.5694 / 2.1062 / 1.4664 /
2.0407 / 1.1205 / 1.1992 / 1.0857 / 1.9414 / 1.9548 / 1.5559 / 1.8088 /
2.1460 / 2.3909 / 1.0432; censored `1051b3d28a27` bound 1.4106; no unstable
cell. Lengths vs mates 28/23, 37/37, 23/23, 18/18, 13/15, 17/17, 29/25,
17/21, 31/24, 27/35, 11/11, 7/7, 31/31, 37/36, 13/13, 20/19, 24/24, 34/32,
7/7; `child_evals` 15,660,342 / 31,416,081 / 102,854 / 1,843,794 / 386,576 /
870,476 / 11,586,871 / 3,753,655 / 22,864,604 / 30,110,809 / 77,439 /
15,543 / 31,933,575 / 47,478,091 / 778,764 / 8,025,821 / 19,762,478 /
28,082,237 / 2,947. Every claim (19/19) accepted by both checkers; every
reference proof (19/19) by `provari check` with tablebases. **Held-out, after
strong:** 5/5, geomean **1.4948**, delta **−0.0837**; factors 1.3452 / 1.5984
/ 1.7837 / 1.5530 / 1.2532, every claim accepted.

**Guard:** `--guide hand` 3/3, geomean **0.9371**; candidate mates 18/14/20,
`child_evals` 904,368 / 3,896,430 / 44,828,946 and `.pvr` sha256
`32ffb30d…8684` / `71472321…54b3` / `50f062de…f5d0`, identical to plan 8's
tree. Three 1-thread default repeats of `core` give identical counters
(304,690 / 3,929,183 / 177,479, mate 15). Host identity is the container UTS
name `5c54c2eda3d3`, the platform string and the candidate binary sha256.
`P = 4`, `N = 1`, cap 10 s, memory 192 MB, seed 0. See
`plans/guided/report9.md` and `plans/guided/measurements/plan9/`.

Guided plan11 footnote. **Kernel row (`G8`), x86_64, not a search change.**
Host: AMD Ryzen 9 5950X (AVX2, no AVX-512), container `fbedf432f84e`, cgroup
quota 4 CPUs; a re-baseline from plan 9's aarch64 host (`PD19`), not
comparable with the 1.5785 row. The candidate adds provari `v0.5.0`'s AVX2
`change_rows`, `products`, `list`, `first_layer` and `later_layers` behind
`is_x86_feature_detected!("avx2")`, with the portable code as the fallback.
It is a `bundled-data` binary (sha256 `5ce0d396…6c9b`) run with no guide
flag; the reference is `m1t`, 3 interleaved repeats. Coverage **19/20**;
geomean **1.0664** over the 19 claimed cells in cell-id order 1.1571 /
0.9934 / 0.9834 / 0.8536 / 0.9070 / 0.9819 / 1.2678 / 0.9254 / 1.2565 /
0.7298 / 0.9485 / 1.0424 / 1.3457 / 1.2526 / 0.9710 / 1.1485 / 1.3211 /
1.4891 / 1.0041; censored `1051b3d28a27` bound 1.0937; no unstable cell.
Lengths vs mates 28/23, 37/37, 23/23, 18/18, 13/15, 17/17, 29/25, 17/21,
31/24, 27/35, 11/11, 7/7, 31/31, 37/36, 13/13, 20/19, 24/24, 34/32, 7/7;
`child_evals` equal plan 9's list cell for cell. Every claim (19/19) was
accepted by both checkers; every reference proof (19/19) by `provari check`
with tablebases. **Same-session re-baseline** (the base binary, sha256
`241e100d…3b33`, same argv): **16/20**, geomean **1.7068**; censored
`1051b3d28a27`, `1afa6ba696a7`, `b9a7ed7eb368`, `c2bf494a61e0`. Candidate /
re-baseline **0.6248** (0.6124 on the 16 common cells). The trees are
equal: 21 cells proved by both binaries have equal counters and `.pvr`
bytes. Time per node, ours / provari's, is 0.95–1.14 per cell (geomean
1.0509; node ratio 1.0147). `core` `instructions:u` is 18.471e9 → 8.628e9.
**Held-out, after strong:** 5/5, geomean **0.9999**, delta −0.0665; base
5/5 at 1.6712. **Guard:** `--guide hand` 3/3, geomean **0.9491**, `.pvr`
sha256 equal to plan 9's. `P = 4`, `N = 1`, cap 10 s, memory 192 MB, seed
0. See `plans/guided/report11.md` and `plans/guided/measurements/plan11/`.

Guided plan14 footnote. **Memo row (`G8`), aarch64 re-baseline, not a
search change.** Host: aarch64 (Apple virtual CPU, 6 cores, cgroup quota 4),
container `1076a72d1e3d`; not plan 14's x86_64 probe host and not plan 13's
container. `PD19` makes this a per-host reading: on the aarch64 ruler plan
9's row was **1.5785** (19/20), and a same-session pre-memo baseline reads
**1.5812**, so the row is **1.5716**, 0.4–0.6% better. Plan 11's x86
**1.0664** row stays in the ledger, not rewritten. Reference `m1t` (model,
one thread, 3-4-5), candidate the `bundled-data` default with the automatic
32 MB memo; 3 interleaved repeats. Coverage **19/20**; geomean **1.5716**
over 19 claimed cells in cell-id order 1.8074 / 1.5097 / 1.3406 / 1.3021 /
1.3882 / 1.5301 / 1.9785 / 1.4320 / 1.9603 / 1.0083 / 1.3319 / 1.3484 /
2.1751 / 1.8783 / 1.5355 / 1.7377 / 2.0685 / 2.0177 / 1.1613; censored
`1051b3d28a27` bound 1.5375; no unstable cell. Lengths vs mates 28/23, 37/37,
23/23, 18/18, 13/15, 17/17, 29/25, 17/21, 31/24, 27/35, 11/11, 7/7, 31/31,
37/36, 13/13, 20/19, 24/24, 34/32, 7/7; `child_evals` 15.66M / 31.42M /
0.10M / 1.84M / 0.39M / 0.87M / 11.59M / 3.75M / 22.86M / 30.11M / 0.08M /
0.02M / 31.93M / 47.48M / 0.78M / 8.03M / 19.76M / 28.08M / 0.002M. Every
claim (19/19) was accepted by both checkers; every reference proof (19/19)
by `provari check` with tablebases. **Held-out, after strong:** 5/5, geomean
**1.4494**, delta −0.1222; every claim accepted. **Guard:** `--guide hand`
3/3, geomean **0.9381**; counters and `.pvr` bytes equal to the baseline on
the five gate cells. **Memo:** the four-cell wall, baseline `git archive
HEAD` against the auto 32 MB memo, is 1.0448 / 0.9565 / 0.9696 / 0.9439
(`18985` / `1afa` / `core` / `db6a`), geomean **0.9779**, with identical
counters; callgrind `Ir` (perf has no `instructions:u` on this container) is
0.9662 / 0.9581 / 0.9640 / 0.9552 per node, all four lower. The auto split
at 10 s is table 128 / proofs 32 / memo 32 MB, proofs still above
`proofs_needed` 15 MB. The milestone is not reached on either ruler.
`P = 4`, `N = 1`, cap 10 s, memory 192 MB, seed 0.
See `plans/guided/report14.md` and `plans/guided/measurements/plan14/`.

Guided plan15 footnote. **NEON/dotprod guide kernels (`G8`), aarch64
re-baseline, not a search change.** Host: aarch64 Apple M1, 8 cores, cgroup
quota 4; both sides pinned to Firestorm CPU 4. The plan's readback was
1.5716; this session's same-reference pre-NEON baseline row reads **1.3869**
(18/20), so the reference is re-read on this host and build. Reference `m1t`
(model, one thread, 3-4-5), candidate the `bundled-data` default; 3
interleaved repeats. Coverage **19/20**; geomean **1.0919** over 19 claimed
cells in cell-id order 1.1505 / 0.9879 / 1.0291 / 0.8458 / 0.9435 / 1.0077 /
1.2852 / 0.9260 / 1.2822 / 0.7299 / 1.1145 / 1.1566 / 1.3476 / 1.2424 /
0.9836 / 1.1493 / 1.3502 / 1.4943 / 1.0303; censored `1051b3d28a27` bound
1.1069; no unstable cell. Lengths vs mates 28/23, 37/37, 23/23, 18/18, 13/15,
17/17, 29/25, 17/21, 31/24, 27/35, 11/11, 7/7, 31/31, 37/36, 13/13, 20/19,
24/24, 34/32, 7/7; `child_evals` 15.66M / 31.42M / 0.10M / 1.84M / 0.39M /
0.87M / 11.59M / 3.75M / 22.86M / 30.11M / 0.08M / 0.02M / 31.93M / 47.48M /
0.78M / 8.03M / 19.76M / 28.08M / 0.002M. Every claim (19/19) was accepted by
both checkers; every reference proof (19/19) by `provari check` with
tablebases. The same-session pre-NEON baseline row is **1.3869** (18/20); on
the 18 common claimed cells the candidate row is **0.7816** of it. **Held-out,
after strong:** 5/5, geomean **1.0064**, delta −0.0855; every claim accepted.
**Guard:** `--guide hand` 3/3, geomean **0.9526**; candidate vs baseline 3/3,
geomean **0.9989** with identical counters, and the 100M-eval hand pass has
identical `.pvr` sha256. **Mechanism:** the four-cell wall, baseline `git
archive HEAD` against the NEON candidate, is 0.7094 / 0.7301 / 0.7525 /
0.7465 (`18985` / `1afa` / `core` / `db6a`), geomean **0.7344**, counters
identical; `perf` `instructions:u` per node is 0.8272 / 0.8310 / 0.8337 /
0.8226 and `cycles:u` 0.7588 / 0.7755 / 0.7793 / 0.7623, all four lower;
callgrind `Ir` is 0.8273 / 0.8310 / 0.8337 / 0.8226. The `core` census puts
the guide at 32.3% of `Ir` before (dense stacks 21.9%) and 15.7% after (dense
6.1%). `P = 4`, `N = 1`, cap 10 s, memory 192 MB, seed 0.
See `plans/guided/report15.md` and `plans/guided/measurements/plan15/`.

Guided plan16 footnote. **Memo row (`G8`), aarch64, not a search change.**
The learned guide's automatic memo falls from 32 MB to 1 MB when the proof
share has a surplus, else 0; `--memo` keeps its explicit override. Host
`f2b6c2efbcae`, the same aarch64 M1 as plan15, so the comparison is the
1.0919 row and no re-baseline is needed. Reference `m1t` (model, one thread,
3-4-5), candidate the `bundled-data` default with the 1 MB memo; 3
interleaved repeats. Coverage **19/20**; geomean **1.0698** over the 19
claimed cells in cell-id order 1.1354 / 0.9762 / 1.0184 / 0.8288 / 0.9139 /
0.9906 / 1.2598 / 0.9013 / 1.2553 / 0.7127 / 1.0128 / 1.1250 / 1.3257 /
1.2200 / 0.9691 / 1.1291 / 1.3248 / 1.4821 / 1.0582; censored
`1051b3d28a27` bound 1.1091; no unstable cell. Lengths vs mates 28/23, 37/37,
23/23, 18/18, 13/15, 17/17, 29/25, 17/21, 31/24, 27/35, 11/11, 7/7, 31/31,
37/36, 13/13, 20/19, 24/24, 34/32, 7/7; `child_evals` 15.66M / 31.42M /
0.10M / 1.84M / 0.39M / 0.87M / 11.59M / 3.75M / 22.86M / 30.11M / 0.08M /
0.02M / 31.93M / 47.48M / 0.78M / 8.03M / 19.76M / 28.08M / 0.002M. Every
claim (19/19) was accepted by both checkers; every reference proof (19/19)
by `provari check` with tablebases. **Held-out, after strong:** 5/5, geomean
**0.9872**, delta −0.0826; every claim accepted. **Guard:** `--guide hand`
3/3, geomean **0.9542**; candidate vs baseline 3/3 with identical counters
(`core` 1.005, `db6a` 1.000; the 0.12 s `1eb` cell is bimodal and lifts the
geomean to 1.0698). **Memo:** `--memo 1` against `--memo 32` on the four
cells is geomean **0.9643**, trees identical; the size sweep puts 1 MB at
**0.9982** of 0 MB. The four-cell wall, baseline `git archive HEAD` against
the candidate, is 0.9767 / 0.9882 / 0.9842 / 0.9808 (`18985` / `1afa` /
`core` / `db6a`), geomean **0.9825**, counters identical; per node,
`instructions:u` is 1.0083, `cycles:u` **0.9798** (all four fall) and
callgrind `Ir` 1.0002. **Table finding, not adopted:** a forced 144 MB table
cuts `1afa` model nodes 2.396M -> 1.884M and its wall 5.37 -> 4.18 s, but
moves hand `db6a` nodes 3.553M -> 3.670M; the table lever needs its own plan
and guard. `P = 4`, `N = 1`, cap 10 s, memory 192 MB, seed 0.
See `plans/guided/report16.md` and `plans/guided/measurements/plan16/`.

Guided plan19 footnote. **Re-baseline row (`G8`), macOS VM, not a product
change.** Host: aarch64 Apple Virtualization VM on a macOS host (Apple CPU,
`asimddp`/`i8mm`/`bf16`/`sme2`, 6 cores, cgroup quota 4, **4 KB pages**, THP
`madvise`, 2 MB huge pages), container `c4e248ae7528`, one process pinned to
CPU 1. This is not plans 15–18's M1 container; `PD19` makes the row a
per-host reading, so the 1.0698 M1 row is not comparable. The source is plan
16's tree (later commits add tests only). Reference `m1t` (model, one thread,
3-4-5), candidate the `bundled-data` default, 3 interleaved repeats. **Host
resolution:** an A/A of the base binary against itself over the `goal-v1`
strong 20, 5 repeats, reads **0.9996** with no unstable cell, so this host
resolves a 1% lever. **`goal-v1` strong:** coverage **20/20**; geomean
**1.1056** over all 20 cells in cell-id order 1.1170 / 1.1171 / 0.9519 /
1.1673 / 0.8397 / 0.9344 / 0.9849 / 1.2317 / 0.9039 / 1.2435 / 0.7000 /
1.1333 / 1.2984 / 1.3163 / 1.2138 / 0.9937 / 1.1432 / 1.2891 / 1.4685 /
1.4196; no unstable cell, no censored cell (`1051b3d28a27` is proved here in
7.07 s). Lengths vs same-session reference mates 37/32, 28/23, 37/37, 23/23,
18/18, 13/15, 17/17, 29/25, 17/21, 31/24, 27/35, 11/11, 7/7, 31/31, 37/36,
13/13, 20/19, 24/24, 34/32, 7/7; `child_evals` 61,951,078 / 15,660,342 /
31,416,081 / 102,854 / 1,843,794 / 386,576 / 870,476 / 11,586,871 /
3,753,655 / 22,864,604 / 30,110,809 / 77,439 / 15,543 / 31,933,575 /
47,478,091 / 778,764 / 8,025,821 / 19,762,478 / 28,082,237 / 2,947. Every
claim (20/20) accepted by both checkers; every reference proof (20/20) by
`provari check` with tablebases. **Held-out, after strong:** 5/5, geomean
**1.0235**, delta −0.0821 vs strong, every claim accepted. **`matched-v1`
strong:** **1.1077**, 20/20, claims 20/20; its held-out 5 read **1.0171**,
5/5. **Guard:** `--guide hand` 3/3, geomean **0.9326** (`core` 0.9915,
`1eb` 1.0147, `db6a` 0.8063), candidate lengths 18/14/20 against mates
15/17/22, `child_evals` 904,368 / 3,896,430 / 44,828,946, claims 3/3.
**Determinism:** three repeats of model `core`/`18985` and hand `core` are
identical in counters and `.pvr` bytes, and all 47 searches comparable with
plan 16 have its `nodes`, `child_evals` and `mate`. **Diagnostics, no row:**
`c144` (144/47/1) has no short-search stall on this 4 KB-page host (`4445`
median ratio 1.0145, no cell with 2 of 10 runs 20 ms over base's maximum);
base's system-time share is 8–66% on the seven short cells, and the 192 MB
allocation costs 4.5–5.4 ms over `--memory 1` at one eval; the node census
puts more log node excess in longer proofs (0.742) than wider trees (0.412),
and removing the longer class's excess reads 1.0654. Host identity is the
candidate binary sha256 `23645d63…bd0ff7`, the platform string and the
`core` reading. See `plans/guided/report19.md` and
`plans/guided/measurements/plan19/`.

Guided plan20 footnote. **Mapped-pages row (`G8`), macOS VM, a product
change.** Same host, container, kernel and page size as plan 19 (`PD19`); the
source adds `Pages<T>`: one anonymous `mmap` per large table with
`MAP_NORESERVE`, huge-page advice before the first write and `munmap` on
drop, plus a sealed `Zeroed` marker for `Cluster`, `Entry` and `u64`. The
eager `Vec` path remains on other hosts and on a failed mapping, so the
error path is unchanged. Option A (`alloc_zeroed` + `Vec::from_raw_parts`)
failed gate 6: Rust only uses the lazy `calloc` path up to alignment 16, and
`Cluster` is `align(64)`, so it zeroed 128 MB itself (2.68/1.87 ms,
571/401 minor faults over `--memory 1`). The mapped binary reads
**−0.005/0.136 ms** and **24.5/200 faults** on `4445`/`e026`, against base's
4.83/4.60 ms and 1,321/1,584 faults. **Tree:** model `core`/`18985` and hand
`core` repeat identically with logging and proofs on and off, and all **48**
searches plan 19 completed equal its `gate4.json` `nodes`, `child_evals` and
`mate`; guard `.pvr` bytes equal base. **Host resolution:** two A/A passes,
**1.0042** (18/20, 2 unstable) and **0.9998** (19/20, 1 unstable); the first
is 0.0002 over the 0.004 bar, the second inside. **Wall A/B:** base against
mapped, `goal-v1` strong, 5 interleaved repeats, **0.9381**, 20/20 claimed,
no unstable. **`goal-v1` strong:** coverage **20/20**; geomean **1.0477**
over 20 cells in cell-id order 1.1138 / 1.1068 / 0.9654 / 0.9792 / 0.8112 /
0.9037 / 0.9677 / 1.2382 / 0.8904 / 1.2392 / 0.7045 / 0.9898 / 1.0407 /
1.3059 / 1.2116 / 0.9587 / 1.1131 / 1.3098 / 1.4524 / 0.9646; lengths vs
same-session reference mates 37/32, 28/23, 37/37, 23/23, 18/18, 13/15, 17/17,
29/25, 17/21, 31/24, 27/35, 11/11, 7/7, 31/31, 37/36, 13/13, 20/19, 24/24,
34/32, 7/7; `child_evals` 61,951,078 / 15,660,342 / 31,416,081 / 102,854 /
1,843,794 / 386,576 / 870,476 / 11,586,871 / 3,753,655 / 22,864,604 /
30,110,809 / 77,439 / 15,543 / 31,933,575 / 47,478,091 / 778,764 /
8,025,821 / 19,762,478 / 28,082,237 / 2,947. Every claim (20/20) accepted by
both checkers; every reference proof by `provari check` with tablebases.
**Held-out, after strong:** goal 5/5, **0.9681**, delta −0.0796; matched 5/5,
**0.9881**, delta −0.0794. **`matched-v1` strong:** **1.0675**, 20/20, same
lengths and counters, claims 20/20. **Guard:** `--guide hand` 3/3, geomean
**0.9228** (`1eb` 0.9807, `core` 0.9882, `db6a` 0.8109), lengths 18/14/20
against mates 15/17/22, counters and `.pvr` bytes equal base, claims 3/3.
The memo keeps its eager 1 MB path. Host identity is the candidate binary
sha256 `0a0969a7…d2318d`, the platform string and the `core` reading. See
`plans/guided/report20.md` and `plans/guided/measurements/plan20/`.

Parallel plan1 footnote. **Re-baseline before threads, 4-core VM.**
Container `60c38d6404a7`, aarch64 Apple VM, 4 KB pages, cgroup quota 4, no
PMU; driver and both sides under `taskset -c 1`; candidate `pre`
(`86c003a`, sha256 `0a0969a7…d2318d`, the plan 20 binary), defaults,
`bundled-data`. **`goal-v1` strong, 3 repeats:** **1.0407**, 20/20, factors
in cell-id order 1.1365 / 1.1372 / 0.9799 / 0.9317 / 0.8515 / 0.8935 /
0.9566 / 1.2359 / 0.9157 / 1.2606 / 0.7048 / 0.9400 / 0.8851 / 1.3320 /
1.2475 / 0.9621 / 1.1346 / 1.3447 / 1.5043 / 0.8427; lengths and
`child_evals` equal plan 20's. **`best-v1` strong, 5 repeats:** **1.0124**
over 21 cells; ours censored on `3004`, `9c65`, `ca6a` (the reference proves
all 24); lengths vs mates `62e7` 27/19, `acb4` 27/28, `core` 15/15, `d5fc`
38/37, `faee` 13/11, the rest as `goal-v1`. Claims 20/20 and 21/21 by both
checkers; reference proofs by `provari check` with tablebases. The opt-in
`--threads 4` readings (no row, rule 4) are in `plans/parallel/report1.md`
and `plans/parallel/measurements/plan1/`.

Parallel plan2 footnote. **All cores by default, 4-core VM.** Same host
class as plan 1; candidate `final` (this plan's worktree, sha256
`64012768…7c5189`), `bundled-data`, defaults; `--threads 1` tree equal to
plan 1's (`tree-v1` 48/48, guard `.pvr` bytes equal). **`best-v1` strong,
5 repeats, driver and both sides under `taskset -c 0-3`, candidate with no
`--threads` (effective 4 in every run):** **0.3867** over 23 cells; factors
in cell-id order 0.3278 / 0.3016 / 0.3098 / 0.6061 / 0.3826 / 0.3274 /
0.4271 / 0.3817 / 0.3274 / 0.3079 / 0.3482 / 0.3134 / — / 0.3627 / 0.7965 /
0.2945 / 0.4296 / 0.3134 / 0.3209 / 0.3181 / 0.3515 / 0.4034 / 0.7975 /
0.5865; `9c65` censored on the reference side (4 of 5), ours 5/5; lengths
vs mates `1051` 34/32, `1898` 22/23, `1afa` 34/37, `1eb8` 14/23, `3f93`
17/18, `4445` 13/15, `4610` 15/17, `62e7` 28/19, `8896` 21/24, `8ac9` 40/35,
`acb4` 31/28, `b9a7` 25/31, `ca6a` 33/29, `core` 12/15, `d5fc` 35/37, `dd3f`
26/24, `dfc0` 30/32, `faee` 13/11, the rest equal. Claims 23/23 by both
checkers; the reference's `3004` claim run hit the cap (no proof, none
rejected). Held-out **0.4112**, 5/5. **One-thread rows, `taskset -c 1`,
`--candidate-threads 1` (effective 1 in every run):** `goal-v1` strong
**1.0340** (factors 1.1469 / 1.1437 / 0.9949 / 0.8954 / 0.8215 / 0.8812 /
0.9595 / 1.2783 / 0.9158 / 1.2568 / 0.7272 / 0.8782 / 0.8511 / 1.3148 /
1.2241 / 0.9531 / 1.1454 / 1.3288 / 1.4721 / 0.8757; lengths and
`child_evals` equal plan 1's), held-out 0.9392 (5/5); `matched-v1` strong
**1.0374**; guard **0.9414** (`core` 1.0142, `easy-win` 1.0121, `deep-win`
0.8128). Claims accepted by both checkers in every row. See
`plans/parallel/report2.md` and `plans/parallel/measurements/plan2/`.

Parallel plan3 footnote. **8-core VM re-baseline (`PD19`), closure.**
aarch64 Apple VM, 8 CPUs, quota 8, `available_parallelism` 8; candidate
`final` built from `c344687`, sha256 `64012768…7c5189`, the same digest as
plan 2's; `--threads 1` tree equal to plan 2's (`tree-v1` 48/48, guard
`.pvr` bytes equal). **`best-v1` strong, 5 repeats, unpinned, candidate
with no `--threads` (effective 8 in every run; table 72 MB, memo 0):**
**0.2447** over 23 cells; factors in cell-id order 0.1841 / 0.1836 /
0.1826 / 0.5517 / 0.2041 / 0.2165 / 0.345 / 0.2784 / 0.2053 / 0.1831 /
0.1995 / 0.1676 / 0.1732 / 0.2741 / 0.8699 / 0.1791 / 0.3033 / 0.1768 /
0.1894 / 0.2192 / 0.227 / 0.2531 / — / 0.5054; `e026` unstable on the
reference (spread 24%); both sides 24/24 in 5 of 5 runs; lengths vs mates
`1051` 34/32, `1afa` 34/37, `1eb8` 14/23, `3004` 27/25, `4445` 14/15,
`4610` 15/17, `62e7` 21/19, `69b3` 17/21, `8ac9` 30/35, `b9a7` 26/31,
`ca6a` 31/29, `core` 12/15, `d5fc` 34/37, `dd3f` 26/24, `dfc0` 34/32,
`faee` 13/11, the rest equal. Claims 23/23 by both checkers. Held-out
**0.2981**, 5/5. **One-thread rows, `taskset -c 1`, `--candidate-threads
1`:** `goal-v1` strong **1.0828** (factors 1.1398 / 1.1344 / 0.9814 /
1.0115 / 0.8079 / 0.933 / 1.0015 / 1.2501 / 0.9149 / 1.2707 / 0.7212 /
1.0995 / 1.1654 / 1.3283 / 1.2259 / 0.9851 / 1.1389 / 1.2945 / 1.502 /
1.0619; lengths, nodes and `child_evals` equal plan 2's on both sides; the
12 cells of 0.5 s or more 1.1396, plan 2 1.1442; the 7 under 0.2 s 1.0344,
plan 2 0.8984: a per-run fixed cost, not the search), held-out 0.9912
(5/5); guard **0.9427** (`core` 1.0142, `easy-win` 1.0, `deep-win`
0.8261). `matched-v1` not re-read. Claims accepted by both checkers in
every row. See `plans/parallel/report3.md` and
`plans/parallel/measurements/plan3/`.

Solo plan4 footnote. **The guide's tables read in place, copied after
100 ms** (adopted on owner question 12). Same 8-core VM as parallel plan 3;
candidate `final`, the worktree with `solo/measurements/plan3/mixed.patch`,
sha256 `a7844942…591c447e`; one-thread counters and `.pvr` bytes equal
`64012768…`'s on all 20 cells. **`goal-v1` strong, `taskset -c 1`,
`--candidate-threads 1`, 3 repeats:** **0.9791** (factors 1.1278 / 1.1374 /
0.9695 / 0.836 / 0.821 / 0.8798 / 1.0094 / 1.2675 / 0.9157 / 1.2484 /
0.7186 / 0.7653 / 0.6446 / 1.3282 / 1.2265 / 0.9345 / 1.1354 / 1.322 /
1.4721 / 0.5; our mates, nodes and `child_evals` equal parallel plan 3's;
the 12 cells of 0.5 s or more there 1.1369, was 1.1396; the 7 under 0.2 s
0.7771, was 1.0344), held-out 0.9424 (5/5); guard **0.9417** (`core`
1.0057, `easy-win` 1.0039, `deep-win` 0.8272). The multi-thread line was
not re-read. Claims accepted by both checkers in every row. See
`plans/solo/report4.md` and `plans/solo/measurements/plan4/`.

Solo plan5 footnote. **Closure re-read, no product change.** Same 8-core
VM; candidate `close` = `build_bin.sh close HEAD`, sha256 `a7844942…591c447e`,
plan 4's `final`; `tree-v1` 48/48, guard repeats identical. **`goal-v1`
strong, `taskset -c 1`, `--candidate-threads 1`, 3 repeats:** **0.9860**
(factors 1.1259 / 1.1347 / 0.9874 / 0.8275 / 0.8514 / 0.8556 / 1.0346 /
1.2426 / 0.9274 / 1.2394 / 0.7189 / 0.8301 / 0.6822 / 1.3121 / 1.2255 /
0.9533 / 1.1399 / 1.3555 / 1.4582 / 0.4775; our mates, nodes and
`child_evals` equal plan 4's on every cell; plan 4's 12 cells of 0.5 s or
more 1.1375, was 1.1369; its 7 under 0.2 s 0.7881, was 0.7771; long band
node ratio 1.0804, time per node 1.0752), held-out 0.9407 (5/5); guard
**0.9439** (`core` 1.018, `easy-win` 1.0026, `deep-win` 0.8239).
**`best-v1` strong, 5 repeats, unpinned, candidate with no `--threads`
(effective 8):** **0.2448** over 24 (factors 0.196 / 1.225 / 0.1816 /
0.3992 / 0.2234 / 0.2034 / 0.2679 / 0.2441 / 0.2013 / 0.1879 / 0.2007 /
0.1453 / 0.1515 / 0.2427 / 0.4331 / 0.1821 / 0.2599 / 0.1745 / 0.1898 /
0.193 / 0.2206 / 0.243 / 0.4273 / 0.3398; no unstable cell); `18985` reads
1.225 from three of five runs in its threaded tail (2.2–2.8 s; `PD24`),
0.2282 over the other 23; a 30-run diagnostic per program puts the tail
at 4/30 runs over 1 s on `close` and 3/30 plus one stall on `64012768…`.
Held-out **0.2420**, 5/5. Claims accepted by both checkers in every row
(57 ours, 57 provari's). See `plans/solo/report5.md` and
`plans/solo/measurements/plan5/`.

Speed plan1 footnote. **Profile-guided build, same search** (V1 adopted).
Same 8-core VM shape in a new container (`930c8996c999`; provari's
medians within 0.4% of solo plan 5's); candidate `pgo` = `make release`
with `pgo/aarch64.profdata` (`fe2816bd…`), sha256 `657ec343…5085027fa020`;
`tree-v1` 48/48, counters, mates and `.pvr` bytes equal `close`'s
(`a7844942…`). **`goal-v1` strong, `taskset -c 1`, `--candidate-threads
1`, 3 repeats:** **0.8866** (factors 1.0313 / 1.0259 / 0.8794 / 0.7239 /
0.7742 / 0.7665 / 0.9362 / 1.142 / 0.8281 / 1.1498 / 0.6412 / 0.7269 /
0.5797 / 1.2135 / 1.097 / 0.8465 / 1.0192 / 1.1984 / 1.3037 / 0.4567;
short 0.7027 (7), long 1.0472 (11) = node ratio 1.0804 × time per node
0.9722), held-out 0.8400 (5/5); guard **0.8024** (`core` 0.8616,
`easy-win` 0.8545, `deep-win` 0.7018). **`best-v1` strong, 5 repeats,
unpinned, effective 8 threads:** **0.2065** over 24 (factors 0.1589 /
0.1559 / 0.1638 / 0.3333 / 0.1958 / 0.1981 / 0.2422 / 0.2253 / 0.1818 /
0.1643 / 0.1921 / 0.166 / 0.1498 / 0.2188 / 0.3776 / 0.1727 / 0.2318 /
0.1707 / 0.175 / 0.1787 / 0.2031 / 0.2161 / 0.3643 / 0.3134; no unstable
cell); `18985` 0.1559 with no run in its threaded tail, 0.2090 over the
other 23. Claims accepted by both checkers in every row (52 ours, 52
provari's). See `plans/speed/report1.md` and
`plans/speed/measurements/plan1/`.

Tune plan2 footnote. **`EF_B` 5 → 8, a new search** (`tree-v2`). Same
8-core VM and container as speed plan1 (`930c8996c999`); candidate `ef` =
`make release` with `EF_B` 8 and a re-trained `pgo/aarch64.profdata`
(`146acf88…`), sha256 `225d68bc…c33631f`; `tree-v1` 0/48, `tree-v2` 48/48.
**`goal-v1` strong, `taskset -c 1`, `--candidate-threads 1`, 3 repeats:**
**0.7380** (factors 0.6047 / 0.8953 / 0.7853 / 0.7127 / 0.9107 / 0.3752 /
0.7532 / 0.8236 / 0.8043 / 0.7572 / 0.9557 / 0.6103 / 0.587 / 0.8555 /
1.0882 / 0.6335 / 0.881 / 0.8117 / 0.8865 / 0.4583; short 0.5757 (7),
long 0.8414 (11) = node ratio 0.8764 × time per node 0.9622), held-out
0.8452 (5/5); guard **0.9205** (`core` 0.8941, `easy-win` 1.0291,
`deep-win` 0.8476). **`best-v1` strong, 5 repeats, unpinned, effective 8
threads:** **0.1908** over 24 (factors 0.1263 / 0.1366 / 0.1252 / 0.3248 /
0.2184 / 0.1707 / 0.1497 / 0.244 / 0.1882 / 0.1367 / 0.1477 / 0.1464 /
0.1243 / 0.2424 / 0.4265 / 0.1383 / 0.2071 / 0.1614 / 0.1983 / 0.2219 /
0.1636 / 0.2086 / 0.3577 / 0.3179; no unstable cell); `18985` 0.1366,
0.1936 over the other 23; held-out 0.2218 (5/5). Claims accepted by both
checkers in every row (57 ours, 57 provari's); stress 87/87. See
`plans/tune/report2.md` and `plans/tune/measurements/plan2/`.

Speed plan2 footnote. **Re-baseline on the CPU-4 host; V2 negative.**
Host `0aa5dec9aa8f` (aarch64, 8 CPUs: 0–3 Icestorm, 4–7 Firestorm, 16 KB
pages), CPU 4 for the one-thread rows, `0-7` for the defaults rows;
candidate `make release` on `pgo/aarch64.profdata` (`146acf88…`), sha256
`f803b6aa…c2d8a2`, 0 mismatch warnings; `tree-v2` 48/48. **`goal-v1`
strong, `--threads 1`, 3 repeats:** **0.8263** over 17 claimed (factors
0.6826 / 0.9956 / 0.8659 / 0.9897 / 0.3618 / 0.8297 / 0.9062 / 0.884 /
0.8422 / 1.0634 / 0.468 / 0.9294 / 1.2366 / 0.6686 / 0.9814 / 0.8921 /
0.9889; short 0.5536 (4), mid 0.9897 (1), long **0.9303** (12) = node
ratio 0.878 × time per node 1.0695); 3 short cells unstable (`1eb8`,
`9a85`, `e026`; reference spread 27–50%), so 17/20 claimed, 20/20 found.
Held-out **0.9822** (4/5, `faee` unstable; long 1.0986). Guard **1.1021**
(`1eb8` 1.2406, `core` 1.0575, `db6a` 1.0204), above the 1.05 target on
this host. **`best-v1` strong, defaults, 5 repeats, effective 8 threads:**
**0.2377** over 15 claimed (factors 0.1821 / 0.1807 / 0.1793 / 0.2489 /
0.2125 / 0.3261 / 0.2779 / 0.2026 / 0.2066 / 0.2342 / 0.3276 / 0.2124 /
0.2978 / 0.2428 / 0.3126; long 0.2328 (12)); 4 cells censored because
provari `m1t` capped (`3004`, `9c65`, `ca6a`, `d5fc`), 5 unstable; our
side found 24/24. Goal held-out **0.2787** (4/5, `9a85` unstable).
`18985` 0.1807, 0.2424 over the other 14. Claims accepted by both checkers
in every row (43 each side). V2's `change_rows` gap did not reproduce:
self +0.0078/0.0007 us/node on `dfc0`/`1051` (0.33%/0.03% of node time),
calls 2.785/3.033 per node and 4.269/4.328 rows per call, below the 2%
bar, so no candidate and no A/A. See `plans/speed/report2.md` and
`plans/speed/measurements/plan2/`.

Speed plan4 footnote. **Profile refresh (V7) adopted; same search.** Host
`0aa5dec9aa8f` (aarch64, 8 CPUs: 0–3 Icestorm, 4–7 Firestorm, 16 KB pages),
CPU 4 for the one-thread rows, `0-7` for the defaults rows. The committed
profile was stale (`146acf88…`, trained at `8e5134c`, dirty 10, rustc
1.100.0); a retrain on HEAD `483b30e` with the unchanged `pgo/train.json`
(`c110f844…`, 10 runs, rustc 1.100.1, LLVM 23.1.5) gives `52cd23a5…`, now
in `pgo/`. Baseline `f803b6aa…c2d8a2` (same session, reproduces speed plan
2), candidate `01343361…fd2c32`, 0 mismatch warnings; `tree-v2` 48/48 both;
19/19 `.pvr` bytes equal and both checkers accept. **A/B, CPU 4:** long band
12 cells × 20 repeats **0.9060** (worst cell 0.9125; every counter
identical); short 4 cells × 5 **0.9685** (`ae87` unstable); hand guard
candidate/old **0.8703**. **`goal-v1` strong, `--threads 1`, 3 repeats:**
**0.7551** over 17 claimed (factors 0.6194 / 0.9013 / 0.7851 / 0.9056 /
0.3380 / 0.7684 / 0.8214 / 0.8006 / 0.7710 / 0.9575 / 0.4615 / 0.8431 /
1.1114 / 0.6061 / 0.8843 / 0.8145 / 0.8929; short 0.5192 (4), mid 0.9056
(1), long **0.8427** (12) = node ratio 0.878 × time per node 1.0697 ->
0.9682); `1eb8`, `9a85`, `e026` unstable, 20/20 found. Same-session old row
**0.7828** (19 claimed; 0.8280 on the 17 common cells; the previous booked
row was 0.8263). Held-out **0.8932**
(4/5, `faee` unstable; bar strong + 0.15 = 0.9051). Guard **0.9549**
(`1eb8` 1.0690, `core` 0.9281, `db6a` 0.8777), below the 1.05 target; the
5-repeat diagnostic reads 0.9396. **`best-v1` strong, defaults, 5 repeats,
effective 8 threads:** **0.2404** over 17 claimed (factors 0.1767 / 0.1829 /
0.1674 / 0.2679 / 0.2210 / 0.2715 / 0.2512 / 0.2060 / 0.1986 / 0.2103 /
0.3136 / 0.4885 / 0.1980 / 0.2893 / 0.2805 / 0.2199 / 0.2947; long 0.2205
(12)); 4 cells censored because provari `m1t` capped (`3004`, `9c65`,
`ca6a`, `d5fc`), 3 unstable; our side found 24/24 with no stalls; old row
**0.2471** (15/24), and on the 15 common cells 0.2471 -> 0.2306 (the
previous booked row was 0.2377). Claims
accepted by both checkers in every row. `make release` on the adopted
profile reproduces `01343361…`. See `plans/speed/report4.md` and
`plans/speed/measurements/plan4/`.

Speed plan6 footnote. **`atomic-movegen` 2.11.1 adopted (`W11`); same search.**
Host `0aa5dec9aa8f` (aarch64, 8 CPUs: 0–3 Icestorm, 4–7 Firestorm, 16 KB
pages), CPU 4 for the one-thread rows, `0-7` for the defaults rows. Pin
`12099e6e…`, checksum `0052e1fa…`, MIT; the changelog says no public API,
legality, perft, move order, FEN, terminality, key or `ZOBRIST_VERSION`
change. The profile is retrained on the pinned tree with the unchanged list
(`c110f844…`, 10 runs, rustc 1.100.1, LLVM 23.1.5): `72a4722e…`, now in
`pgo/`. Baseline `01343361…` (2.11.0, committed profile `52cd23a5…`),
candidate `4a5d7e5b…`, 0 mismatch warnings; `tree-v2` 48/48 both; 18/18
`.pvr` bytes equal and both checkers accept. **A/B, CPU 4:** long band 12
cells × 20 repeats **0.99094** (worst cell 0.99353; every counter and
`.pvr` byte identical); short 4 × 5 **0.8964**. A/A long **1.00052** (bar
0.004); short 1.1751, resized to 20 repeats 1.0756 (recorded; short carries
no factor). Hand guard candidate/old **0.9880**; the 5-repeat diagnostic
against provari reads 0.9306. **Census (no-PGO debug, two passes 0.0%
apart, 80,304 nodes both):** the two functions 235.67M -> 202.66M Ir
(**-14.01%**); `castling_rights_after` inlined with no out-of-line call
(was 18.32 Ir/call); `child_effect_with_occupancy` 33.15 -> **30.55**
Ir/call (target ≤31, recorded). **`goal-v1` strong, `--threads 1`, 3
repeats:** **0.7345** over 18 claimed (factors 0.6106 / 0.8918 / 0.7783 /
0.9114 / 0.3316 / 0.7652 / 0.8142 / 0.7959 / 0.7632 / 0.9463 / 0.5429 /
0.4476 / 0.8420 / 1.1028 / 0.6001 / 0.8767 / 0.8032 / 0.8852; short 0.5172
(5), mid 0.9114 (1), long **0.8350** (12) = node ratio 0.878 × time per node
0.9684 -> 0.9594); `1eb8`, `e026` unstable, 20/20 found. Same-session old row
**0.7442** (18 claimed); on the 18 common cells 0.7442 -> 0.7345 (0.9870;
the previous booked row was 0.7551). Held-out **0.8832** (4/5, `faee`
unstable; bar strong + 0.15 = 0.8845). Guard **0.9396** (`1eb8` 1.0656,
`core` 0.9024, `db6a` 0.8626), 3/3, below the 1.05 target. **`best-v1`
strong, defaults, 5 repeats, effective 8 threads:** **0.2354** over 17
claimed (factors 0.2003 / 0.1768 / 0.1782 / 0.2512 / 0.2036 / 0.3181 /
0.2649 / 0.1862 / 0.2030 / 0.1802 / 0.3164 / 0.3298 / 0.2039 / 0.2726 /
0.2906 / 0.2154 / 0.3118; long 0.2220 (12)); 4 cells censored because
provari `m1t` capped (`3004`, `9c65`, `ca6a`, `d5fc`), 3 unstable; our side
found 24/24 with no stalls; old row **0.2326** (15/24), and on the 15 common
cells 0.2326 -> 0.2324 (0.9995; the previous booked row was 0.2404).
Defaults candidate/old 0.9881 with no stalls. Claims accepted by both
checkers in every row. `make release` on the adopted profile reproduces
`4a5d7e5b…`. See `plans/speed/report6.md` and
`plans/speed/measurements/plan6/`.

## Pins

| Pin | HEAD | Rows |
| --- | --- | --- |
| `provari-v0.5.0` | `b87d179c01ef8eae92a8ae93e4ca8b3df924dd71` | the matched and goal reference of foundation plan1; binary sha256 `3cd1a4ec…7118842`, `network.nnue` `3d76258c…5c40b1`, `model.json` `51be8f47…31882b`, tablebase manifest `a0c7a69b…fdeefc37` |
| `provari-v0.4.0` | `bceb1ee1faf7d9cf2422eb89c931be69ae30619d` | the 1.000 side of every hand-guard factor before foundation plan1 |
| `470m1@<sha>` | _owner commits the plan2 tree_ | plan2 |
| `470m1@<sha>` | _owner commits the plan3 tree_ | plan3 |
| `470m1@<sha>` | _owner commits the plan4 tree_ | plan4 |
| `470m1@<sha>` | _owner commits the plan5 tree_ | plan5 |
| `470m1@<sha>` | _owner commits the movegen plan2 tree_ | movegen plan2 |
| `470MI@<sha>` | _owner commits the movegen plan3 tree_ | movegen plan3 |
| `470MI@<sha>` | _owner commits the movegen plan5 tree_ | movegen plan5 |
| `470MI@<sha>` | _owner commits the movegen plan7 tree_ | movegen plan7 |
| `470MI@<sha>` | _owner commits the movegen plan10 tree_ | movegen plan10 |
| `470MI@<sha>` | _owner commits the movegen plan11 tree_ | movegen plan11 |
| `470MI@<sha>` | _owner commits the movegen plan12 tree_ | movegen plan12 |
| `470MI@<sha>` | _owner commits the foundation plan1 tree_ | foundation plan1 |
| `470MI@<sha>` | _owner commits the guided plan1 tree_ | guided plan1 |
| `470MI@<sha>` | _owner commits the guided plan4 tree_ | guided plan4 |
| `470MI@<sha>` | _owner commits the guided plan8 tree (driver and tests only) | guided plan8 |
| `470MI@<sha>` | _owner commits the guided plan9 tree (default switch and tests) | guided plan9 |
| `470MI@<sha>` | _owner commits the guided plan11 tree (AVX2 kernels and tests) | guided plan11 |
| `470MI@<sha>` | _owner commits the guided plan15 tree (NEON/dotprod kernels and tests) | guided plan15 |
| `470MI@<sha>` | _owner commits the guided plan16 tree (1 MB auto memo and tests) | guided plan16 |
| `470MI@<sha>` | _owner commits the guided plan19 tree (no product change; plan16's source) | guided plan19 |
| `470MI@<sha>` | _owner commits the guided plan20 tree (mapped table and proof pages) | guided plan20 |
| `470MI@<sha>` | _owner commits the parallel plan1 tree (opt-in `--threads`); the rows ran `86c003a` | parallel plan1 |
| `470MI@<sha>` | _owner commits the parallel plan2 tree (all cores by default); the rows ran its worktree build `64012768…` | parallel plan2 |
| `470MI@<sha>` | _owner commits the parallel plan3 tree (docs only); the rows ran `c344687`, the same binary digest `64012768…` | parallel plan3 |
| `470MI@<sha>` | _owner commits the solo plan4 tree (tables read in place, `--cell-repeats`); the rows ran its worktree build `a7844942…` | solo plan4 |
| `470MI@<sha>` | _owner commits the solo plan5 tree (docs only); the rows ran `build_bin.sh close HEAD`, the same digest `a7844942…` | solo plan5 |
| `470MI@<sha>` | _owner commits the speed plan4 tree (retrained profile `52cd23a5…`; the row ran `01343361…`) | speed plan4 |
| `470MI@<sha>` | _owner commits the speed plan6 tree (`atomic-movegen` 2.11.1 pin, profile `72a4722e…`; the rows ran `4a5d7e5b…`) | speed plan6 |

The product rename is decided (`MD4`, 2026-11-19): rows measured before the
rename keep `470m1`; the first adapter row and later rows use `470MI`.

## History

- **2026-12-13** — `atomic-movegen` 2.11.1 (`W11`) adopted (`speed` plan6,
  CPU-4 host): the crate-private castling-rights fast path cuts the two
  crate functions' census instructions **-14.01%** and the long band
  **0.99094** (12/12 cells better, counters and `.pvr` bytes identical); the
  profile is retrained on the pinned tree (`72a4722e…`). The single-thread
  line reads **0.7345** (was 0.7551; 18/20; same-session old 0.7442, 0.9870
  on the 18 common cells), the multi-thread line **0.2354** (was 0.2404;
  17/24; same-session old 0.2326, 0.9995 on the 15 common cells), and the
  guard **0.9396** (3/3). Held-out 0.8832. `make release` reproduces
  `4a5d7e5b…`. No set, digest, cap or memory change.

- **2026-12-13** — profile refresh (`speed` plan4, V7, CPU-4 host): the
  committed profile was stale (`146acf88…` from `8e5134c`, dirty 10, rustc
  1.100.0). Retraining it on HEAD `483b30e` with the unchanged list gives
  `52cd23a5…`; the A/B long band is **0.9060** (12/12 cells better, counters
  and `.pvr` bytes identical), so the profile is adopted. The single-thread
  line reads **0.7551** (was 0.8263; 17/20; same-session old 0.7828, 0.8280
  on the 17 common cells), the multi-thread line **0.2404** (was 0.2377;
  17/24; same-session old 0.2471, 0.2306 on the 15 common cells), and the
  guard **0.9549** (3/3),
  now below its 1.05 target (was 1.1021). Held-out 0.8932. `make release`
  reproduces `01343361…`. No set, digest, cap or memory change.

- **2026-12-09** — profile-guided build (`speed` plan1, 8-core VM, new
  container): the single-thread line **0.9860 -> 0.8866** (20/20; same
  tree; long 1.1588 -> 1.0472, time per node 1.0752 -> 0.9722), the
  multi-thread line **0.2448 -> 0.2065** (24/24; 0.2282 -> 0.2090 without
  `18985`), guard 0.9439 -> 0.8024. No set, digest, cap or memory change.

- **2026-12-09** — `solo` closure re-read (`solo` plan5, same 8-core VM,
  plan 4's binary): the single-thread line **0.9791 -> 0.9860** (20/20;
  same tree; plan 4's 12 long cells 1.1369 -> 1.1375, its 7 short 0.777 ->
  0.788), the multi-thread line **0.2447 -> 0.2448** (24/24 claimed; `18985`
  in its threaded tail, 0.2282 over the other 23), guard 0.9439. Equal
  threads, not a score: 0.7186 against `m8t` on 18 stable cells. No set,
  digest, cap or memory change.

- **2026-12-09** — the guide's tables read in place until 100 ms (`solo`
  plan4, same 8-core VM): the single-thread line **1.0828 -> 0.9791**
  (20/20; same tree; the 7 cells under 0.2 s 1.034 -> 0.777, the 12 of
  0.5 s or more 1.140 -> 1.137); guard 0.9427 -> 0.9417. The multi-thread
  line keeps parallel plan 3's binary. No set, digest, cap or memory
  change.

- **2026-12-08** — 8-core VM re-baseline and `parallel` closure (`parallel`
  plan3, `PD19`): the plan 2 binary, unchanged, re-reads the multi-thread
  line **0.3867 -> 0.2447** (defaults now 8 threads; both sides 24/24,
  `e026` unstable on the reference) and the single-thread line **1.0340 ->
  1.0828** (20/20; same counters on both sides; the 7 cells under 0.2 s
  moved 0.898 -> 1.034, the 12 of 0.5 s or more held at 1.14); guard
  0.9427. Equal threads, not scores: 0.9737 against `m4t`, 0.8667 against
  `m8t`. No set, digest, cap or memory change.

- **2026-12-08** — 4-core VM re-baseline (`parallel` plan1, `PD19`): the
  pre-plan binary (`86c003a`, the same digest as guided plan 20's) re-reads
  the single-thread line **1.0477 -> 1.0407** (20/20, same lengths) and the
  multi-thread line, last read on another host by guided plan 9, **1.519 ->
  1.0124** (21/24 vs 24/24) in container `60c38d6404a7` (quota 4, `P = 4`).
  The guided step, held-out and guard lines keep plan 20's host. Opt-in,
  no row: `--threads 4` reads **0.3859** on `best-v1` strong (21 cells),
  held-out 0.4323, and **0.921** of provari `m4t` on 18 stable cells. No
  set, digest, cap or memory change.

- **2026-12-07** — macOS-VM re-baseline (`G8`, guided plan19): the lines are
  re-read on an Apple Virtualization VM with 4 KB pages, container
  `c4e248ae7528`, one process pinned to CPU 1. The A/A reads **0.9996**, so
  this host gates a 1% lever. The single-thread line moves **1.0698 ->
  1.1056** (19/20 -> 20/20; `1051` is proved here) and the `guided` step to
  **1.1077** (20/20); held-out **1.0235**, guard **0.9326**. The 144 MB
  table's short-search stall does not reproduce (no cell with 2 of 10 runs
  20 ms over base's maximum; `4445` 1.0145), so it is host-specific; the
  leading hypothesis is the 2 MB-aligned huge-page advice on a 16 KB kernel
  with 32 MB pages. The allocation's fixed cost is 4.5–5.4 ms per run
  (`--evals 1`, 192 MB vs 1 MB) and is the named next lever (~1.03); the
  node census puts more log node excess in longer proofs (0.742) than wider
  trees (0.412), the next L4 plan (1.0654 with that excess removed). No
  product change; no set, digest, cap or memory change.

- **2026-12-06** — the 1 MB auto memo (`G8`, guided plan16): the learned
  guide's saved-position memory drops from 32 MB to 1 MB when the proof share
  has a surplus; `--memo` keeps its override and the table stays 128 MB. The
  four-cell wall is **0.9825** of the 32 MB binary with identical counters;
  `cycles:u` per node is 0.9798 while `instructions:u` is 1.0083, so the gain
  is the memo's cache misses. The single-thread line moves **1.0919 ->
  1.0698** (19/20); held-out 0.9872, guard 0.9542. A forced 144 MB table cuts
  `1afa` by 22% but moves the hand tree on `db6a`; reported, not adopted. No
  set, digest, cap or table change.

- **2026-12-06** — aarch64 guide kernels (`G8`, guided plan15): the
  portable first-layer, transform, changed-rows, nonzero-list and dense
  kernels gain NEON twins, the dense ones on `dotprod`, behind run-time
  detection with bit-identical portable fallbacks. The four-cell wall is
  **0.7344** of the pre-NEON binary; `instructions:u` and `cycles:u` per node
  are 0.8286 and 0.7689, all four lower; counters and `.pvr` bytes are
  identical. The single-thread line is re-baselined on this session's host:
  a pre-NEON baseline row of **1.3869** (18/20) becomes **1.0919** (19/20);
  plan14's 1.5716 and plan11's x86 1.0664 stay in the ledger. Held-out
  1.0064, guard 0.9526. No set, digest, cap or memory change.

- **2026-12-03** — wall memo (`G8`, guided plan14): the learned guide keeps
  the network's value and the model arm's first-layer dot by position, in a
  direct-mapped side table from the proof share's surplus; no node, number or
  proof byte moves. The four-cell wall is **0.9779** of the pre-memo binary;
  callgrind `Ir` per node is 0.955–0.966. The single-thread line is
  re-baselined to aarch64: plan 9's **1.5785** -> **1.5716** (19/20), with a
  same-session pre-memo baseline of 1.5812; plan 11's x86 1.0664 row stays
  in the ledger. Held-out 1.4494, guard 0.9381. No set, digest or cap
  change; memory stays 192 MB.

- **2026-12-02** — kernels and a host change (`G8`, guided plan11): the
  single-thread line moves to x86_64 (AMD Ryzen 9 5950X) and is labelled
  with its host. The same-session re-baseline reads **1.707** (16/20); with
  provari's AVX2 guide kernels the score is **1.066** (19/20). The
  multi-thread line stays on aarch64 (1.519), labelled. No set, digest,
  cap or memory changed.
- **2026-12-02** — default switch (`G11`, guided plan9): the learned guide
  becomes `prove`'s default; `--guide hand` stays the guard; the product rows
  call the `bundled-data` binary with no guide flag. Both scores are re-read
  on the `G12` reference `m1t`: multi-thread **1.519** (19/24; reference
  23/24) and single-thread **1.579** (19/20), from 2.280 and 2.837. The
  opt-in scoreboard line is gone because the stack is no longer opt-in; no
  set, digest, cap or memory changed.

Chronological entries — including every plan session that appended no row —
are in the active initiative's history (`history.md`, or the initiative's own
history section). Only ledger-structure and lifecycle changes are kept here:

- **2026-12-01** — `G12` best provari (guided plan8): the reference-only
  grid chose `m1t` (`model`, `N = 1`, 3-4-5) because `m2t`/`m4t` made 9/5
  cells unstable; `best-v1` (29 members, 24 strong) and the first
  **multi-thread** row **2.280** (15/24) plus the single-thread refresh
  **2.837** (15/20), both candidate defaults. No candidate source change.

- **2026-12-01** — scoreboard and best against best (`PD16`, `PD17`): the
  product compares best provari with best `470MI` under shared limits, with a
  **single-thread** score (`beat-provari`, `< 1.0`) and a **multi-thread**
  score (the goal, `<= 0.5`); a milestone counts only with default settings;
  the reference is frozen at `v0.5.0`. Values move with their ledger rows; no
  row is rewritten.

- **2026-11-30** — data digests become out-of-band evidence (`guided`
  plan4): the driver hashes the files once per session and a timed run never
  does; `470MI --json` prints them only with `--data-digest`. The bundled
  load (`--features bundled-data`) is opt-in and names no path. The row books
  **1.5924** (19/20, stack visible); earlier rows are not rewritten.

- **2026-11-24** — bench v2 (`foundation` `F1`): reference re-pinned to
  provari `v0.5.0`; three columns (`guard`, `matched-v1`, `goal-v1`); the
  universe is `core` + `high200` minus 8 calibration cells (193 eligible);
  `strong`/`held-out` set files are driver-gated; canonical cap 10 s, 192 MB,
  `N` per host; first rows 3.104 (`matched-v1`, 9/20) and 1.023 (`guard`,
  3/3), goal distance 2.971. Earlier rows unchanged.
- **2026-11-24** — product PRD adopted (`PD1`): the goal column becomes
  full-feature provari at equal threads on `strong` + `held-out` sets
  (defined by `foundation` `F1`); all existing rows form the hand guard
  column. No row changed.
- **2026-11-20** — `movegen` closed with **no ledger row**. Plan 13's counted
export split is ≤0.08e9 re-derivable and its one byte-identical memo is
negative (+55.9e6), so there is no encoder plan. It also corrects the oracle
comparison: provari always computes its walk (`--proofs` only writes bytes),
isolated at **491,509,701** instructions; walk to walk on `core` the movegen
product is **0.770e9** vs plan 2's 0.486e9 and the oracle's 0.492e9. The last
row (movegen plan12) is unchanged: **1.001** product, `MD6` **1.013**. See
`plans/movegen/report13.md` and `MD10`.
- **2026-11-19** — product name `470MI` recorded; earlier rows keep the
  `470m1` pin label (`MD4`). No measurement change.
- **2026-11-17** — file opened for the `parity` initiative. The bench set,
  metric and reading rules are inherited from atomi's ledger; the reference
  values are provisional until plan1 re-measures them. No rows yet.
