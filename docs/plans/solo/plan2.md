# Plan 2 — S3: read the learned guide's data in place

**Item:** S3 (levers), lever 2 of [report1](report1.md) ([initiative](initiative.md)).
**Session:** plan 2026-12-08, HEAD `7b7d186`; executed 2026-12-08. **Status:** executed, not adopted ([report2](report2.md)).
**Report:** `report2.md`; evidence in `measurements/plan2/`.

## Goal

Stop copying the embedded network's two weight tables (67.5 MB of the
69 MB file) on every run: the search reads them where the binary already
holds them. The tree stays the same; adopt only if the strong-20 wall A/B
pays for the cost to each node.

**Readback.** Goal: single-thread score below 1.0 with defaults and
`--threads 1`. Headline: 1.083x provari's time (8-core VM, parallel
plan 3). This plan should take it to about 1.00x through the short
positions. Question 7 had no answer, so its default applies (this lever),
and question 6's default holds (a start-up cut counts).

**Expected.** A gain, smaller on long positions. Plan 1's sizing with the
probes below: a 5–7 ms cut per run and +1.7% per node on positions of 0.2 s
or more read 1.011–0.970. Central **~1.00**, range 0.97–1.05. Confidence
medium on the per-node cost, low on the cut: it depends on how many of the
embedded pages a search touches.

## Probes (read-only, 2026-12-08, host `0a94a44e9403`)

| Fact | Value |
| --- | --- |
| Host | `solo` plan 1's 8-core VM, 4 KB pages, THP `madvise`; glibc 2.43 with `glibc.malloc.hugetlb = 1` (`ld.so --list-tunables`), so large `malloc`s get 2 MB pages |
| Code | `Network::parse` (`guide/nnue/format.rs`) copies `threats` (31.4 MB) and `piece_squares` (33.0 MB) into `Vec<i8>` through `Reader::many`; provari's `from_bytes` is the same code. Stacks are rearranged (~1.6 MB) and stay copied |
| Pages | During `dfc0`: our copied tables are a 66 MB anonymous mapping, 63.5 MB on huge pages (provari's alike); the embedded copy is in the binary's `r-xp` mapping, 4 KB pages, not THP-eligible, 69.8 MB resident (the parse reads it all) |
| Start-up | `e026`, 15 interleaved, medians: defaults 11.14 ms (user 2.81, sys 8.27, 2,780 faults); `--guide hand` 1.64 ms (264 faults); defaults with `hugetlb=0` 21.81 ms (19,050 faults) |
| Per node on 4 KB pages | `dfc0`, 3 interleaved: `ms` 3,092 with `hugetlb=1`, 3,145 with `hugetlb=0` (+1.7%), counters equal |
| Kernels | the row and dense kernels use unaligned loads (`vld1*`, `loadu`), so the embedded copy's alignment of 1 suffices |
| Sharing | threads share one `Arc<Network>` (`dfpn/model_guide.rs`) |
| Digests | already opt-in (`--data-digest`); not on a timed run |

## Design (Detail, recorded)

1. `Network::threats` and `piece_squares` become `Cow<'static, [i8]>`. A
   new `Network::from_static(&'static [u8])` borrows both from the input;
   `from_bytes` and `load` keep owning, so a named `--network` file is
   unchanged. Parsing still checks the header, the lengths and the trailing
   bytes; only the copy goes.
2. The `u8` to `i8` view is one `unsafe` `slice::from_raw_parts` in
   `format.rs` with a `// SAFETY:` note (same size, alignment 1, every bit
   pattern valid). No new dependency.
3. The app's embedded path (`app/data.rs`) calls `from_static`. Kernels and
   call sites take `&[i8]` through `Deref`, once per call, not per row.
4. No huge-page arm: the copied tables are already on huge pages here, and
   the binary's file-backed mapping cannot get them reliably at start-up.
   A hybrid (borrow first, copy later) waits for this plan's split.

## Steps

0. **Preflight (15 min).** `env.json` (`PD19`, including the glibc tunable
   and THP settings); `make test`; build `base` from HEAD with
   `build_bin.sh` (expected equal to `final` `64012768…`).
1. **Change (45 min).** Design 1–3. Unit test in `format.rs`: a synthetic
   zero-weight `PRV2` file, leaked to `'static`; `from_static`'s tables
   point inside the input, `from_bytes`'s do not; both evaluate equally on
   two positions.
2. **Tests (20 min).** `make test`; `cargo test --workspace --features
   bundled-data` (its bundled-against-file test pins equal counters).
   Build `borrow` from the worktree with `build_bin.sh`.
3. **Start-up (15 min).** `ab.py`, `base` and `borrow`, defaults and
   `--threads 1 --memory 192`, `e026f93c8241` and `4445f150cfad`, 20 interleaved
   repeats, A/A pair first; wall, faults, user and system time.
4. **Tree (15 min).** `identity.py --bin borrow --expect
   bench/golden/tree-v1.json` and its repeats; `.pvr` bytes against
   `base`.
5. **Wall A/A, A/B (45 min).** `run_bench.py --baseline-bin`, `goal-v1`
   strong 20, 5 interleaved repeats, defaults with `--threads 1`, `--claim`:
   `base` vs `base`, then `base` vs `borrow`; band split printed by the
   driver.
6. **Rows, if adopted (60 min).** `goal-v1` strong vs `m1t`, 3 repeats, as
   plan 1's `readings.sh reading`; held-out 5 after strong; hand guard 3
   cells. Ledger, scoreboard, dashboard. `make test-full` once.
7. **Report (30 min).** `report2.md`, measurement README, history,
   dashboard.

## Gates (pre-registered, in order)

1. **Correctness.** Every claim on the A/B and on booked rows is accepted
   by `470MI check` and `provari check`; a veto stops the plan.
2. **Tests.** Step 2 green, the new unit test included; the `unsafe` site
   has its `// SAFETY:` note.
3. **Tree identity.** `tree-v1` matches; repeats and every A/B cell have
   `base`'s `nodes`, `child_evals` and mate; `.pvr` bytes equal. A mismatch
   stops the plan: the change must not move the tree.
4. **Start-up.** `borrow`'s median wall on `e026` is at least 2.5 ms below
   `base`'s in the same session (A/A within 0.3 ms). Miss: a negative result,
   no wall A/B.
5. **Host resolution.** A/A strong-20 `|r − 1| <= 0.004`, at most 5
   unstable cells; otherwise no keep-rule A/B on this host.
6. **Keep.** Adopt iff `borrow`/`base` strong-20 geomean `<= 0.99`, 20/20
   claimed, no unstable cell, **and** the long positions' ratio `<= 1.02`
   (question 8). Miss: not adopted, no row; the band split is reported.
7. **Rows.** Booked as measured with coverage, length beside the
   same-session mate, and the band split; held-out after strong, coverage
   `>=` the reference's and no more than 0.15 above strong; guard `<= 1.05`
   with counters and `.pvr` bytes equal (the hand guide loads no network).

**Effort** ~4 h; ~1.5 h if gate 4 fails. Overrun: never cut a gate; cut the
second start-up cell first.

## Owner question

**Direction, question 8: if the in-place read speeds up start-up but slows
the long positions by more than 2%, keep it?** The later milestones are
long searches. On this host the 4 KB pages cost about 1.7% per node on one
long position. **Recommendation: no.** Not kept, and a hybrid (read in
place first, copy onto huge pages once a search runs long) is sized for a
later plan. If you say nothing: no.

## Risks, blind spots, non-goals

| Risk | Mitigation |
| --- | --- |
| Long searches lose more than the start-up gains | gate 6's band bar; per-cell split in the report |
| The cut moves into the search as page faults | start-up and strong-20 walls both gate |
| The new `unsafe` view is wrong | `// SAFETY:`, pointer and evaluation unit test, tree gate |
| VM noise on a ~1% band | A/A first; 5 repeats |

Blind spots: one host. A cold page cache (first run after a boot or
rebuild) is not measured. Hosts whose glibc does not put large allocations
on huge pages (`hugetlb=0`) start in ~22 ms today and would gain more, with
no per-node loss, but are not measured. No x86 and no multi-thread reading;
the multi-thread score is re-read at closure.
Non-goals: the initiative's, plus mapping a named `--network` file, the
guide's per-node cost (lever 4), stack layout, model parsing.
