# Plan 1 — S1: the cost table, with S2

**Item:** S1 (cost table), with S2 (band reading) ([initiative](initiative.md)).
**Session:** plan 2026-12-08; executed 2026-12-08. **Status:** executed ([report1](report1.md)).
**Report:** `report1.md`; evidence in `measurements/plan1/`.

## Goal

Measure, on one host in one session, where our one-thread run spends more
wall than provari's, by area; rank the levers that could remove it, with
estimates; apply the initiative's stop rule. No product code.

**Readback.** Goal: single-thread score below 1.0 with defaults and
`--threads 1`. Headline: 1.083x provari's time (8-core VM, parallel plan 3).
This plan does not move it; it decides whether `solo` can.

**Expected.** No gain. Arithmetic on the booked 8-core row (plan22a's
`parallel-plan3.json`; per cell, wall = outside + search):

| What if | Score |
| --- | ---: |
| time per node at parity on the 13 positions of 0.2 s or more | 1.039 |
| plus node ratio at parity | 1.012 |
| our fixed cost per run 4 ms lower, nothing else | 1.016 |
| 4 ms lower plus half the per-node gap | 0.995 |

Parity stops near 1.01; below 1.0 needs a cost cut below provari's own.
The visible candidate is the ~11 ms per run outside the search, which both
pay: 8% to over 90% of the 7 short positions' wall. Likely verdict:
continue if that cost has a removable part of about 3 ms or more, else park. Confidence low: it has never been split.

## Probes (read-only, 2026-12-08)

| Fact | Value |
| --- | --- |
| Host | `0a94a44e9403`, parallel plan 3's 8-core VM (aarch64 Apple, 15 GB, `/tmp` tmpfs); no re-baseline |
| Counters | no PMU; `perf record -e cpu-clock` works as root, kernel samples included; callgrind and `llvm-addr2line` work |
| Binaries | `final` `64012768…5189` from `c344687`; HEAD `5b1fb53` differs only in `bench/` and `docs/`. Oracle `3cd1a4ec…8842` with its source at `b87d179`; tablebases present |
| Timers differ | provari restarts its `ms` clock after the search memory is set up (`main.rs:756–758`); ours starts before `Dfpn::try_with_threads` (`prove.rs:102`). Wall − `ms` is not like for like |
| Fixed cost | `e026f93c8241` (161 nodes), 5 runs each: task-clock 9.2–11.3 ms ours, 9.2–10.1 ms provari; 2.7–3.6 k page faults each |

## Design (Detail, recorded)

1. **No timer trusted.** Per side, the fixed cost F is the median wall of
   `e026f93c8241`; a cell's search time is its median wall − F. Time per
   node P uses it; the `ms`-based P is shown beside it.
2. **Areas by source file, not symbol** (report 13: the two programs inline
   differently). Each sample resolves through a line-tables build
   (`CARGO_PROFILE_RELEASE_DEBUG=line-tables-only`) to the innermost
   inlined frame outside Rust's `library/`. The map is committed before any
   difference is computed:

| Area | Ours | provari |
| --- | --- | --- |
| rules | `atomic-movegen`, `moves/`, `board.rs`, `types.rs` | `shakmaty`, `board.rs`, `moves.rs` |
| guide | `guide/` | `nnue/`, `model.rs` |
| search | `dfpn/`, `clock.rs` | `dfpn.rs`, `dfpn/`, `clock.rs`, `pause.rs` |
| table | `table/` | `table.rs` |
| proofs | `proofs/`, `format/`, `walk.rs`, `lines.rs`, `app/write` | `proofs.rs`, `format.rs`, `walk.rs`, `lines.rs` |
| tablebases | — | `shakmaty-syzygy`, `tablebase.rs` |
| libc/alloc, kernel, other | libc and allocator; `[k]`; the rest, listed | same |

   provari's feature extraction is in `dfpn/atomic.rs`, so guide + search
   is also read as one sum.
3. **Instruments.** `perf record -e cpu-clock -F 4000`, `taskset -c 1`,
   3 repeats per side on the 12 long positions. Callgrind once per side on
   `18985b7b1ff9`, `61e7a0c5244b`, `db6a741c723f`, `dfc0cc9f9cf8` (P
   1.03–1.15), `--seconds 600`: exact instructions per node by area, so a
   gap reads as more work or slower work.
4. **Tool `bench/profile.py`** (`PD22`: plans 10 and 12 each copied one):
   record, resolve, map, write µs/node per area, side and cell; `--callgrind` mode; stub
   tests in `test_tools.py`; README row; blind spots in its docstring. The
   sizing is a one-off `measurements/plan1/sizing.py`: its formula is this
   plan's.
5. **Start-up arms** on `e026f93c8241`, 20 interleaved repeats, wall plus
   `perf stat` task-clock and page faults: ours defaults, `--guide hand`,
   `--memory 1`; provari `m1t`, without tablebases, `--guide hand`. Plus
   `perf record -F 20000` over 30 runs per side, by start-up area (kernel,
   data load, table set-up, search, output, exit). Arm differences are
   ceilings for start-up levers.
6. **Nodes.** `census.py` on the session reading (longer vs wider);
   `divergence.py` only if a class needs a named cell.
7. **S2.** `run_bench.py`'s summary and README print the short and long
   geomeans and the long node ratio and time per node beside the score,
   calling `decompose.py`'s functions, with a test (question 5's default).

## Steps

0. **Preflight (15 min).** `env.json` (`PD19`); `make test`; rebuild
   `final` from HEAD with `build_bin.sh`; a different sha256 is recorded
   and gate 1 decides.
1. **S2 (30 min).** Design 7, before the reading so it uses it.
2. **Session reading (15 min).** `goal-v1` strong vs `m1t`, as parallel
   plan 3's `readings.sh` (`taskset -c 1`, `--candidate-threads 1`,
   3 repeats, `--claim`). Not booked: the headline stays 1.0828.
3. **Line-tables builds (20 min).** Ours via `build_bin.sh`; provari from
   the oracle's source into its own `CARGO_TARGET_DIR` under
   `/var/tmp/470M1-solo1/`. The oracle is not touched.
4. **Profiles, callgrind, start-up (60 min).** Designs 3 and 5.
5. **Nodes (10 min).** Design 6.
6. **Attribution and sizing (40 min).** `profile.py` tables; `sizing.py`
   recomputes the 20-cell score per lever and combined (per cell
   F + nodes × P, area by area) on the session reading.
7. **Report (30 min).** `report1.md`, measurement README, history, dashboard.

## Gates (pre-registered, in order)

1. **No product change.** `git status`: only `docs/` and `bench/`. Plain
   nodes and mate equal parallel plan 3's `goal-strong` row on both sides;
   a mismatch stops the plan.
2. **Correctness, tests.** `make test` green; every session claim accepted
   by both checkers; a veto stops the plan.
3. **Instrument.** Line-tables builds: same nodes, mate and our
   `child_evals`; walls within ±5% of plain. ≥ 8,000 samples per side and
   cell. Other ≤ 3% of samples, else its top files are listed and only the
   mapped part decides. Callgrind trees equal plain.
4. **Gap reproduced.** Long W within ±0.04 of 1.1396, `ms`-based P within
   ±0.03 of 1.0727. Outside: reported; the table stands for this session.
5. **Closure.** Areas + unsampled = plain search time; the unsampled part
   differs between sides by ≤ 0.02 µs/node.
6. **Noise floor.** An area is read if its Δ (ours − provari, µs/node) has
   one sign on ≥ 10 of 12 cells, |mean Δ| ≥ 0.02 and above the larger
   per-repeat range.
7. **Decision (stop rule).** A lever counts if it has a basis (a read
   area's Δ, parity its ceiling; a start-up arm difference; a census
   class), an estimate ≥ 0.01 on the score, and a cheapest decisive
   experiment. Combined < 1.0: `solo` continues, plan 2 takes the top
   lever. Otherwise `solo` parks with this table and `proof-db` is
   recommended. The report also gives the combined score at half of each
   estimate.

**Effort** ~4 h. Overrun: cut callgrind, then the census; never the rest.

## Owner question

**Direction, question 6: may a cut in the fixed cost per run count toward
the milestone?** It moves the score mostly through the 7 positions under
0.2 s (11–130 ms runs); users feel it only on short searches. It is wall
time on the unchanged ruler, and the band split shows which band moved.
**Recommendation: yes.** If you say nothing: yes, with the long-position
score shown beside it in every report.

## Risks and non-goals

The initiative's, plus: no lever prototype, no ledger row. Profiled shares
are normalised to plain walls, as `perf`'s start and stop skew short runs.
Blind spot: the trivial cell searches 161 nodes (under 0.5 ms).
