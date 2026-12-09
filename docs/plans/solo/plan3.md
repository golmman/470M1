# Plan 3 — S3: read the guide's tables in place, copy them once a search runs long

**Item:** S3 (levers), plan 2's mixed version ([report2](report2.md) next step 1; [initiative](initiative.md)).
**Session:** plan 2026-12-09, HEAD `8987dc7`; executed 2026-12-09. **Status:** executed, not adopted ([report3](report3.md)).
**Report:** `report3.md`; evidence in `measurements/plan3/`.

## Goal

Search on the embedded weight tables read in place (plan 2's
`from_static`); once a search has run `T = 100 ms`, copy them once into
owned memory, which glibc puts on 2 MB pages here. Short runs keep plan 2's
start-up cut; long runs pay about `T`'s worth of the 4 KB-page cost. The
tree stays the same.

**Readback.** Goal: single-thread score below 1.0 with defaults and
`--threads 1`. Headline: 1.083x provari's time (8-core VM, parallel
plan 3). This plan should take it to about 0.98x, through the short
positions, without plan 2's 1.9% loss on long ones. The kickoff answers
question 9 yes; question 8 stays moot unless this fails.

**Expected.** A gain. Plan 2's per-cell A/B gives reading in place as
7.6 ms saved minus `g(t)`: 0.6 ms at 6 ms of search, 3.6 at 50, 5.1 at
120, then ~2.2% of `t`. A cell past `T` pays `g(T)` + the copy (`c` ≈
7.6 ms) − 7.6 ms: ~+4 ms. Strong 20 against `base`: **~0.90** (0.89–0.92),
and 0.90–0.91 for any `T` from 30 to 150 ms, so `T` is not tuned to a cell.
Long band ~1.0015, short ~0.74; headline ~0.98 on paper (0.96–1.00).
Confidence medium: `c` mid-search is unmeasured.

## Probes (read-only, 2026-12-09, host `0a94a44e9403`)

| Fact | Value |
| --- | --- |
| Host | the same 8-core aarch64 VM as plans 1–2: 4 KB pages, THP `madvise`, `glibc.malloc.hugetlb = 1` |
| Patch | `borrow.patch` applies at HEAD; `/tmp/470M1-bins/{base,borrow}` digests as booked |
| Readers | 4 sites, once per call: `rows.rs` (2), `update.rs` (2); threads share one `Arc<Network>` |
| Tick | `tick` and `tick_together` read the wall every 1,024 nodes (~1.8 ms) |
| Budget | `dfpn/model_guide.rs`: 11.1 KB of non-test code, so it is split now (`PD14`) |

## Design (Detail, recorded)

1. **Base.** Apply `measurements/plan2/borrow.patch` (`from_static`,
   `Reader::bytes`, `as_i8` with its `// SAFETY:` note, plan 2's tests).
2. **`guide/nnue/weights.rs`** (new, ours). The type is
   `pub(super) struct Weights { read: Cow<'static, [i8]>, copy: OnceLock<Box<[i8]>> }`,
   with `new(read)`, `#[inline] get(&self) -> &[i8]` (the copy if set, else
   `read`) and `settle(&self)`: a borrowed table is copied through
   `try_reserve_exact`; a refused allocation stays borrowed, an owned table
   as it is.

   `Network`'s `threats` and `piece_squares` become `Weights`, and it gains
   `copying: AtomicBool`. `pub fn copy_tables(&self)` copies both tables
   for the first caller (`copying.swap(true)`); every later caller returns
   at once, never blocking; `pub(crate) fn tables_copied` serves the tests.
   The 4 readers call `.get()` once per call. A named `--network` stays
   owned.
3. **Seam.** `Guide` gains `fn wall_tick(&mut self, _elapsed: Duration) {}`,
   a no-op by default (`Hand`, `NoGuide`). `Dfpn` calls it with `now - started` at the existing wall branch in
   `tick` and in `tick_together`. `ModelGuide` gains
   `copy_after: Duration`, defaulting to
   `pub const COPY_TABLES_AFTER: Duration = 100 ms`, and `copied: bool`,
   plus `with_copy_after(Duration)` for the tests. `wall_tick` calls
   `network.copy_tables()` once `elapsed >= copy_after`; `helper()` keeps
   `copy_after`. Other threads read in place until the `OnceLock` is
   published: the same bytes, so no pause and no result moves.
4. **Split.** `features` and `perturb` move to `dfpn/model_guide/features.rs`
   as `grade.rs` did, with its provenance line, added to `PROVENANCE.md`
   row 62's paths (a move, not a re-copy).
5. **No flag.** `T` is an internal constant: it changes no result and
   only the time; `base` and `borrow` are the two ends.

## Steps

0. **Preflight (15 min).** `env.json` (plan 2's `readings.sh env`); `make
   test`; `build_bin.sh base HEAD` is expected equal to `64012768…`.
1. **Change (75 min).** Design 1–4. Tests:
   - Plan 2's synthetic file: `copy_tables` moves both tables outside the
     input; evaluations equal before, after and against `from_bytes`; a
     second call and an owned network are no-ops (pointers unchanged).
   - `model_guide.rs`, skipped without `data/`: the data network leaked
     to `'static`, `--threads 1`, an evaluation budget: counters equal
     with `copy_after` `ZERO` and `MAX`, only `ZERO` copied. At 2 threads
     with `ZERO`: the win found, the tables copied.
2. **Tests (20 min).** `make test`; `cargo test --workspace --features
   bundled-data`; build `mixed` with `build_bin.sh`.
3. **Mechanism (30 min).**
   - (a) `ab.py`, sides `base`, `base2` (the same binary) and `mixed`,
     `--threads 1 --memory 192`, 20 interleaved, on `e026` and `4445`;
     then the defaults arm (8 threads) as a diagnostic.
   - (b) Huge pages: `mixed` and `base` on `dfc0`, `AnonHugePages` from
     `/proc/PID/smaps_rollup` at 1 s; a one-off, as no tool reads a live
     process's mappings (`PD22`).
   - (c) `ab.py`, sides `base`, `borrow` and `mixed`, 10 interleaved, on
     `4610`, `3f93` and `dfc0`.
4. **Tree (15 min).** `identity.py --bin mixed --expect
   bench/golden/tree-v1.json`; `--repeat` on the guard cells for both
   binaries; `.pvr` bytes against `base`.
5. **Wall A/A, A/B (40 min).** `run_bench.py --baseline-bin`, `goal-v1`
   strong 20, **10** interleaved repeats, defaults with `--threads 1`,
   `--claim`. First `base` vs `base`; read gate 5 before `base` vs `mixed`.
6. **Rows, if adopted (60 min).** As plan 2's step 6. `make test-full`
   once.
7. **Report (30 min).** `report3.md`, measurement README, history,
   dashboard.

## Gates (pre-registered, in order)

1. **Correctness.** Every claim on the A/A, the A/B and the rows is
   accepted by `470MI check` and `provari check`. A veto stops the plan.
2. **Tests.** Step 2 green with step 1's tests; one `unsafe` (`as_i8`)
   with its note; every file under budget.
3. **Tree identity.** `tree-v1` 48/48; guard repeats equal within and
   across binaries; every A/B cell has `base`'s counters, mate and `.pvr`
   bytes. A mismatch stops the plan.
4. **Mechanism.** All of: (a) `mixed` ≥ 5.0 ms below `base` on `e026`,
   A/A within 0.3 ms; (b) `mixed`'s `AnonHugePages` ≥ `base`'s − 4 MB;
   (c) on `dfc0`, `mixed`/`base` `<= 1.005` and `mixed`/`borrow` `<= 0.99`.
   Miss: a negative result, no wall A/B.
5. **Host resolution, per band** (report 2's fix). A/A long band
   `|r − 1| <= 0.004`, short band `<= 0.02`, at most 5 unstable cells.
   Miss: no keep A/B on this host.
6. **Keep.** Adopt iff `mixed`/`base` strong-20 geomean `<= 0.99`, 20/20
   claimed, no unstable cell, long band `<= 1.005`, counters equal on
   every cell. Miss: not adopted, no row; the bands are reported.
7. **Rows.** As plan 2's gate 7. A strong row below 1.0 is reported as
   such. The milestone waits for `solo`'s done items 2–6.

**Effort** ~4.5 h; ~2 h if gate 4 or 5 fails. Overrun: never cut a gate;
cut 3(a)'s defaults arm first, then 3(c)'s `3f93`.

## Owner questions

None. Question 9 is answered yes by this kickoff. Question 8 matters only
if gate 6's long-band bar fails.

## Risks, blind spots, non-goals

| Risk | Mitigation |
| --- | --- |
| The mid-search copy costs more than 7.6 ms (cache eviction) | 3(c) on `4610`/`dfc0`; gate 6's long band |
| A thread waits on the copy | one copier by `AtomicBool`; the threaded test |
| The tree moves | same bytes; the `ZERO`/`MAX` test; gate 3 |
| Short-cell noise | 10 repeats; gate 5 per band |

Blind spots: one host, a warm page cache, no x86. A `hugetlb = 0` host
pays `c` past `T` for no gain: never worse than `base`. Multi-thread: 3(a) only, re-read at closure; no
PMU for `instructions:u`.
Non-goals: the initiative's, plus a `T` flag, mapping a named
`--network`, and table layout or 2 MB-aligned sections (report 2 option 3).
