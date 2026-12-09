# Report 4 — S3: the mixed version re-read, repeats sized per band

**Plan:** [plan4](plan4.md). **Session:** execution, 2026-12-09.
**Elapsed time:** ~1.2 h in one sitting: preflight and tool ~5 min
(14:06–14:11 UTC); A/A and A/B 54 min (14:11–15:06); landing, stress and
rows 12 min (15:09–15:18); docs ~20 min.
**Status:** executed; gates 1–5 and 7 passed, **gate 6 failed** on its
"20/20, no unstable" clause only; **adopted on question 12** (owner,
Direction, in session).

## Owner summary

1. **Did it work?** Yes. The faster start-up landed, with the same search,
   and every proof was accepted. It missed one bar set in advance: two
   positions were flagged too noisy by today's program's own runs. You
   chose to adopt anyway.
2. **Where are we?** Headline **0.979x** provari's time on one thread, down
   from 1.083x, target below 1.0x: reached on the strong positions. The
   milestone still waits for the closing checks.
3. **Surprise.** The noise flag struck again. With 20 runs, one slow run
   of today's program (0.70 s on a 0.45 s position) was enough to flag
   it. The long positions read only 0.13% slower, well under the 0.5% bar.
4. **Needed from you.** **Direction (question 13): close `solo` now at
   0.979x?** The rest of closure is the goal score re-read, the audits
   and the closing report. More work on the long positions (still 1.14)
   would come after that. Recommendation: yes, close. A 2% margin is
   thin, but closure re-reads the score anyway, and another round of
   near-noise levers is the loop audit 8 warned about. If you say
   nothing: yes.
5. **Next.** Plan 5 closes `solo`: the multi-thread score with the new
   program, the three audits, the closing report.

## Goal and verdict

Goal: re-read plan 3's `mixed` against `base` with 5 repeats on the 7 short
cells and 20 on the other 13, and adopt it if it passes. Against the plan's
estimate: short ~0.74 → **0.7296** (all 7 medians), long 1.002–1.006 →
**1.0013**, strong 20 ~0.90 → **0.8975** (all 20 medians), adoption ~85%
→ missed on the noise flag and adopted on question 12. The booked
headline, `final` against provari, is **0.9791** (plan's ~0.98).

## Gates

| Gate | Rule | Result |
| --- | --- | --- |
| 1 Correctness | every claim accepted by both checkers | **pass**: A/A 19/19, A/B 18/18, the 4 re-run proofs, stress 15/15, rows 28/28 ours (and 28/28 provari's by `provari check`); no veto |
| 2 Tests | steps 0, 1, 4 green, design 1's tests | **pass**: `make test` at HEAD, with the tool and after landing; `--features bundled-data`; `make test-full` once (veto: fixtures accepted, controls rejected); 4 new tests in `CellRepeatsTests` |
| 3 Identity | digests as booked; A/B counters, mate, `.pvr` on 20; `final` = `mixed` | **pass**: `64012768…`, `a7844942…`; counters and mate 20/20; `.pvr` 18/18 claimed equal, `69b3` and `e026` re-run equal; `final` `a7844942…` |
| 4 Mechanism | plan 3's reading, by digest | **stands**: same bytes |
| 5 Host resolution | A/A long \|r − 1\| ≤ 0.004, short ≤ 0.02, ≤ 5 unstable | **pass**: long 0.9989, short 0.9864, 1 unstable (`e026`) |
| 6 Keep | ≤ 0.99, 20/20 and no unstable, counters equal, long ≤ 1.005 | **fail**: 0.9297, counters, long **1.0013** pass; **18/20**, `69b3` and `e026` unstable |
| 7 Rows | held-out coverage ≥ reference's and ≤ strong + 0.15; guard ≤ 1.05 | **pass**: held-out 0.9424, 5/5; guard 0.9417; strong **0.9791** < 1.0 |

## Results

Evidence: [`measurements/plan4/`](measurements/plan4/README.md); commands
in `readings.sh`, the gate reading in `gates.json`.

- **A/A** (`base` vs `base`): 0.9951 on 19; short 0.9864, mid 1.0007,
  long 0.9989. `e026` is flagged unstable at 5 repeats (spread 0.35).
  Plan 2 flagged none at 5.
- **A/B** (`base` vs `mixed`): 0.9297 on 18; short 0.7994, mid 1.0174
  (`3f93`), long 1.0013 (cells 0.9912–1.0055, so plan 3's 1.0142–1.0172
  outliers are gone). All 20 medians 0.8975. The short cells under 0.1 s
  gain 3.1–7.4 ms each. `4610`, `3f93` and `69b3` pay +3.0 to +5.4 ms
  past the copy, the ~4 ms the mechanism predicts.
- **Unstable cells.** `69b3`: `base`'s 20 runs span 0.447–0.700 s around a
  0.455 s median (one run +54%), and `mixed` reads 1.0119 on medians.
  `e026`: `base` spread 0.23, medians 12.8 → 5.4 ms. Both flags come from
  the reference side.
- **Rows** (`final` against provari `m1t`, 3 repeats): strong **0.9791**,
  20/20 vs 20/20, against 1.0828 last (parallel plan 3, same host). Over
  the same 12 cells of 0.5 s or more 1.1396 → 1.1369. Over the 7 under
  0.2 s 1.0344 → 0.7771. Our side's mates, nodes and `child_evals` equal
  parallel plan 3's. Held-out 0.9424 (5/5), guard 0.9417. Both programs
  ran ~4.5% faster on long cells than in parallel plan 3, which the
  same-session ratio cancels.
- **Threaded claims** on `final`, defaults (8 threads): 15/15 accepted by
  both checkers; `dfc0` (0.55 s) copies the tables under 8 readers.

## Scope changes

- **Adopted on question 12** (Direction, owner, in session), not on
  question 11: gate 6 missed on "20/20, no unstable", not on the long
  band. The gate is reported as failed.
- `readings.sh` adds a `gates` step that reads gates 1, 3, 5 and 6 from the
  rows (no runs). `pvr-unclaimed` is plan 3's one-off, now a step that also
  runs both checkers on the re-run proofs (Detail).
- The A/B read `$BINS/mixed-patch`, rebuilt this session, with the booked
  digest.
- `gotchas.md`: the borrowed-tables entry, plus the noise-flag entry
  rewritten with this result; three entries tightened to stay within
  budget. `architecture.md`: `dfpn/` 23 files (+ `features`), `guide/` 21
  (+ `nnue/weights`).

## Problems, open parts, missing tests

- **The unstable flag measures the worst run, not the noise.** At 20
  repeats one slow run trips it on a 0.45 s cell, and at 5 on a 13 ms
  cell. A keep gate with "no unstable" can fail whatever the change does.
  This is the second plan in a row it decided.
- The headline's margin is 2.1%. This session's A/A put the all-20
  median ratio at 0.985 for one binary against itself, mostly from the
  short cells.
- Not run: the multi-thread score with `final` (closure, done item 5).
  Not tested: `settle` under a refused allocation. Not measured: cold
  page cache, a `hugetlb = 0` host, x86.

## Next steps

1. **Plan 5, closing `solo`** (question 13's default): the multi-thread
   score with `final`, done items 4–6, the three audits, the closing
   report.
2. **The noise flag** (Detail, a tool change with a test): flag on a
   trimmed spread (drop each side's slowest run, or use the interquartile
   range) and report the raw spread beside it. Do this before the next
   keep A/B, so a gate can count every cell.
3. A change to the problem itself, for the long positions (1.14): report
   2's option 3, the tables in a 2 MB-aligned section of the binary. It
   removes both the copy and the small pages, and needs a file-backed THP
   probe first. Then lever 1 (longer proofs).
