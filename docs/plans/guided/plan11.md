# Plan 11 — G8: provari's guide kernels

**Item:** G8 (lever L3). **Session:** plan, then execution. **Status:**
executed 2026-12-02 ([report11](report11.md)). **Owner:** readback confirmed;
Direction: copy provari's kernels, not a compile-twice build.

## Goal

Make the learned guide's time per node match provari's on the measuring
host. To do that, copy provari `v0.5.0`'s vector kernels for that host's CPU
family behind run-time detection. They must be bit-identical to our portable
code, which stays as the fallback. Trees, counters and `.pvr` bytes do not
move; only the wall does.

**Why.** Report 10 (x86_64): the guide is 96.5% of the per-node gap (dense
stacks 71.7%, transform 12.6%, first layer 7.6%, model step 4.5%). Provari
runs AVX2 kernels for the first three; we run portable code.

**Expected outcome.** On x86_64 the same-session re-baseline reads about
**2.0–2.3x** (plan 10: 2.22 on three cells). With the kernels it should read
about **1.05–1.15x**, a candidate / re-baseline ratio of about 0.5. Basis:
guide parity implies 1.04 on plan 10's four cells. The model step (scalar on
both sides) and numbers/iteration stay, and they are about 9% of the gap.
**Not below 1.0x on its own.** On aarch64 the estimate is 1.1–1.3x from
1.58x, which this plan does not measure unless it runs there.

## Probes (read-only, 2026-12-02, HEAD `688cb53`)

| Fact | Value |
| --- | --- |
| Host | x86_64 AMD Ryzen 9 5950X, AVX2/FMA/BMI2, no AVX-512; cgroup 4 CPUs; same CPU as plan 10 |
| Oracle | `/tmp/470M1-oracle` present at `b87d179`, tablebases present |
| Data | `data/` holds only `fetch.sh`: run `make data` before the bundled build |
| Toolchain | rustc 1.100.0; x86_64 target only, no qemu |
| Provari x86 kernels | `avx2::{change_rows, products, first_layer, later_layers, activations, widened}`, macro `change_rows_in_tiles`, `legacy::avx2::list` + `SET_BITS`/`SET_COUNTS`; detection `is_x86_feature_detected!("avx2")` per call |
| Provari aarch64 kernels | NEON `change_rows`, `products_neon`, `list_neon` (no detection, NEON is baseline); `first_layer_dotprod`, `later_layers_dotprod` behind `is_aarch64_feature_detected!("dotprod")` |
| Upstream test | `kernels_as_portable` (`sfnnv20.rs:2404`): vector == portable on random inputs |
| Counter tests | `tests/model_guide.rs` pins repeatability, not values: gate 2 compares binaries |

## Decisions (Detail, recorded)

- **Host family only.** Port the family of the execution host: AVX2 on
  x86_64, or NEON + dotprod on aarch64. The other family stays portable
  until a plan runs on that hardware, because unsafe code we cannot run is
  not shipped (`PD19`: the report names the family not measured).
- **Layout.** The kernels go in `guide/nnue/avx2.rs` (or `neon.rs`), split by
  kernel group so each file stays under 10 KB. The dispatchers go in place:
  `change_rows` (`accumulator.rs`), `products` (`transform.rs`),
  `first_layer`/`later_layers` (`stacks.rs`) and `Transformed::list`
  (`shared.rs`). Each keeps a `*_portable` twin. Detection is per call, as
  upstream does it. Every `unsafe` block keeps upstream's `// SAFETY:`
  text.
- **NEON on aarch64 without detection.** NEON is in Rust's default aarch64
  target, so this is not a build-time CPU assumption under `PD19`. dotprod
  is detected at run time.
- **Rows.** One ledger row: the candidate's single-thread reading. The
  same-session re-baseline goes in its footnote. The scoreboard's
  single-thread line moves to this host and is labelled with it; the
  multi-thread line stays on aarch64, labelled. `best-v1` is not re-read.

## Steps

1. **Setup (25 min).** Probe the host into
   `measurements/plan11/env.json` (`PD19` fields). Run `make data` and check
   the digests. Build two bundled binaries from `git archive`: baseline
   (HEAD) to `/tmp/470M1-plan11/base/` now, and candidate later. Record
   their sha256.
2. **Re-baseline (25 min).** Run the driver with the baseline binary, ruler
   `goal-v1` (`m1t`), `N = 1`, 3 repeats, `--candidate-defaults
   --candidate-bundled --claim`. First the strong split, then held-out,
   `--out measurements/plan11/base-{strong,held-out}`. Then run `perf stat
   -e instructions:u` on `core`, baseline binary, 3 runs.
3. **Port (75 min).** Copy the host family's kernels, the macro and the
   `list` tables, adapted to our types (`Stack`, `Transformed`, `HALF`,
   `FC0`, `CHUNKS`). Adapt `kernels_as_portable` as
   `guide/nnue/kernel_tests.rs`: the same trials and seeds, calling each
   dispatcher and its `*_portable` twin, plus `list` against
   `list_portable`. Add one `PROVENANCE.md` row per source file fragment
   (sha256 at `b87d179`). Update the `guide/mod.rs` header ("portable only"
   is no longer true) and the `guide/` row of `architecture.md`.
4. **Tests (20 min).** Run `make test` and `make test-full` with `data/`
   present, so `model_parity` runs and does not skip.
5. **Candidate (30 min).** Build the candidate bundled binary. Repeat step 2
   with it (`--out measurements/plan11/cand-{strong,held-out}`). Then run the
   guard row (`--guide hand`, `bench/sets/guard.json`) and `perf stat` on
   `core`.
6. **Report (30 min).** Write `report11.md`, the measurement README, the
   ledger row, the scoreboard line, the dashboard (headline re-baselined:
   aarch64 -> x86_64) and the initiative History line.

## Gates (pre-registered, in this order)

1. **Bit-exact.** `kernel_tests` passes on a host whose `env.json` shows
   the feature, so the vector path ran. `model_parity` passes against the
   committed fixture (values, layer bytes, prediction bits). Any difference
   is a veto: stop, no row.
2. **Same tree.** On every cell measured in both steps 2 and 5, nodes,
   `child_evals`, mate and proof length are equal for baseline and
   candidate. `.pvr` sha256 are equal for `core`, `easy-win`, `deep-win` and
   plan 10's four cells, with the default guide and with `--guide hand`.
   Use the claim proofs, or write them with `--proofs` if the driver drops
   them. A mismatch is a veto.
3. **Claims.** Every candidate win is accepted by `470MI check` and
   `provari check` (driver `--claim`), and `make veto` passes.
4. **Tests.** `make test` and `make test-full` are green; the licence gate
   is unchanged.
5. **Wall (the decision).** Compare the strong geomean of candidate over
   provari with the same-session re-baseline. Coverage must be at least the
   reference's.
   - **≤ 0.65x the re-baseline:** on target; adopt, book the row. (0.65 is
     plan 10's x86-64-v3 build gain; the kernels must match it.)
   - **0.65–0.95x:** adopt and book the row. The report profiles `core` with
     plan 10's `perf_census.py` to find which kernel did not reach
     provari's cost.
   - **Above 0.95x:** no adoption. Revert the source, book no row, and
     report.
6. **Mechanism.** On plan 10's four cells, the time per node (ours over
   provari's, from the candidate rows) is **≤ 1.25**; it was 1.97–2.56.
   `instructions:u` on `core` falls. A miss is a report finding, not a veto.
7. **Held-out and guard.** Held-out coverage is at least the reference's,
   and the held-out geomean is at most the strong one + 0.15. Guard geomean
   is ≤ 1.05.
8. **Docs.** Every figure traces to `measurements/plan11/`; budgets hold.

## Blind spots (the report restates them)

- One CPU family; the other is unmeasured and gains nothing yet.
- AVX2 only: no AVX-512 or VNNI path (provari has none either).
- The row is per host, not comparable with plan 9's 1.58x.

## Non-goals and risks

No search, model-step, tree, default, set, cap, memory, thread or tablebase
change. No re-pin, no compile-twice build, no `-C target-cpu` product build,
no other CPU family's kernels, no `best-v1` re-read.

Effort: ~3.5 h.

| Risk | Mitigation |
| --- | --- |
| A kernel reads out of bounds, or a layout differs | upstream asserts and SAFETY text kept; gate 1 |
| The vector path never runs | gate 1 host check; gate 6 |
| The plan runs on aarch64 | NEON + dotprod arm; perf counters are absent there, so `instructions:u` comes from callgrind on `core` (plan 5) |
| A file over 10 KB | split the kernels by group in step 3 |
