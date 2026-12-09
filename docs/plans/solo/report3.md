# Report 3 — S3: the guide's tables read in place, copied once a search runs long

**Plan:** [plan3](plan3.md). **Session:** execution, 2026-12-09.
**Elapsed time:** ~1.1 h in one sitting: preflight, change, tests and
builds ~10 min (13:06–13:15 UTC); measurements 33 min (13:15–13:48);
docs ~20 min.
**Status:** executed; gates 1–3 and 5 passed, gate 4 passed except its
same-program clause (the owner said continue), **gate 6 failed**, so the
change is **not adopted** and no row was booked.

## Owner summary

1. **Did it work?** Partly. The mixed version kept the start-up cut
   (7.2 ms) and most of the speed on long positions, with the same search
   and every proof accepted. It is not adopted: two of the shortest
   positions were too noisy to count, and the long positions were 0.57%
   slower, just over the 0.5% bar set in advance.
2. **Where are we?** Headline unchanged: **1.083x** provari's time on one
   thread, target below 1.0x. Over all 20 positions this comparison reads
   0.903 of today's program, about **0.98x** provari's on paper; plan 2's
   version read 0.908 with long positions 1.9% slower.
3. **Surprise.** The noise flag, not the program. With 10 runs a position,
   today's program alone varied enough on two 12–14 ms positions to be
   flagged, so "all 20 counted" could fail whatever the change did.
4. **Needed from you.** **Direction (question 10): re-read the same two
   programs with no code change and the same bars, but 5 runs on the 7
   short positions and 20 on the 13 longer ones?** Five runs flagged none
   in plan 2. Twenty runs make the long reading about twice as sharp.
   Recommendation: yes. If you say nothing: yes.
5. **Next.** Plan 4, the re-read. If it passes, the booked rows follow.

## Goal and verdict

Goal: read the embedded weight tables in place and copy them once into
owned memory (2 MB pages here) after 100 ms of search, with the tree
unchanged. The mechanism worked as designed. Start-up −7.21 ms. The huge
pages are as many as `base`'s. On `dfc0` the copy costs nothing
measurable against `base` and wins 1.05% against `borrow`. Counters and
`.pvr` bytes are equal on every cell. Against the plan's estimate: strong
20 ~0.90 → **0.9028** (all 20 medians), short ~0.74 → **0.7373**, headline
~0.98 → **0.978** on paper; long ~1.0015 → **1.0057**, over its bar.

## Gates

| Gate | Rule | Result |
| --- | --- | --- |
| 1 Correctness | every claim accepted by both checkers | **pass**: A/A 19/19, A/B 18/18, `470MI check` and `provari check`; no veto |
| 2 Tests | step 2 green, new tests, one `unsafe`, files under budget | **pass**: `make test`, `--features bundled-data` and `make doc` green with the change; 3 new tests (format.rs copy test, `the_table_copy_keeps_the_counters`, `threads_prove_a_win_while_the_tables_copy`) and plan 2's two; one `unsafe` (`as_i8`) with its note; `model_guide.rs` 8.5 KB of code after the split, largest touched file 8.6 KB |
| 3 Tree identity | `tree-v1`, repeats, every A/B cell's counters, mate, `.pvr` | **pass**: 48/48; guard repeats equal within and across binaries; counters and mate equal on 20/20 A/B cells; `.pvr` 18/18 claimed equal, the 2 unclaimed re-run equal |
| 4 Mechanism | (a) `e026` ≥ 5.0 ms below, A/A ≤ 0.3 ms; (b) huge pages ≥ `base` − 4 MB; (c) `dfc0` ≤ 1.005 and ≤ 0.99 vs `borrow` | **(a) partial**: −7.21 ms, A/A **+0.53 ms** (miss); (b) **pass**: 264,192 kB each; (c) **pass**: 0.9955, 0.9895. The owner chose to continue (Direction, in session) |
| 5 Host resolution | A/A long \|r − 1\| ≤ 0.004, short ≤ 0.02, ≤ 5 unstable | **pass**: long 0.9982, short 1.0028, 1 unstable (`e026`) |
| 6 Keep | ≤ 0.99, 20/20, no unstable, long ≤ 1.005, counters equal | **fail**: 0.9666 and counters pass; **18/20**, `ae87` and `e026` unstable, long **1.0057** |
| 7 Rows | as plan 2's gate 7 | not run: nothing adopted |

## Results

Evidence: [`measurements/plan3/`](measurements/plan3/README.md); commands
in `readings.sh`, the change in `mixed.patch`.

- **Start-up** (`e026`, one thread, 20 interleaved, median): 11.82 →
  4.61 ms, faults 2,755 → 711. On `4445` (60 ms) −4.87 ms. With defaults
  (8 threads) `e026` 10.51 → 5.00 ms. The A/A miss comes from one slow
  `base` run (its spread 1.16) and a 0.53 ms gap between the two medians,
  against a 7.21 ms effect.
- **The copy mid-search** (10 interleaved): `4610` (128 ms) 1.0013,
  `3f93` (238 ms) 1.0190 (+4.5 ms, the plan's ~+4 ms past `T`), `dfc0`
  (3.1 s) 0.9955 against `base` and 0.9895 against `borrow`.
- **A/B by band.** Short cells, `mixed` − `base`: −6.9 to −2.7 ms on the
  6 under 0.1 s, +3.3 ms on `4610`. Long cells 0.9973–1.0172. The excess
  sits in `18985` (1.0142), `db6a` (1.0137) and `c2bf` (1.0172, +97 ms on
  5.7 s), far above the ~4 ms a copy can cost. `dfc0` reads 1.0009 here and
  0.9955 in 3(c). So the 1.0057 mixes a small real cost with this host's
  noise; one reading cannot split them.
- **Unstable cells.** The driver flags a cell when the reference side's
  spread (max − min over median) reaches 0.20. With 10 repeats `base` alone
  reached it on `e026` in the A/A (0.41) and on `ae87` (0.20) and `e026`
  (0.25) in the A/B. Plan 2's 5 repeats flagged none.

## Scope changes (Detail)

- Gate 4(a)'s A/A clause missed; the owner chose to continue (Direction,
  in session). Recorded here; the gate is reported as missed.
- `copy_tables` is `pub(crate)` and `tables_copied` test-only, not `pub`:
  nothing outside the crate calls them (`pub(crate)` by default).
- `pvr-unclaimed.json`, a one-off: the two unstable cells wrote no A/B
  claim, so both binaries re-ran them once to finish gate 3.
- The change is kept as `mixed.patch` (reproduces `mixed`'s digest). The
  worktree's code is back at HEAD (`patch -R`). `make test-full` was not
  run (plan: only if adopted).
- `architecture.md`'s `guide/` row now lists `nnue/neon/` (20 files): it
  was stale since the NEON kernels landed; a fix at HEAD, not part of the
  change.

## Problems, open parts, missing tests

- **Gate 6's "20/20, no unstable" clause depends on the repeat count.**
  At 10 repeats the 0.20 spread rule trips on 12–14 ms cells from the
  reference side alone. A per-band plan needs per-band repeats.
- **Gate 4's 0.3 ms A/A bar** on an 11 ms cell is under this host's
  start-up noise (one outlier moves a 20-run median by 0.5 ms).
- The long band's resolution: A/A 0.9982, and the bar is 1.005. A 0.07-point
  miss cannot be told from noise in one reading.
- Not tested: `settle` under a refused allocation (stays borrowed by
  construction). Not measured: cold page cache, a `hugetlb = 0` host, x86,
  multi-thread wall.

## Next steps

1. **Plan 4, the re-read** (question 10's default): `base` vs `mixed`
   from `mixed.patch`, no code change, the same gates 1–3 and 6. Repeats
   by band: 5 on the 7 cells under 0.2 s, 20 on the 13 above. A/A first,
   same shape; gate 5 per band as here. Estimate: short ~0.74, long
   1.002–1.006, so it passes iff the long cost is under 0.5%. About 1 h.
2. **If the long bar still misses:** question 8's line is 2%, and this
   loss is 0.6%. Adopting would then be a Direction call on the long bar
   alone.
3. A version that changes the formulation (report 2 option 3): put the
   two tables in a 2 MB-aligned section of the binary and ask the kernel
   for huge pages on it. That removes both the copy and the small pages.
   It needs file-backed THP, so probe the kernel first. Then lever 1
   (longer proofs).
