# Plan 4 — S3: re-read the mixed version with repeats sized per band

**Item:** S3 (levers), report 3 next step 1 ([report3](report3.md); [initiative](initiative.md)).
**Session:** plan 2026-12-09, HEAD `e6c4e29`; executed 2026-12-09. **Status:** executed, adopted on question 12 ([report4](report4.md)).
**Report:** `report4.md`; evidence in `measurements/plan4/`.

## Goal

Re-read plan 3's `mixed` against today's program (`base`) on the same host
with the same bars. The only change is repeats sized per band: 5 on the 7
short cells and 20 on the other 13. Adopt `mixed` if it passes.

**Readback (confirmed by the owner).** Goal: single-thread score below 1.0
with defaults and `--threads 1`. Headline: 1.083x provari's time (8-core
VM). This plan should take it to about 0.98x through the short positions,
with no product change beyond `mixed.patch`.

**Owner answers (in session).** Question 10: yes, by the kickoff.
Question 11 (Direction): yes. If every keep bar passes except the long
band, and the long band reads at most 1.01, `mixed` is adopted, and the
report says it passed on question 11.

**Expected.** Short ~0.74 (plan 3: 0.7373), long 1.002–1.006, strong 20
~0.90. The mechanism predicts long ~1.0016 (~+4 ms past the copy on
each of the 11 long cells). Plan 3 read 1.0057, ±0.0020 across cells
(A/A ±0.0011). Correction to question 10: 20 runs instead of 10 cut the
noise by about 1/√2 (~30% sharper), not by half. Odds of long `<= 1.005`
are about even; `<= 1.01` is likely (~95%). Five short repeats flagged no
cell in plan 2 (largest base spread 0.13). Adoption likely, ~85%.

## Probes (read-only, 2026-12-09)

| Fact | Value |
| --- | --- |
| Host | `0a94a44e9403`, as plans 1–3: 8 CPUs, 4 KB pages, THP `madvise` |
| Program | no `crates`/`src`/`tests`/`Cargo` change since `0b00fb0`, so `base` is today's program |
| Binaries | `/tmp/470M1-bins/base` `64012768…`, `mixed` `a7844942…`, as booked |
| Patch | `mixed.patch` applies cleanly at HEAD (`git apply --check`) |
| Driver | `run_bench.py` has one `--repeats` for every cell and no cell filter. It loops cell-major, `base`/`cand` interleaved per repeat |
| Spreads | plan 3's long and mid base spreads at 10 repeats are ≤ 0.103, far from the 0.20 flag |
| Cost | ~77 s per repeat of the 13 cells (both sides), so a row is ~26 min + claims |

## Design (Detail, recorded)

1. **Tool (`PD22`).** `run_bench.py --cell-repeats ID=N`, repeatable,
   overrides `--repeats` for that cell. It fails on an ID outside the
   selected cells, on `N < 1` and on a duplicate ID. `mode_row` runs each
   cell its own count. `factor_rows` gains `cell_repeats: dict | None`,
   and the `found == repeats` checks use the cell's count. `results.json`,
   `env.json` and the README record `cell_repeats`. Without the flag,
   output is byte-equal to today's. Tests go beside the existing
   `run_bench` tests:
   - `factor_rows`: a cell with 2 found runs is claimed at
     `cell_repeats {x: 2}` and censored without it.
   - Stub-binary row, `--repeats 3 --cell-repeats x=2`: `x` gets 2 runs
     per side, the rest get 3.
   - An unknown ID fails.
   - Add a `bench/README.md` row.
2. **Short cells, pre-registered** from plan 3's A/A `base` medians under
   0.2 s, 5 repeats each: `1eb80b92f92c 4445f150cfad 4610032faa96
   9a8566095b1f ae8763570b09 c5809c3fdba1 e026f93c8241`. Every other
   cell gets 20. Gate 6's long band stays `decompose.py`'s (≥ 0.5 s, 11
   cells).
3. **Final reading.** Plan 4's reading stands alone, with no pooling with
   plan 3. Win or lose, there is no third reading of this binary.
4. **Gate 4 is not re-run.** The bytes are the same (digests), so plan 3's
   mechanism reading stands, and its A/A clause stays waived (owner,
   plan 3). `tree-v1` is likewise cited by digest. Gate 3 re-checks
   counters and `.pvr` bytes per cell.

## Steps

0. **Preflight (15 min).** Write `env.json` (plan 3's `env` step) and run
   `make test`. Rebuild with `build_bin.sh base HEAD` and expect
   `64012768…`. Rebuild with `build_bin.sh mixed-patch HEAD
   …/plan3/mixed.patch` and expect `a7844942…`. A digest mismatch stops
   the plan.
1. **Tool (30 min).** Design 1, then `make test`.
2. **A/A (30 min).** Copy plan 3's `readings.sh` and add
   `--cell-repeats` for design 2 with `--repeats 20`. Then `aa`: `base`
   vs `base`, strong 20, `--claim`. Read gate 5.
3. **A/B (30 min).** `ab`: `base` vs `mixed`, same shape. Check `.pvr`
   bytes against the A/A claims. A cell unclaimed on either side gets
   one proof run on each binary (plan 3's `pvr-unclaimed` one-off).
   Read gate 6.
4. **Land, if adopted (45 min).**
   - `git apply` `mixed.patch`, then `make test` and `cargo test
     --workspace --features bundled-data`.
   - `build_bin.sh final worktree` must equal `a7844942…`.
   - Threaded claims: `stress.py --bin final --cells 4610 3f93 dfc0
     --repeats 5`, defaults, so the copy runs under 8 readers.
   - `make test-full` once.
   - `architecture.md`: `dfpn/` gets `model_guide` (+ `grade`,
     `features`) and `guide/` gets `nnue/weights` (21 files).
   - `gotchas.md`: the tables are borrowed until 100 ms.
5. **Rows, if adopted (40 min).** Plan 3's `rows` step on `final`:
   `goal-v1` strong vs `m1t`, 3 repeats, then held-out 5 after strong,
   the hand guard and `decompose.py`. Update the ledger, the scoreboard
   and the dashboard.
6. **Report (30 min).** `report4.md`, the measurement README, the
   initiative's history, the dashboard.

## Gates (pre-registered, in order)

1. **Correctness.** Every claim on the A/A, the A/B, the stress runs and
   the rows is accepted by `470MI check` and `provari check`. A veto stops
   the plan.
2. **Tests.** Steps 0, 1 and 4 green, with design 1's tests.
3. **Identity.** Both rebuilt digests are as booked. Every A/B cell has
   `base`'s counters and mate, and `.pvr` bytes are equal on all 20. On
   landing, `final` equals `mixed`. A mismatch stops the plan.
4. **Mechanism.** Plan 3's reading, by digest (design 4).
5. **Host resolution.** A/A long `|r − 1| <= 0.004`, short `<= 0.02`, at
   most 5 unstable cells. A miss means no keep A/B on this host, a
   negative result.
6. **Keep.** Adopt iff all of these hold:
   - the `mixed`/`base` strong-20 geomean is `<= 0.99`;
   - 20/20 cells are claimed, with no unstable cell;
   - counters are equal on every cell;
   - the long band is `<= 1.005`, or `<= 1.01` by question 11, in which
     case the report names it.

   A miss means not adopted and no row. The bands are reported.
7. **Rows.** As plan 2's gate 7: held-out coverage `>=` the reference's
   and at most 0.15 above strong; guard `<= 1.05`. A strong row below 1.0
   is reported as such. The milestone waits for `solo`'s done items 2–6.

**Effort:** ~3.5 h if adopted, ~1.5 h if not. Overrun: never cut a gate.
Cut the stress run to `dfc0` first.

## Risks, blind spots, non-goals

| Risk | Mitigation |
| --- | --- |
| 20 repeats widen the long spreads toward 0.20 | the largest was 0.103 at 10; an unstable cell fails gate 6, as before |
| A short cell is flagged even at 5 | plan 2 flagged none at 5; the result is reported, not re-run |
| Re-reading until it passes | one final reading (design 3); question 11 settled before it |
| The copy under 8 threads | plan 3's threaded test; step 4's stress claims |

Blind spots: one host, a warm page cache, no x86, no `hugetlb = 0` host;
the multi-thread wall waits for closure (done item 5).
Non-goals: the initiative's, plus any change to `mixed.patch`, `T`, or
report 3's option 3 (a 2 MB-aligned section).
