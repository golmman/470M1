# Report 2 — S3: the learned guide's weight tables read in place

**Plan:** [plan2](plan2.md). **Session:** execution, 2026-12-08.
**Elapsed time:** ~1.3 h in one sitting: preflight, change, tests and
builds ~40 min; measurements 18 min (20:54–21:12 UTC); docs ~25 min.
**Status:** executed; gates 1–4 passed, **gate 5 failed**, so gates 6–7
were not read and the change is **not adopted**.

## Owner summary

1. **Did it work?** Partly. Reading the guide's data in place cut our
   start-up from 12.7 ms to 5.1 ms, with the same search and every proof
   accepted, but it is not adopted: on this machine two runs of the same
   program differed by 0.6%, above the 0.4% we set in advance, so the
   comparison could not decide.
2. **Where are we?** Headline unchanged: **1.083x** provari's time on one
   thread, target below 1.0x. The comparison that could not decide read
   0.908 of today's program, about 0.98x provari's on paper; long
   positions were 1.9% slower.
3. **Surprise.** The start-up cut was 7.6 ms, more than the 5–7 ms
   expected. The same-program check failed on the shortest positions: one
   of 11 ms moved 9% between two runs of the same program.
4. **Needed from you.** **Direction (question 9): next, a mixed version
   that reads the data in place at start-up and copies it onto large
   memory pages once a search runs long?** It should keep the start-up cut
   without the 2% loss on long positions; the later milestones are long
   searches. Recommendation: yes, with a same-program check sized for the short
   positions. If
   you say nothing: yes. Question 8 stays open; it matters only if the
   mixed version fails.
5. **Next.** Plan 3: the mixed version, its same-program check first.

## Goal and verdict

Goal: stop copying the network's two weight tables (64.4 MB) on every run
and adopt only if the strong-20 wall A/B pays for the per-node cost. The
mechanism worked as designed (start-up −7.6 ms, tree unchanged). The keep
decision was not reached: gate 5 found this host's A/A outside its bar, and
the plan says that means no keep-rule A/B here. The plan expected ~1.00
on the headline (range 0.97–1.05); the diagnostic A/B, scaled onto the
headline, reads 0.983, inside that range.

## Gates

| Gate | Rule | Result |
| --- | --- | --- |
| 1 Correctness | every claim accepted by both checkers | **pass**: A/A 20/20, A/B 20/20, `470MI check` and `provari check`; no veto |
| 2 Tests | `make test`, `--features bundled-data` green, new test, `// SAFETY:` | **pass**: both green with the change, `make doc` clean; `the_embedded_tables_are_borrowed_not_copied` and `from_static_checks_the_whole_file` added; one `unsafe` (`as_i8`) with its note |
| 3 Tree identity | `tree-v1`, repeats, every A/B cell, `.pvr` bytes | **pass**: 48/48; guard repeats equal within and across binaries; counters equal on all 20 A/B cells; `.pvr` 20/20 + 3/3 equal |
| 4 Start-up | `e026` ≥ 2.5 ms below `base`, A/A ≤ 0.3 ms | **pass**: −7.60 ms (12.70 → 5.09), A/A −0.07 ms |
| 5 Host resolution | A/A \|r − 1\| ≤ 0.004, ≤ 5 unstable | **fail**: 0.9942 (\|r − 1\| = 0.0058), 0 unstable |
| 6 Keep | ≤ 0.99, 20/20, no unstable, long ≤ 1.02 | not read (gate 5); diagnostic below |
| 7 Rows | booked rows | not run: nothing adopted |

## Results

Evidence: [`measurements/plan2/`](measurements/plan2/README.md); commands
in `readings.sh`, the change in `borrow.patch`.

- **Start-up** (`e026`, one thread, 20 interleaved, median): wall 12.70 →
  5.09 ms, page faults 2,753 → 1,153, user 3.10 → 1.78 ms, system 9.34 →
  3.19 ms. On `4445` (60 ms) the cut is 4.4 ms: the binary's own search
  time rose 49 → 52 ms, so part of the cut returns as first touches of the
  table pages inside the search. With defaults (8 threads) `e026` reads
  10.14 → 5.08 ms.
- **A/A** (`base` vs `base`, strong 20, 5 repeats): 0.9942. The long band
  reads 0.9978; the miss comes from the short cells (0.9862), led by
  `e026` (0.909) and `ae87` (0.959), both under 16 ms. A 5-repeat median
  on an 11 ms cell does not resolve 0.4% of the geomean on this host.
- **A/B, diagnostic** (`base` vs `borrow`, same shape): **0.9081**, 20/20,
  0 unstable, counters equal on every cell. Short 0.7358 (−2.5 to −7.7 ms
  per cell), mid 1.0068, long **1.0188** with time per node 1.0215; every
  long cell 1.0107–1.0246. Had gate 5 passed, gate 6 would have passed on
  the geomean and narrowly on the long bar (1.0188 ≤ 1.02).
- **Per-node cost.** The long cells' +2.2% per node matches the plan
  probe's +1.7% with `hugetlb = 0`: the borrowed tables sit on the
  binary's 4 KB file pages instead of the copy's 2 MB pages.

## Scope changes (Detail)

- Start-up: one `ab.py` run with three interleaved sides (`base`, `base2`
  = the same binary, `borrow`) instead of an A/A pair first; gate 4 read on
  the `--threads 1 --memory 192` arm (the headline's shape); the defaults
  arm ran `--threads 8` on CPUs 0–7 as a diagnostic.
- The A/B ran chained after the A/A, before the A/A was read; it is
  reported as a diagnostic only.
- The change is not adopted: it is kept as `borrow.patch` (`build_bin.sh
  NAME HEAD borrow.patch` reproduces `borrow`'s digest) and the worktree is
  back at HEAD. `make test-full` was not run (plan: only if adopted);
  HEAD's `make test` was green in preflight.

## Problems, open parts, missing tests

- **Gate 5 is mis-sized for this host.** Its 0.004 bar on a 5-repeat
  strong-20 geomean is dominated by the 7 short cells. A lever whose gain
  sits in those cells cannot be read by it, however large the gain.
- The long-band cost (+1.9% wall) sits right at question 8's line; the
  design's no-huge-page choice (design 4) is the cause.
- Not seen: cold page cache, a `hugetlb = 0` host (start-up ~22 ms, more
  to gain, no per-node loss), x86, multi-thread rows.

## Next steps

1. **Plan 3, the mixed version** (question 9's default): `from_static` at
   start-up, then one copy of both tables into owned memory (huge pages)
   at a node or time threshold, swapped at a point the search already
   synchronises; tree unchanged. Estimate: the short band's ~0.74 kept,
   long back to ~1.00; headline ~0.97 on paper. Cheapest decisive
   experiment: the copy on a fixed node count, `ab.py` on `e026` and
   `dfc0`, before any threshold tuning.
2. Its gate 5 pre-registered per band: the A/A long band within ±0.004 and
   the short band within ±0.02, with 10 repeats on the 7 short cells.
3. Alternative that changes the formulation: lay the two tables out at
   build time in their own 2 MB-aligned section and ask for huge pages on
   that mapping (`MADV_HUGEPAGE` on file-backed text needs a kernel with
   file THP; probe first). Then lever 1 (longer proofs) as planned.
