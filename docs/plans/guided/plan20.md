# Plan 20 — G8: L6, zero-on-demand table and proof pages

**Item:** G8. **Session:** execution. **Status:** planned 2026-12-07, HEAD
`2e3e899`. **Owner readback:** goal below 1.0x provari's time on one thread
with defaults; headline **1.11x** (20/20) on the macOS VM; this plan stops
writing the 192 MB table and proof shares up front, which should read about
**1.03x** with the tree unchanged.

**Owner question (Direction, carried from [report19](report19.md)).** L6,
the lazy allocation (~1.03), or L4, the longer-mate search (~1.065)?
**Silence = L6**, so this plan executes L6. No new question.

## Goal

1. Allocate the table, its filter and the proof share so the kernel zeroes
   pages on first write, instead of the process writing all 192 MB before
   the search starts.
2. Prove the tree is unchanged: counters and `.pvr` bytes identical to HEAD.
3. Measure the fixed cost with the `--evals 1` pair, then the strong-20 wall
   A/B; adopt only if the A/B reads `<= 0.99`.

**Expected:** a gain. Plan19 measured the fixed cost at 4.5–5.4 ms per run
(1,000–1,800 minor faults); removing it reads **~1.03** on the sizing
arithmetic. Less if a long search touches most pages anyway, so the gain is
concentrated in the short cells; the geomean decides.

## Probes (read-only, 2026-12-07)

| Fact | Value |
| --- | --- |
| HEAD | `2e3e899`, plan19's report committed; product source is plan19's |
| Cost | `table::large` reserves, advises huge pages, then `resize`s, writing every byte; the 128 MB table, 63 MB proofs and 1 MB memo are written before the first search |
| Call sites | `Table::new` (`Cluster`), `Filter::new` (`u64`), `Proofs::new` (`Entry`); no other crate calls `large` |
| Error | `large`, `Table::new`, `Proofs::new`, `Dfpn::try_new` return `TryReserveError`; the app maps it to `Error::Memory` (exit 3) |
| Dependency | no `libc`; the only FFI is the `madvise` declaration in `table.rs` |
| Host | probed in step 1 (`PD19`); plan19's 4 KB-page macOS VM is the expectation, not a probe |

## Options (Detail)

- **A — `alloc_zeroed` (recommended).** `large` allocates with
  `std::alloc::alloc_zeroed`, wraps it with `Vec::from_raw_parts`, and keeps
  the huge-page advice before any write. On glibc a large `calloc` is a fresh
  anonymous mapping, so pages are zero on demand. One `unsafe` site, no new
  dependency.
- **B — explicit `mmap`.** `MAP_ANONYMOUS | MAP_NORESERVE`, a small owned page
  type, `munmap` on drop, Linux-only with the current path as the fallback.
  More code; no reliance on the allocator's `calloc`.
- **C — grow the table in segments (rejected).** Removes the reservation
  entirely, but the table's size drives the tree
  ([`PD21`](../../decisions.md#pd21--table-size-and-the-hand-guard)), so its
  gate becomes wall/claims and the lever is L5, not L6; plans 17–18 already
  swept the size. Not worth the tree risk here.

A and B both need "all-zero is a valid `T`" as a type fact, not a comment:
`large` becomes `pub(crate)` over a sealed `Zeroed` marker with `unsafe impl`
for `Cluster`, `Entry` and `u64` only. A failed allocation falls back to the
current `try_reserve_exact` path, so `TryReserveError` stays the error and no
caller changes.

## Steps

1. **Setup (45 min).** `PD19` host probe into `env.json`; oracle, tablebases
   and `data/fetch.sh` digests; build `base` from HEAD with `--features
   bundled-data`; hashes.
2. **Baseline (20 min).** `make test`, `make test-full`, `make veto` on HEAD.
3. **Prototype (60 min).** Option A in `table::large`, the `Zeroed` marker,
   and a unit test that every element reads zero and drops. Keep the eager
   fallback on allocation failure. `instructions:u` on `core` only if the
   host has hardware events (plan19's did not).
4. **Fixed cost (40 min).** `base` vs prototype, `--evals 1`, `--memory 192`
   and `--memory 1`, 10 interleaved repeats, on `e026` and `4445`; wall,
   `ru_minflt`, `ru_utime`, `ru_stime`. Gate 6 decides whether to go on.
5. **Tree identity (30 min).** Three repeats each of model `core`, model
   `18985` and hand `core`, logging and proof collection on and off; counters
   and `.pvr` against `base`; all 48 strong cells against plan19's
   `gate4.json`.
6. **Wall A/B (60 min).** `base` vs prototype, `goal-v1` strong 20,
   interleaved, 5 repeats, defaults, `--claim`; gate 7 decides adoption.
7. **Rows, if adopted (90 min).** `goal-v1` strong 20 against `m1t`, 3
   repeats; goal held-out 5 after strong; `matched-v1` strong 20 and its
   held-out 5; the hand guard 3 cells. Ledger, scoreboard, dashboard.
8. **Report (30 min).** `report20.md`, `measurements/plan20/`, initiative
   History and status.

## Gates (pre-registered, in this order)

1. **Owner answer.** Direction recorded: L6 (report19's silence rule); no new
   question.
2. **Correctness.** Every claim on a booked row is accepted by `470MI check`
   and `provari check`; every reference proof passes `provari check` with
   tablebases. A veto kills that row.
3. **Tests.** Step 2 green and the zeroed-allocation test green; the `unsafe`
   site carries a `// SAFETY:` note. A failure stops before any row.
4. **Tree identity.** Repeats are identical, and every cell's `nodes`,
   `child_evals` and mate equal `base` and plan19's `gate4.json`. A mismatch
   means the allocation moved the tree: stop, no rows. This is stronger than
   `PD21`'s wall/claims guard because the size does not change.
5. **Host resolution.** A/A `|r - 1| <= 0.004` with at most 5 unstable cells;
   otherwise the host cannot gate a 1% lever and no keep-rule A/B runs here.
6. **Fixed cost.** The prototype's 192 MB minus 1 MB cost is `<= 1.5 ms` on
   both cells (from 4.5–5.4 ms), and the 192 MB minor faults are within 250
   of the 1 MB run's. Miss: stop, report a negative result, no wall A/B.
7. **Wall A/B.** Adopt iff prototype/base strong-20 geomean `<= 0.99`, 20/20
   claimed, no unstable cell, with gate 4 still holding. Miss: not adopted,
   no row; report the reading and the per-cell split.
8. **Rows.** Booked as measured, with coverage and proof length beside the
   same-session reference mate; held-out after strong; guard `<= 1.05` with
   counters and `.pvr` identical. The dashboard headline comes only from
   step 7's `goal-v1` row.
9. **Docs.** Every figure traces to a measurement file; the headline says
   "re-read" and names the host.

## Blind spots, risks

One VM host; no hardware counters. `alloc_zeroed`'s laziness is the
allocator's (glibc `calloc` → anonymous `mmap`), not a language guarantee,
which is why B exists. The `--evals 1` probe holds the tree at the root, so
it measures allocation, not the search's fault pattern. A long search writes
most pages and gains little; the per-cell split is reported. Huge-page
coverage is unchanged: the advice still starts at 2 MB. No x86, non-`dotprod`
aarch64, `best-v1` or multi-thread reading. No table-size, search, guide,
proof-format, checker, set, cap, thread, tablebase or re-pin change; no new
dependency. Effort ~6 h; ~1.5 h if gate 6 fails.

| Risk | Mitigation |
| --- | --- |
| `calloc` writes anyway | gate 6; then B once; else a negative result |
| New `unsafe` is wrong | `Zeroed` marker, layout match, `// SAFETY:`, zeroed-and-drop test |
| Pages fault inside the search | wall A/B per cell; long cells reported |
| Huge pages lost on the new mapping | advice before the first write; `ru_minflt`/`ru_stime` beside the row |
| The VM is too noisy | A/A gate; existing unstable rule |
| A tree change | gate 4 stops before rows |
