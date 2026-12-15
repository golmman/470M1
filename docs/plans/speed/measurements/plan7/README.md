# Plan 7 measurements — V5 child-list cache probe (negative)

Execution session, 2026-12-14, host `59e85b8531f6` ([`env.json`](env.json)):
aarch64, 8 CPUs (0–3 Icestorm, 4–7 Firestorm), 16 KB pages, rustc 1.100.1,
LLVM 23.1.5. Cap 10 s, 192 MB, seed 0, one process at a time; one-thread
runs pin CPU 4, defaults rows `0-7`. Commands are in [`readings.sh`](readings.sh);
gates in [`gates.py`](gates.py) / [`gates.json`](gates.json).

**Outcome:** **V5 negative at gate 3.** The probe measured the three long
cells, recorded reuse distances, move counts and template bytes, and
simulated 1, 2, 4 MB direct-mapped template caches. The hit-rate bar (at
least 60% of re-expansions) missed: the best size (4 MB) hit **51.3%**,
**48.8%** and **58.1%** of re-expansions. The plan's stop rule records V5
negative; the candidate was reverted and `pgo/` stayed untouched. No row was
booked.

## Host re-baseline (PD19 diagnostics)

The host differs from plan 6's `0aa5dec9aa8f`. Baseline binary `4a5d7e5b…`
(2.11.1, committed profile `72a4722e…`, 0 warnings) was re-read on this
host; all claims passed both checkers ([`rebased/`](rebased/)):

| Diagnostic | Reading | Coverage |
| --- | ---: | --- |
| Headline `goal-v1` strong, `--threads 1`, CPU 4 | **0.7464** | 17/20 (3 unstable, 20/20 found) |
| Guard `--guide hand`, CPU 4 | **0.9395** | 3/3 |
| Goal `best-v1` strong, defaults, `0-7` | **0.2210** | 15/24 (4 capped by provari, 5 unstable) |

The long-band time per node and counters match plan 6's tree. No row is
booked for this plan.

## Preflight (gate 1 evidence)

- `make test-full` green (lint, licence, tests, ignored, `unsafe-feature`,
  `veto`); differential full 0/0, 541k field checks; `make release`
  reproduces `4a5d7e5bce9b407faf0739b7acf0cdf05f1d82f68322f6a524fdde26c198fcc1`;
  `identity.py --expect tree-v2 --cpu 4` **48/48**
  ([`builds/preflight.json`](builds/preflight.json),
  [`identity/`](identity/)).

## Probe (gate 3: failed)

One-off observation-only scratch build with debug info and the committed
profile: counters equal the release baseline on all three cells
([`probe/{cell}.base.json`](probe/),
[`{cell}.release.json`](probe/), [`build.json`](probe/build.json)). The
scratch patch is [`probe/probe.patch`](probe/probe.patch); it is not kept in
the product tree. The expansion sequence fed
[`probe/probe.py`](probe/probe.py) → [`probe/census.json`](probe/census.json).

Template layout simulated: 16-byte header (`hash`, `len`, `plain`,
`in_check`) plus **12 bytes per scored move** (64-bit child hash, 16-bit
move, 16-bit pure-facts word); fixed capacity cap 32 covered 91–97% of
positions (max scored moves 44–51, median 12–14). Slots were rounded down to
a power of two; the plan's per-thread share is a power of two.

| Cell | Expansions | Re-expansions | Share | Max / median scored moves | 4 MB hit of re-exp. | Overall hit |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `dfc0cc9f9cf8` | 864,218 | 245,119 | **28.4%** | 51 / 14 | **51.3%** | 14.6% |
| `1051b3d28a27` | 1,959,339 | 605,787 | **30.9%** | 48 / 12 | **48.8%** | 15.1% |
| `db6a741c723f` | 324,986 | 93,006 | **28.6%** | 44 / 14 | **58.1%** | 16.6% |

Slots at the cap 32: 1 MB = 2,048 (hits 37.7 / 37.9 / 41.4% of
re-expansions), 2 MB = 4,096 (44.8 / 43.1 / 48.8%), 4 MB = 8,192
(51.3 / 48.8 / 58.1%). A smaller entry fit more slots but covered fewer
moves; no tested layout reached 60% on all three cells. The plan forbids
growing past 4 MB or shrinking the move set to rescue the probe.

Profile split ([`probe/profile/split.json`](probe/profile/split.json)):
callgrind (`--dump-instr=yes --dump-line=yes`, 1,000,000 child evals) self
Ir on pure rule modules (`atomic-movegen`, `moves/`, `board.rs`, `types.rs`)
is **44.9–48.7%** of Ir, an upper bound because pure rules are also called
outside `children`/`evaluate`; pure lines of `expand.rs`/`evaluate.rs` are
another 1.1–1.2%. Even that upper bound times the 4 MB overall hit rate
would be a gross 7.3–8.1% (> 2.0%), but gate 3 requires the hit-rate bar
first and it missed.

## What was not run

Gate 4 (A/A), gate 5 (profile/build), gate 6 (keep A/B), gate 7 (release
reproduction) and gate 8 (rows, held-out, ledger) were not run: the probe
stop ended the plan. The candidate source was reverted; `pgo/` is unchanged;
no ledger row, dashboard score or scoreboard number moved.

## Blind spots

One CPU family and host; simulation counts instructions/occupancy, not wall;
the probe template layout is compact (12 bytes/move) and the cap skips wide
positions rather than truncating them; no PMU. The pure-share figure is an
upper bound across the search, not a timed `children` share.
