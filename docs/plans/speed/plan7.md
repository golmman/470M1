# Plan 7 — V5: the child-list cache

**Item:** V5 ([initiative](initiative.md)); owner plan request 2026-12-14,
after report 6 ([report6](report6.md)). **Session:** plan 2026-12-14, HEAD
`e1cc999`, host `adb5eabf7e55`. **Status:** drafted; not executed.
**Report:** [`report7.md`](report7.md); evidence in `measurements/plan7/`.

## Goal

Cut one-thread time per node on the long band by caching the position-pure
part of `children` by full key, same search, if a probe and keep A/B pass;
otherwise record V5 negative and hand the next slot to `proof-db`.

**Readback.** Goal: the fastest win prover, twice provari at its best.
Headline **0.7345x** on one thread (CPU-4 host `0aa5dec9aa8f`), goal
**0.2354x**, guard **0.9396x**. Time per node only.

**Expected.** The opening census reads 23–32% revisits holding 20–28% of
child scoring, median reuse 2^11–2^12 expansions, 63–90% within 2^14
([probe](measurements/probe/README.md)). Position-pure work (`children` is
55.5% inclusive on `dfc0`) is estimated at 15–25% of node time. A 1–4 MB
direct-mapped cache should hit 40–65% of revisits, gross 2–5%, leaving
**0.5–2%** net long (**0.98–0.995**), headline **0.72–0.73** if it
translates. Confidence low: entry footprint can cut hits, and `PD20`
showed a large side table's misses can cost more than hits save.

## Probes (read-only)

Host `adb5eabf7e55`: aarch64, 8 CPUs (0–3 Icestorm, 4–7 Firestorm), 16 KB
pages, quota 8, 15.6 GB; pin CPU 4; defaults `0-7`. HEAD `e1cc999`;
release `4a5d7e5b…c198fcc1` = plan 6's adopted binary; profile
`72a4722e…` on the 2.11.1 tree; `tree-v2` 48/48 at CPU 4.

## Design (Detail, recorded)

1. **Pin and host.** Single-thread runs `taskset -c 4`; defaults `0-7`; one
   process at a time. A host other than `0aa5dec9aa8f` re-reads headline,
   guard and goal first (`PD19`).
2. **Probe first.** On the release tree, three long cells (`dfc0`, `1051`,
   `db6a`), CPU 4: an observation-only scratch census (one-off: no tool
   counts re-expansions or cache hits) records reuse distances, move
   counts and template bytes, and simulates 1, 2, 4 MB direct-mapped
   caches. Profile or callgrind splits `children` into **position-pure**
   work (`pseudo_legal`, `Mover::new`, legality/plain, effect, pure rules
   facts, starting numbers) and **state-dependent** work (table/filter,
   repetition, history, `remaining`/counter, guide step/scale). Counters
   equal release; probe code is not kept.
3. **Shape.** A per-thread direct-mapped cache keyed by the full 64-bit
   hash, exact match: a hit returns a position-pure expansion template
   (legal moves, effects, pure facts) equal to a fresh `children` bit for
   bit. It never caches table/filter values, repetition or counter
   conclusions, history, `remaining`-dependent values, guide step or
   scaling. A miss computes fresh and fills; no query may invent or drop a
   move. Full hash is the memo and proof table's standard; claims stay
   checker-vetoed.
4. **Sizing and memory.** Take the smallest {1, 2, 4} MB size within 90%
   of the best projected net, capped at 4 MB (`PD20` win). Automatic on the
   learned-guide default, not a CLI option: from the proof share beside the
   1 MB memo, `0` without surplus; table 128 MB stays; per-thread share is
   a power of two, total within `--memory`. `--guide hand`/`none` keep
   their split, no cache. `--json` reports cache MB, hits, lookups, misses.
   Tests pin memory and cached-equals-fresh.
5. **Fallback B.** If full templates are too wide, cache only legal moves
   and effects and rerun `Mover`/pure tests on a hit; never state-dependent
   values.
6. **Profile and builds.** A cache change touches `dfpn/`: baseline keeps
   `72a4722e…` on HEAD and reproduces `4a5d7e5b…`; candidate trains a fresh
   profile on a clean scratch clone (train `c110f844…`, 10 runs, LLVM
   23.1.5). Both `build.json`s show 0 warnings and name their profile. On
   adoption copy the pair into `pgo/`; `make release` reproduces it.
7. **Measure.** `bench/ab.py` A/A then keep A/B: long 12 × 20 repeats,
   short 4 × 5, CPU 4; long decides, short is diagnostic. Guard and
   defaults candidate/base are gates. If kept, rows use `run_bench.py`; if
   negative, revert the candidate and leave `pgo/` untouched.

## Steps

0. **Preflight (40 min; +2 h if host differs).** Clean tree; `make
   test-full`; `make release` digest; `identity.py --expect
   bench/golden/tree-v2.json --cpu 4` 48/48; oracle, tablebases, `env.json`.
1. **Probe (90 min).** Design 2; gate 3; a miss ends V5 negative.
2. **Candidate (90 min).** Design 3–5 with tests; gate 2.
3. **Profile and builds (45 min).** Design 6; gate 5.
4. **A/A then keep A/B (90 min).** Design 7; gates 4, 6.
5. **Mechanism (30 min).** Cache stats on the three probe cells.
6. **Rows (2 h, only if kept), then report (45 min).** Gate 8; `report7.md`,
   README, history, dashboard, scoreboard, ledger if kept.

**Effort** ~6.5 h plus re-baseline. Overrun: short 3 repeats, guard 5; never
gates 1–6.

## Gates (pre-registered, in order)

1. **Correctness.** `make test-full` (incl. `unsafe-feature`, `veto`) green;
   differential 0/0; `tree-v2` 48/48 both binaries at CPU 4; every claim
   accepted by both checkers; `.pvr` bytes equal on A/B and guard. A veto
   stops.
2. **Same search.** Every A/B cell has baseline `found`, `mate`, `nodes`,
   `child_evals`, `expansions`; `.pvr` bytes equal. Unit contract: a hit
   reconstructs moves, effects, flags and starting numbers as fresh; an
   on/off fixture pins identical counters. A difference stops.
3. **Probe.** Three long cells: re-expansion above 20%; histogram, move
   counts, entry bytes recorded; a size in {1, 2, 4} MB hits >=60% of
   re-expansions in simulation; `position-pure node-time share × overall
   expansion hit rate >= 2.0%` gross. Otherwise V5 is negative (gate 6).
4. **Host and A/A.** `env.json` names host, CPU map, pin; rows record `cpu`
   4 (or `0-7`). Baseline vs itself: long `|r − 1| <= 0.004`; short
   recorded, resized once if it misses 0.02, cannot carry a factor. A long
   miss with no resize left ends the plan negative.
5. **Profile and builds.** Baseline `72a4722e…`, digest `4a5d7e5b…`;
   candidate profile on a clean/scratch tree, train `c110f844…`, 10 runs/10
   `.profraw`, LLVM 23.1.5, 0 warnings, cache stats present. Failure stops.
6. **Keep.** Adopt iff 20-repeat long band `<= 0.995`, no long cell worse
   than 1.01, counters identical, short recorded `<= 1.05`, guard/base
   `<= 1.02`, defaults/base `<= 1.02` with no more stalls, and table 128 MB
   with total `<= --memory`. Below the bar V5 is negative: revert, `pgo/`
   untouched, no row.
7. **Product build.** After adoption, `make release` on the committed fresh
   profile reproduces the measured candidate digest; else stop before rows.
8. **Rows.** If kept: headline `goal-v1` strong vs `m1t`, `--threads 1`,
   CPU 4, 3 repeats, old/new same session; held-out `<=` strong + 0.15;
   guard vs provari (target 1.05); goal `best-v1` strong, defaults, `0-7`, 5
   repeats, `<= 0.5`, old/new, stalls. Both checkers; append ledger,
   dashboard and history. If negative, no row; record probe, guard and
   defaults diagnostics.

## Stop rule

A probe below gate 3, a tree move at gate 2, or a long band above 0.995 at
gate 6 records V5 negative and reverts the candidate. The training list is
not retuned; the cache is not grown past 4 MB to rescue a miss. A host
re-read is pre-authorised (`PD19`).

## Owner questions

None. Direction: V5 was asked; report 6's `proof-db` step is deferred.
Detail for veto: position-pure template by full hash, learned-guide path,
auto size from proof surplus capped at 4 MB, no new flag, keep bar 0.995,
probe-first stop. Silence executes V5, then `proof-db`.

## Risks and non-goals

The initiative's, plus: wide entries may miss the hit floor; a miss may cost
more than it saves (`PD20`); allocation can add fixed cost to short cells;
threaded shares must not add stalls. No change to nodes, proofs, checker,
ruler, sets, cap, memory total, guide weights, table size or hand defaults;
no x86 tuning; no `atomic-movegen` fork or path dependency.
