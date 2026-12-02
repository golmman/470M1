# Report 8 — `G12`: best provari and the multi-thread score

**Plan:** [`plan8.md`](plan8.md) (`G12`). **Session:** plan→execution,
2026-12-01. **Elapsed time:** ~2 h. **Status:** executed. All five gates
passed. No candidate source change; the only code change is the bench
driver and its tests.

## Owner summary

*Added 2026-12-02 as the `PD18` trial; the body below is unchanged.*

1. **Did it work?** Yes. We picked provari's fastest setup by a rule fixed
   in advance and measured against it; both checkers accepted every win.
2. **Where are we?** On one thread with default settings, `470MI` takes
   **2.84x** provari's time (was 2.97x on another machine; target below
   1.0x) and proves 15 of 20 positions. Goal score: 2.28x (target 0.5x).
3. **Surprise.** More threads made provari faster but too erratic to count,
   so its best reliable setup here is one thread. Both scores therefore
   use the same provari setup, on slightly different position lists.
4. **Needed from you.** Direction: make the learned guide the default
   next (`G11`), or start multi-threading (`parallel`)? Recommendation:
   `G11`; it moves both scores.
5. **Next.** Without an answer, the next plan session drafts `G11`.

## Goal and verdict

The plan chose "best provari" with a pre-registered reference-only grid,
selected `best-v1` with it, recorded the first **multi-thread** row and a
fresh **single-thread** row with `470MI` defaults, and put the provari
ladder on the scoreboard.

**The grid chose `m1t` — `--guide model --threads 1 --tablebases 3-4-5`.**
Threads did lower provari's walls on the stable cells (`m2t` 0.711, `m4t`
0.474 of `m1t`), but they made **9** and **5** of the 20 cells unstable
(spread `>= 20%`), over the pre-registered limit of 4. Both were out before
the upward walk, so the chosen best is the single-thread configuration. On
this host (`P = 4`) the first multi-thread score is therefore measured
against the same reference as the single-thread score.

| Score | Reference | Candidate | Coverage | Geomean | Row |
| --- | --- | --- | --- | ---: | --- |
| multi-thread | `m1t` (`best-v1` strong, 24) | defaults | 15/24 | **2.2801** | `best-strong/` |
| single-thread refresh | `m1t` (`goal-v1` strong, 20) | defaults | 15/20 | **2.8373** | `goal-refresh-strong/` |

`best-v1` is 29 members (24 strong, 5 held-out). Its held-out reading is
4/5, geomean 3.5932, censored `c2bf494a61e0` (bound 2.2329); the delta from
strong is **+1.3131**. It is recorded as measured, not gated by this plan.

## Evidence

All files are under [`measurements/plan8/`](measurements/plan8/); the host
record is `env.json`.

### The grid and the choice

380 reference runs, round-robin per cell over the `goal-v1` strong 20,
cap 10 s, 192 MB, seed 0: 3 repeats at one thread, 5 above.

| Config | Guide | Threads | TB | Proved | Unstable | Wall vs `m1t` | Cells |
| --- | --- | ---: | --- | ---: | ---: | ---: | ---: |
| `h1` | hand | 1 | none | 14/20 | 0 | 2.6751 | 14 |
| `m1` | model | 1 | none | 20/20 | 0 | 1.0062 | 20 |
| `m1t` | model | 1 | 3-4-5 | 20/20 | 0 | 1.0000 | 20 |
| `m2t` | model | 2 | 3-4-5 | 20/20 | **9** | 0.7114 | 11 stable |
| `m4t` | model | 4 | 3-4-5 | 20/20 | **5** | 0.4739 | 15 stable |

`choice.json` was written **2026-12-01T15:33:01Z**, before any candidate
run (the first candidate run is in `best-strong/`, which began after
16:31). Its rule and result:

- multi-thread: `m2t` and `m4t` excluded for more than 4 unstable cells;
  the only eligible configuration is `m1t`, so the upward walk is empty
  and the choice is `m1t`, `N = 1`.
- single-thread: `m1` proves as many cells (20/20) but is **1.0062 ×**
  `m1t`, not `<= 0.95 ×`; no swap and no new decision entry is proposed.

### `best-v1`

`--mode select --column best-v1` with the chosen command over the 193
eligible cells (1/1 under 9.0 s, else 2 of 3): **29 members**, 27 joined at
1/1 and two at 2/3; 24 strong, 5 held-out; sha256
`202b225d57fec0826a58f6b8bf42b08e8a2e5a07f216196f71419485e861bd40`.
It is a superset of `goal-v1`: `3004d09cef79`, `9c659792e468`,
`ca6a718431cc` and `d5fc1d4aa522` joined on this host at the 10 s boundary.
The set is frozen and pinned in `bench/run_bench.py`'s `SET_SHA256`.

### Rows

**Multi-thread (`best-v1` strong, 5 interleaved repeats).** Reference
`m1t`, candidate `470MI` defaults (`--guide hand`, one thread, no
tablebases). 15/24, geomean 2.2801; factors in cell-id order 2.4174 /
2.8069 / 4.8916 / 2.2810 / 1.6839 / 3.7199 / 2.4269 / 3.4608 / 4.0379 /
1.4266 / 12.3224 / 0.6967 / 2.2893 / 0.6875 / 0.7547; 9 censored with
bounds 1.0143–4.9322; no unstable cell. Every candidate claim (15/15) was
accepted by `470MI check` and `provari check`; every reference proof (15/15)
by `provari check` with tablebases. Candidate lengths against the
same-session reference mates and the claimed cells' `child_evals` (527 to
103,524,058) are in the ledger footnote.

**Held-out, after strong.** 4/5, geomean 3.5932, delta +1.3131;
`c2bf494a61e0` censored (bound 2.2329); every claim accepted.

**Single-thread refresh (`goal-v1` strong, 3 repeats).** Same reference,
same candidate: 15/20, geomean 2.8373; factors 2.3536 / 2.8723 / 4.7750 /
2.3669 / 1.6933 / 6.9946 / 2.4532 / 3.4822 / 2.2655 / 1.4510 / 3.0116 /
12.1334 / 4.1680 / 2.3118 / 0.6947; 5 censored with bounds 1.5254–4.9630.
Every candidate claim (15/15) accepted by both checkers; every reference
proof (15/15) by `provari check` with tablebases.

**Guard.** `--guide hand` 3/3, geomean 0.9526; candidate mates 18/14/20 and
`child_evals` 904,368 / 3,896,430 / 44,828,946 identical to the plan 4/6
tree; `.pvr` sha256 `32ffb30d…8684` / `71472321…54b3` / `50f062de…f5d0`.

### Scoreboard and ladder

`docs/bench.md` updates both lines (multi-thread **2.280**, 15/24;
single-thread **2.837**, 15/20), appends the two ledger rows and their
footnotes, adds the provari ladder, the `best-v1` column/reference and set
digest, the `G12` `N` note, a History entry and a pin row. The ladder is
reproduced in the plan's measurements README.

## Gates

1. **Correctness. Passed.** Every candidate claim in both rows and the
   held-out reading was accepted by `470MI check` and `provari check`
   (15/15, 15/15, 4/4); every reference proof by `provari check` with
   tablebases (15/15, 15/15, 4/4). `make test-full` is green, including the
   veto.
2. **Reference-only choice. Passed.** `choice.json` was written at
   **2026-12-01T15:33:01Z**, before any candidate run, and follows step 3:
   the two faster threaded configurations are excluded at the instability
   limit, the walk is empty, `m1t` is chosen, and `m1` misses the 0.95
   single-thread threshold. The report states the timestamp and the rule.
3. **Protocol. Passed.** `v0.5.0` version gate, 192 MB, 10 s, seed 0,
   gated 3-4-5 manifest, one process at a time, one host and session;
   `P = 4`, `N = 1`, 5 repeats above one thread and 3 at one thread are in
   every row's `env.json` and in the ledger footnote.
4. **No shopping. Passed.** Both rows are recorded as measured, including
   the threaded configurations' instability and the held-out miss. No cap,
   set or configuration changed after the choice; `best-v1` was not edited;
   no earlier row or footnote was rewritten.
5. **Scope. Passed.** No candidate (Rust) source change. The code change is
   `bench/run_bench.py`'s `SET_SHA256` gate and `bench/test_bench.py`'s
   threaded reference-command and set-gate tests; the grid driver is
   plan-local under `measurements/plan8/`. No upgrade, no candidate threads
   or tablebases, no default switch (`G11`).

## Scope changes and problems

- **`best-v1` is a superset of `goal-v1`**, not a different best command:
  the choice is `N = 1`. The four extra members are cap-boundary cells that
  proved on this faster host. The extra members also move the every-5th
  split: `core` is held-out in `goal-v1` and strong in `best-v1`. The two
  rows therefore have different sets even though the reference argv is the
  same; the report and ledger say so.
- **The threaded configurations were faster and excluded.** This is the
  pre-registered outcome, not a post-hoc preference: the instability limit
  is what decides, and "threads give provari nothing at 10 s" is too strong
  a statement — they gave speed and lost reproducibility. The multi-thread
  score equals the single-thread score *because the chosen best is
  single-threaded*, which is the finding.
- **`m2t` has one extreme spread** (`18985b7b1ff9`, spread 4.165): the
  five walls span more than five times the median. The 5-repeat sample is
  small, and the cell is counted as unstable, never given a factor. No
  re-run was taken; a re-run chosen after seeing the number would be
  shopping.
- **Held-out delta is +1.3131**, above the initiative's `<= strong + 0.15`
  guideline. That guideline belongs to the `matched-v1` split; plan 8 does
  not gate on `best-v1` held-out. It is recorded as a finding.
- **Single-thread refresh moved 2.971 → 2.837** across sessions and hosts;
  it is a new row, not a factor against the foundation row. The reference
  and candidate were re-measured together in this session.
- **The set-digest gate is new for all sets.** `docs/bench.md` already
  described the sets as driver-gated; only the corpus/high200 and the set
  fields were enforced before. `SET_SHA256` now refuses an edited
  `goal-v1`, `matched-v1`, `guard` or `best-v1` before it is parsed.

## Missing tests

The grid driver has no unit test: it is a plan-local measurement script,
and the plan scopes tests to the driver's threaded reference shape and the
new set gate, both covered in `bench/test_bench.py` (`make test` runs
them). The row arithmetic is the existing driver's, exercised by every
row; no new proof shape was introduced.

## Open parts and next steps

- The multi-thread scoreboard line now exists at **2.280** (15/24) and is
  far from `<= 0.5`. The next lever is candidate-side parallelism
  (`parallel`) or another tree lever, not a provari configuration: the
  grid says the reference's best usable configuration on this host is
  single-threaded.
- `G11` (default switch) remains planned and unexecuted; until it runs the
  candidate side of both rows is the historical `--guide hand` default.
- Option 1: plan and execute `G11`, then re-read both scores with the
  model default.
- Option 2: open `parallel` for candidate threads, with this report's
  reference configuration (`m1t`) and `best-v1` as the starting point.
- Option 3: run the documentation audit, including the `decisions.md`
  budget finding carried from report 7.
