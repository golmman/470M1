# Initiative: `guided` — the learned guide, and the lever that beats it

**Serves:** `beat-provari`, at `N = 1` on both sides ([`PD13`](../../decisions.md#pd13--threads-for-beat-provari)).
**Opened:** 2026-11-30. **Status:** closed 2026-12-08, goal partly met: port and default done, gates 3–4 moved to [`solo`](../solo/initiative.md) ([report22a](report22a.md), [`PD26`](../../decisions.md#pd26--close-guided-open-solo)).

## Goal

Adopt provari `v0.5.0`'s learned guide — its provability model and the pruned
SFNNv20 first layer the model reads — as an **opt-in** `Guide`, keep
`--guide hand` byte-identical, and then close the remaining gap with a lever
of our own, until the milestone's matched and goal columns are `< 1.0` at
`N = 1` with coverage at least the reference's and every claim accepted,
then make the model the default (`G11`).

## Done definition

All rows: `strong` set of the column, cap 10 s, memory 192 MB per search, 3
interleaved repeats on one host in one session, `N = 1` both sides, sets and
digests driver-gated, earlier rows never rewritten.

1. **Licence and data.** Every copied file or fragment has its upstream
   notice, a `Provenance:` line and a [`PROVENANCE.md`](../../../PROVENANCE.md)
   row (source sha256 at `b87d179`); `network.nnue` (`3d76258c…5c40b1`) and
   `model.json` (`51be8f47…31882b`) are fetched, digest-checked and never
   committed; `make test`'s licence gate is green.
2. **Opt-in guide.** `--guide model` (plus `--model`/`--network`) selects a
   learned `Guide`; the default was `hand` until `G11` (now `model`); `--guide hand` gives identical
   `nodes`/`child_evals`/`mate` and byte-identical `.pvr` to the `foundation`
   plan1 product, with `core` `instructions:u` within +0.5%. No passed stack
   gate, so no default change until `G11` ([`bench.md`](../../bench.md) rule 4).
3. **`matched-v1`.** `strong`: geomean **`< 1.0`** against provari
   `--guide model --threads 1`, coverage `>=` the reference's (20/20),
   every candidate claim accepted by `470MI check` and `provari check`,
   proof length stated beside the same-session reference `mate`.
4. **`goal-v1` at `N = 1`.** Reference `--guide model --threads 1
   --tablebases 3-4-5`; candidate as `matched-v1` (no tablebases, no
   tablebase verdict; [`PD14`](../../decisions.md#pd14--foundation-carry-overs)).
   `strong`: geomean **`< 1.0`**, coverage `>=` the reference's, claims
   accepted. The milestone is the single-thread score with defaults, after
   `G11`; the learned guide is now that default, and its earlier opt-in rows
   are read beside it ([`PD16`](../../decisions.md#pd16--best-against-best)).
5. **Held-out.** The `matched-v1` split's 5 cells are measured in the same
   session as the strong row, after it, never tuned on: coverage `>=` the
   reference's and geomean no more than 0.15 above the strong reading. A miss
   blocks the milestone claim, not the initiative.
6. **Guard.** `--guide hand`, 3 cells, geomean `<= 1.05`; counters and proof
   bytes identical to the pre-initiative tree. A table-size change is a tree
   change: its guard is wall/claims only ([`PD21`](../../decisions.md#pd21--table-size-and-the-hand-guard)).
7. **Determinism.** At `--threads 1`, three repeats of a completed search
   give identical counters; logging, proof collection and configuration do
   not move the trajectory.
8. **Default switch (`G11`).** `--guide model` is the default and finds its
   data without a flag; `--guide hand` stays the guard; the default-counter
   fixtures move with it; the single-thread score is re-read.
9. **Closure.** A closing report, the three audits, the status line, the
   ledger rows and the goal-change row if the product goal moves.

## Non-goals

No training, fitting, fine-tuning or new network/model data; provari's
weights are used as published. No default switch before gates 3–6 pass on
the opt-in stack. No threads (`PD13`), no candidate tablebases, no
proof-format or checker change, no search rewrite, no bench-set edit or
re-selection, no re-pin (`PD17`), no legacy Atomic V1 network format, no
draw/loss proofs.

## Items

| # | Item | Content |
| --- | --- | --- |
| G1 | **Take-list** | port `model.rs`, the pruned-SFNNv20 inference (first layer, transform, dense stacks), the `Transformed`/`Reader` helpers, the model feature extraction and the `scale` model branch; adapt shakmaty vocabulary to `atomic-movegen`; split to the file budget; provenance rows; data fetch |
| G2 | **Seam** | widen `Guide` to receive the expansion context (`children`, `plain`, depth) and `&mut self`; the model guide owns its network, per-depth accumulators, transformed layer and refresh cache; `Dfpn` changes only in what it passes; `Hand`/`NoGuide` stay pure |
| G3 | **Model** | 15 features from the attacker, prior-centred logit step, seed perturbation through the odds, `10^(±0.25·logit)` scaling; model/network paths in CLI + TOML; digests in `--json` |
| G4 | **NNUE** | `PRV2` only: refresh/update, transform, 1024→32→32→1; value in 208/pawn units; typed errors for a wrong format or a mixed accumulator |
| G5 | **Parity** | fixture vectors generated once from the pinned upstream and committed: `predict` f32 bits (with and without layer), `Transformed` bytes, network value; bit-exact |
| G6 | **Driver** | candidate model/network flags and digest gates; the missing driver tests (selection retry, held-out split, digest gates, command shape); `Makefile`/README targets |
| G7 | **Measurements** | guard row, `matched-v1` strong row, the first held-out reading, `goal-v1` distance at `N=1` |
| G8 | **Lever beyond the port** | see below; its own plan and row |
| G9 | **Closure** | audits, docs, status, ledger, goal-change row if needed |
| G10 | **Scoreboard** | `PD16`/`PD17`, the two scores and the scoreboard in [`bench.md`](../../bench.md); documentation only, plan 7 |
| G11 | **Default switch** | switch the default to `--guide model` in one plan; choose how the default finds its data (the `bundled-data` build, or a typed error naming `data/fetch.sh`); move the default-counter fixtures; keep `--guide hand` as the guard; re-read the single-thread score |
| G12 | **Best provari** | plan 8: reference-side, owner-triggered, outside the done definition |
| G13 | **Tools** | plan 21: tested measurement tools in `bench/` and `scripts/` (build, A/B, tree identity, census, divergence), each reproducing a reading on file; the reuse rule ([`PD22`](../../decisions.md#pd22--measurement-tools)); no product change, no row |
| C3 | **Crate name** | rename `atomic470mi` to `atomic-470m1`/`-check`/`-app`, the repo string verbatim ([`PD15`](../../decisions.md#pd15--crate-naming)); a `C1`/`C2` carry-over, no row; plan 2 |

## Direction and open work (2026-12-07)

**Closed (2026-12-08, `PD26`).** The re-entry below is not run; L4 and L5
are candidate levers in `solo`.

**Parked (2026-12-07, `PD23`).** No `guided` plan runs until `parallel` has
opened. Plan 23 (L5, the 144 MB retry) is dropped; table-size work waits for
the shared table. The one re-entry is a cold first pass with a proof-length
cap (L4), kept only at a strong-20 A/B `<= 0.95`; a miss closes L4. The
ladder below is the state at parking.

The port removed the guide difference, not the gap (`PD13`). Per-node work
is now close to provari's, and report 12 showed that per-node parity alone
leaves our node ratio above 1.0, so `< 1.0` also needs fewer nodes. The
ladder:

| Lever | State |
| --- | --- |
| L1 — memoise the position-pure network term | done: the 1 MB auto memo (plans 14, 16) |
| L2 — network grading (plain moves, defender replies) | measured and rejected (plans 3, 6) |
| L3 — inference cost | done: AVX2 and NEON kernels (plans 11, 15); the model step is still above provari's (report 12) |
| L4 — node count | open; plan21 census: longer proofs carry 0.742 of the log node excess, wider trees 0.434; removing the longer excess reads 1.0095, both 0.9879. Plan 22 explained it: the policy matches the pin and the searches are identical to an exact tie resolved by the rules layer's move order, then a Kawano simulation; a model-path order hook reads 1.0907 and is reverted; the open idea is a cold bounded first pass (shorten finds 14-24 against first proofs 29-37) |
| L5 — table size, 144 MB | about 1% on the wall; no stall on the 4 KB-page macOS VM (plan19), so the M1 stall is host-specific; the leading cause is the 2 MB huge-page advice on a 32 MB-page kernel |
| L6 — allocation fixed cost | done: plan20 maps the table, filter and proof shares; fixed cost 4.8/4.6 ms -> −0.005/0.136 ms, strong A/B 0.9381, row **1.0477** (20/20) |

The likely path is L4, then L5; on this host's readings neither alone is
promised to reach `< 1.0`, and the A/B shows L6 took the short-cell cost out.

**Gates.** 1, 2, 7 and 8 are met; 5 and 6 hold at plan 20's row (the A/A sat
on its 0.004 bar once, at 1.0042, then read 0.9998). Open: 3 (`matched-v1`
re-read at 1.0675 on the macOS VM, still above 1.0), 4 (1.0477, above 1.0,
but coverage is 20/20: `1051` is proved) and 9 (closure).

**Open work.** L4 is explained (plan 22): the longer first proofs are an
exact-tie ordering artifact, and the model-path order alignment misses its
bar; a cold bounded first pass is the open L4 experiment. L5 was next
before parking (the 144 MB table, now without a fixed allocation cost);
`1051` is proved; the CPU families never measured for the kernels and memo (x86, non-`dotprod` aarch64); the goal
score, last read in plan 9. Plan 20 adopted the lazy pages and re-read the
single-thread, matched, held-out and guard lines.

## Risks

| Risk | Mitigation |
| --- | --- |
| Per-node inference eats the tree gain | port stop rule in plan1 (`deep-win < 2.5 s`, accepted); profile before the row; `--guide none` diagnostic |
| A mis-adapted copy silently changes values | bit-exact parity fixtures; wrong value is a veto, not a tuning note |
| Copied licence or provenance debt | one row per file and fragment; licence gate; no re-copy |
| The network's 69 MB is mistaken for search memory | loaded once at the edge, outside the 192 MB search budget; reported |
| Held-out is tuned on | weights fixed upstream; held-out run after strong, never used to choose a lever |
| The port lands at `>= 1.0` | that is the expected finding, not a failure: L1/L2 measured next; no cap or set change |
| (`C1` debt) a touched file is over budget | `eval.rs` gains one small function; `dfpn` files stay small; no split needed here |
| `serde_json` f32 parsing drifts | pinned from plan1; parity fixtures catch it |
| A host cannot resolve a 1% lever (a VM, unpinnable cores) | an A/A reading before any keep-rule A/B (plan 19) |

## History

| Date | Session | Result |
| --- | --- | --- |
| 2026-11-30 | plan1 | port landed bit-exact; guard 0.944, matched strong 3.435 (19/20), held-out 3.334, goal distance 3.430, port stop 1.86 s. Gate 6 fails at >1.5 (expected); L1/L2 next ([report1](report1.md)) |
| 2026-11-30 | plan2 | `C3`: packages renamed `atomic-470m1`/`-check`/`-app` (`PD15`); counters and `.pvr` identical, no row ([report2](report2.md)) |
| 2026-11-30 | plan3 | `G8`: grade ported default-off; L2 1.0353 (19/20), `deep-win` 1.1598, no row; L1 census 1.30–1.51 but no memory-neutral slot; guide 34.61% ([report3](report3.md)) |
| 2026-11-30 | plan4 | `G8`: digests opt-in, `bundled-data` load; matched row **1.5924** (19/20), held-out 1.4607; edge cost, not search; census child generation 28.75% ([report4](report4.md)) |
| 2026-11-30 | plan5 | `G8`: the child scan is no lever; EffectContext +22.5%, fused `child_effect` +5.6%, loop refactor +0.06% on `core`, all tree-invariant; no adoption, no row; the 16.03% legality share is not duplication, the next lever is tree shape ([report5](report5.md)) |
| 2026-11-30 | plan6 | `G8`: grading the defender's replies proves 1/4 gate cells, common-cell geomean 4.5768 (`db6a` 4.58×, `core` diagnostic 5.25×) with fewer nodes and evals; no adoption, no row, tree reverted; default-off guard 1.0087 ([report6](report6.md)) |
| 2026-12-01 | plan7 | `G10`: `PD16`/`PD17`, best against best and the scoreboard; docs only, no row ([report7](report7.md)) |
| 2026-12-01 | plan8 | `G12`: the reference-only grid chose `m1t` (`N=1`); `best-v1` 29 members; first multi-thread row **2.280** (15/24) and single-thread refresh **2.837** (15/20), candidate defaults; no candidate source change ([report8](report8.md)) |
| 2026-12-02 | plan9 | `G11`: learned guide is the default; product rows use the `bundled-data` binary; best-v1 **1.5188** (19/24), goal-v1 **1.5785** (19/20); guard 0.9371 and hand tree identical; held-out 1.6853 / 1.4948 ([report9](report9.md)) |
| 2026-12-02 | plan10 | `G8`: on x86 the guide carries **96.5%** of the per-node gap, dense stacks 71.7%; time per node 1.97–2.56x; x86-64-v3 build closes 62–72%; no row ([report10](report10.md)) |
| 2026-12-02 | plan11 | `G8`: provari's AVX2 kernels, trees and `.pvr` identical; x86_64 re-baseline 1.7068 (16/20) → row **1.0664** (19/20); held-out 0.9999, guard 0.9491 ([report11](report11.md)) |
| 2026-12-02 | plan12 | `G8`: kernels at parity; per-node gap is model step +0.124 and numbers +0.095, legality/allocator −0.087; next lever the model step; per-node parity alone 1.0147 ([report12](report12.md)) |
| 2026-12-02 | plan13 | `G8`: boundaries aligned; aligned unit carries 0–10% of the cycle gap, 591–857 cycles/node outside it; R1 per-role material and R2 cached in-check kept, −0.75% instructions, wall 0.9918; no row ([report13](report13.md)) |
| 2026-12-03 | plan14 | `G8`: L1 memo of the network value and model-arm dot, auto 32 MB from the proof surplus; tree, numbers and `.pvr` identical; four-cell wall 0.9779, callgrind `Ir` 0.955–0.966 per node; aarch64 row **1.5716** (19/20), held-out 1.4494, guard 0.9381; x86 1.0664 row kept ([report14](report14.md)) |
| 2026-12-06 | plan15 | `G8`: NEON/dotprod twins of the five guide kernels behind run-time detection, bit-identical; four-cell wall **0.7344**, `instructions:u`/`cycles:u` per node 0.8286/0.7689 all lower; same-session pre-NEON row 1.3869 (18/20) → row **1.0919** (19/20), held-out 1.0064, guard 0.9526; reference re-baselined per host ([report15](report15.md)) |
| 2026-12-06 | plan16 | `G8`: the learned guide's auto memo falls 32 MB → 1 MB, tree and `.pvr` identical; four-cell wall **0.9825**, `cycles:u` per node 0.9798; row **1.0698** (19/20), held-out 0.9872, guard 0.9542; a forced 144 MB table cuts `1afa` 22% but moves the hand tree, reported not adopted ([report16](report16.md)) |
| 2026-12-06 | plan17 | `G8`: the 144 MB auto split tried; forced 128/144/160/176 sweep reads 0.926 on four model cells but the strong-20 baseline A/B is **1.0049** (0.970 on cells ≥0.3 s, 1.16–1.30 below 0.2 s) and the hand guard **1.0654**; not adopted, no row; `PD21` grants the wall/claims guard for a table change ([report17](report17.md)) |
| 2026-12-06 | report17a | `G8`: the short-cell loss is not reproducible; the same plan17 binaries read strong **0.9776** (5 repeats) and guard **1.0105**; flat index at 128 MB drives the tree but fails the hand guard **1.1283**, while 144 MB keeps `db6a` at 3.670M nodes; a 144 MB retry is worth a short plan ([report17a](report17a.md)) |
| 2026-12-06 | plan18 | `G8`: the 16 MB split re-tried; strong wall A/B **0.9901** over 5 repeats misses the pre-registered 0.99 by 0.0001, so not adopted and no row; coverage 20/20 vs 19/20, claims 14/14, held-out 0.9981, guard 1.0178; plan17a's 0.9776 was the binary's internal `ms`, not wall; the short-search stall is reproducible and bimodal on `4445` ([report18](report18.md)) |
| 2026-12-07 | plan19 | `G8`: macOS-VM re-baseline; A/A **0.9996** (host gates 1%); row **1.1056** (20/20), matched 1.1077 (20/20), held-out 1.0235, guard 0.9326; no stall (`4445` 1.0145); allocation fixed cost 4.5–5.4 ms (L6, ~1.03); census longer 0.742 vs wider 0.412 (1.0654) ([report19](report19.md)) |
| 2026-12-07 | plan20 | `G8`: L6 adopted; table/filter/proof shares mapped lazily (`Pages<T>`), tree and `.pvr` identical (48/48), fixed cost **−0.005/0.136 ms**, strong A/B **0.9381**; row **1.0477** (20/20), matched 1.0675 (20/20), held-out 0.9881, guard 0.9228 ([report20](report20.md)) |
| 2026-12-07 | plan21 | `G13`: five tested tools (`build_bin.sh`, `ab.py`, `identity.py` + `tree-v1.json`, `census.py`, `divergence.py`) reproduce their readings: 48/48 trees, census exact, allocation 0.36/0.49 ms; HEAD builds to plan20's binary; plan20 census longer 0.742 (removed 1.0095); reuse rule `PD22`; no row ([report21](report21.md)) |
| 2026-12-07 | plan22 | `G8`: L4 explained; the policy is the pin's, the searches are identical to an exact tie resolved by the rules layer's move order, then a Kawano simulation; a model-path order hook A/B **1.0907** and is reverted, no row; `shorten` finds 14-24 against first proofs 29-37 ([report22](report22.md)) |
| 2026-12-07 | decision | parked at 1.0477 (20/20): the remaining levers are ~1%, near this host's noise; `parallel` next, one L4 re-entry plan (`PD23`) |
| 2026-12-08 | closure | `G9`: closed on question 4; long positions 1.14 = node ratio 1.06 x time per node 1.07 on three hosts; `solo` opens ([report22a](report22a.md), [audit8](../../audits/audit8.md)) |
