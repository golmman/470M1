# Report 16 — `G8`: the 1 MB auto memo

**Plan:** [`plan16.md`](plan16.md) (`G8`, retire the 32 MB memo). **Session:**
execution, 2026-12-06. **Elapsed time:** ~2 h, including two builds, the
census, the table sweep, the gates, the wall, the instructions, the row,
held-out and the guard. **Status:** executed on aarch64. The memo default is
1 MB; one `goal-v1` row is booked.

## Owner summary

1. **Did it work?** Yes. The learned guide's saved-position memory is now
   1 MB instead of 32 MB; the same search costs about 1.8% less wall on four
   measured positions and moved no node, number or proof byte.
2. **Where are we?** **1.07x** provari's time on one thread, 19/20 proved,
   target below 1.0x. The previous reading on this machine was 1.09x.
3. **Surprise.** A 144 MB table (from 128) cuts one measured position's
   search by 22% and already moves the hand-guide tree, so the next lever is
   the table, not the memo.
4. **Needed from you.** One Goal question: may a later plan treat the table
   size as a tree change and replace the hand guard's "counters and proof
   bytes identical" clause with a wall/claims guard? **Recommendation: yes** —
   the table lever is worth 2–4% and the guard exists to catch slowdowns, not
   to freeze the table. If you say nothing, the table lever waits and this
   plan's change stands.
5. **Next.** If nothing, a table-lever plan: 128 -> 144 MB, sized on the
   `goal-v1` strong 20 with its own guard.

## Goal and verdict

Goal: retire the learned guide's 32 MB memo, return its share to the proofs,
keep the table at 128 MB, and adopt 1 MB only if the four-cell wall clears
the keep rule. **Met.** The auto size is 1 MB when the proof share has a
surplus and 0 otherwise; `--memo` keeps its explicit override. The four-cell
wall is **0.9825** with identical counters, the `goal-v1` row is **1.0698**
(19/20), and the hand guard is byte-identical. The milestone is not reached.

## Results

Evidence: [`measurements/plan16/`](measurements/plan16/README.md); host,
binaries, pinning and digests in `env.json`.

- **Memo A/B** (`memo_ab.json`). The same baseline binary with `--memo 1` and
  `--memo 32`, four cells, three interleaved repeats: factors 0.9843 / 0.9770
  / 0.9571 / 0.9392 (`18985` / `1afa` / `db6a` / `core`), geomean **0.9643**,
  trees identical. The plan's probe read 0.9785; both clear the keep rule.
- **Size sweep** (`memo_sweep.json`). 0/1/2/4/8/16/32 MB, one run per cell:
  1 MB is **0.9982** of 0 MB (within the pre-registered 0.005), 32 MB is
  1.0016 of 0 MB. The 1 MB memo keeps most hits (36k of 177k on `core`).
- **Table sweep** (`table_sweep.json`, diagnostic only). A temporary build
  with the table forced to 144/160/176 MB, memo off, against 128 MB. `1afa`
  model falls from 2,395,622 to 1,883,961 nodes and from 5.37 to 4.18 s at
  144 MB; `18985`, `db6a` and `core` do not move. Hand `db6a` moves from
  3,553,009 nodes (128) to 3,670,147 (144) and 3,479,710 (160). **Not
  adopted**: a bigger table is a tree change and breaks the hand guard.
- **Profiles** (`perf_record.json`). `perf record cycles:u`, memo 32 vs 1:
  `step` falls 11.9% -> 10.3% on `core` and 13.2% -> 11.1% on `dfc0`; the
  memo's cache cost, not its saved work, is the lever.
- **Gate 2, memo tree identity** (`gate2.json`). 10 cases, 0 moved: five
  cells at `--seconds 60 --evals 200000` and at 10 s with a proof, `--memo 1`
  against `--memo 32`; equal counters, `child_evals`, mate and `.pvr` sha256.
- **Gate 3, hand guard identity** (`gate3.json`). 3 cases, 0 moved: baseline
  against candidate, `--guide hand`, `--seconds 60 --evals 100000000`, with a
  proof; equal counters, `child_evals`, mate and `.pvr` sha256.
- **Tests.** `make test`, `make test-full` and `make veto` passed. No new
  dependency, no `unsafe`, no table, search, proof-format or checker change.
- **Wall** (`wall/`, `wall.json`). Baseline against candidate, four cells,
  10 s, 3 interleaved repeats: `18985` **0.9767**, `1afa` **0.9882**, `core`
  **0.9842**, `db6a` **0.9808**; geomean **0.9825**; counters and coverage
  4/4 identical. The keep rule (`<= 0.99`) clears, so the row is booked.
- **Instructions** (`instructions.json`). Per node: instructions **1.0083**
  (1 MB does slightly more network work), cycles **0.9798** (all four fall),
  callgrind `Ir` **1.0002** (short deterministic cap). The wall gain is the
  cycles cut, as expected: fewer cache misses, a little more work.
- **Row** (`goal-strong/`). Coverage **19/20**; geomean **1.0698** over the
  19 claimed cells; `1051b3d28a27` censored, bound **1.1091**; no unstable
  cell. Factors in cell-id order 1.1354 / 0.9762 / 1.0184 / 0.8288 / 0.9139 /
  0.9906 / 1.2598 / 0.9013 / 1.2553 / 0.7127 / 1.0128 / 1.1250 / 1.3257 /
  1.2200 / 0.9691 / 1.1291 / 1.3248 / 1.4821 / 1.0582. Lengths against the
  same-session reference mates 28/23, 37/37, 23/23, 18/18, 13/15, 17/17,
  29/25, 17/21, 31/24, 27/35, 11/11, 7/7, 31/31, 37/36, 13/13, 20/19, 24/24,
  34/32, 7/7; `child_evals` 15.66M / 31.42M / 0.10M / 1.84M / 0.39M / 0.87M
  / 11.59M / 3.75M / 22.86M / 30.11M / 0.08M / 0.02M / 31.93M / 47.48M /
  0.78M / 8.03M / 19.76M / 28.08M / 0.002M. Every claim (19/19) was accepted
  by `470MI check` and `provari check`; every reference proof (19/19) by
  `provari check` with tablebases.
- **Held-out, after strong** (`goal-held-out/`): 5/5, geomean **0.9872**,
  delta **−0.0826** vs strong; every claim accepted.
- **Guard** (`guard/`): `--guide hand` 3/3, geomean **0.9542** (`<= 1.05`).
  Candidate against baseline (`guard-baseline/`) is 3/3 with identical
  counters; `core` 1.005 and `db6a` 1.000, while the 0.12 s `1eb` cell is
  bimodal at ≈0.115/0.14 s and lifts the geomean to 1.0698. The determinism
  check holds: every completed candidate search has identical counters across
  the three repeats; the censored cell's differ only at its 10 s cut.

## Scope changes and problems

- **Instructions cap (Detail).** The plan's wall shape runs a deterministic
  `--seconds 60 --evals 200000`, but at 60 s the proofs need 90 MB and the
  memo is 0 on both sides. The perf pass therefore uses the completing 10 s
  search (memo active, identical work); callgrind keeps a 200k-eval cap so
  it finishes. This is the plan14/15 gate's shape, adjusted to keep the memo
  on.
- **Table sweep (Detail).** The forced-table builds are diagnostics in
  `/tmp`; their code is not in the row candidate. The finding is reported for
  the Goal question, not adopted.
- **Guard-baseline noise (Detail).** `1eb80b92f92c` completes in 0.12 s and
  its wall is bimodal; direct repeats put both binaries in the same two
  bands. The guard's own gate (0.9542) and the identical counters are the
  evidence; the baseline wall is a diagnostic.

## Blind spots

- Four cells for the wall, one aarch64 host; the row is the 20-cell reading.
- `perf` counts Firestorm only; callgrind stops at 200k evals.
- The memo's sign may differ on x86 and on a non-`dotprod` aarch64; 1 MB is
  the portable compromise and `--memo` keeps its override.
- The table sweep forced the table size without changing the code path's
  allocation shape; it sizes the next plan, not a product build.

## Missing tests

None. The auto path is covered at 192/10, 192/30, 192/60, 64 and 16 MB and
the total; the explicit override keeps its clamp test. No new dependency or
`unsafe`.

## Open parts and next steps

- **Option 1 (recommended): the table lever.** 144 MB cut `1afa` by 22% in
  the diagnostic and moved the hand tree on `db6a`. Cheapest decisive check:
  a 144 MB build on the `goal-v1` strong 20 with a wall/claims guard and a
  fresh hand baseline.
- **Option 2:** re-read the 1 MB memo on x86 and on a non-`dotprod` aarch64,
  to test the fallback and the portability of the sign. Cheapest decisive
  check: the four-cell wall on each host.
- **Option 3:** the numbers step, now second to the table.

**Follow-up prompt (option 1):** "Execute an execution session in `guided`,
item G8, on the table lever: size a 144 MB table on the goal-v1 strong 20
with a wall/claims guard."
