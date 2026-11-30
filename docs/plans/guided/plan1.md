# Plan 1 — G1–G3: the learned guide behind `--guide model`, and the first held-out reading

**Item:** G1 (take-list), G2 (seam), G3 (model), G4–G5 to the parity
fixtures, G6 (driver), G7 (first row). **Session:** plan 2026-11-30 →
execution. **Status:** executed 2026-11-30; port gate missed as pre-registered. **Report:** [`report1.md`](report1.md).

## Goal

Port provari `v0.5.0`'s provability model and the pruned-SFNNv20 inference it
reads, behind an **opt-in** `--guide model`; keep `--guide hand`
byte-identical; pin `serde_json`; add the driver tests `foundation` missed;
then run the guard row, the first `matched-v1` `strong` row and the first
**held-out** reading at `N = 1`, one host, one session.

## Probes (read-only, 2026-11-30)

Probes read the pinned source and data in `/tmp`

| Fact | Value |
| --- | --- |
| Data | `network.nnue` `3d76258c…5c40b1` (69,142,222 B); `model.json` `51be8f47…31882b` (33,746 B) |
| Network | first u32 `PRV2`: provari's pruned SFNNv20; the legacy V1 format is not used |
| Model | 15 features, 1024 layer weights per side, `"grade": false`, prior per side |

## Take-list (licence and provenance)

Each destination keeps the upstream GPL-3.0-or-later notice, a `Provenance:`
line (source, commit, sha256) and one new
[`PROVENANCE.md`](../../../PROVENANCE.md) row per file and fragment.

| Source at `b87d179` | sha256 | Destination, mode |
| --- | --- | --- |
| `src/model.rs` | `94a64d7d…` | `crates/atomic470mi/src/guide/model.rs`; adapted: typed errors, `dot` beside the network |
| `src/nnue/sfnnv20.rs` | `c74902ba…` | `guide/nnue/{format,accumulator,transform,stacks}.rs`; adapted: pruned only, shakmaty → `atomic-movegen`, split ≤ 10 KB |
| `src/nnue/mod.rs` | `7c8ca4d7…` | `guide/nnue/mod.rs`; adapted facade, `Legacy` absent |
| `src/nnue/legacy.rs` | `3358ff4e…` | `guide/nnue/shared.rs`; fragment: `Transformed`, `Reader`, `changed_squares` |
| `src/dfpn/atomic.rs` | `b8cb9dc7…` | `guide/model.rs` (features), `dfpn/guide.rs` (model branch), `dfpn/numbers.rs` (model `scale`), `dfpn/expand.rs` (context); adapted |
| `src/eval.rs` | `8952fec2…` | `eval.rs`; fragment `material(pos, color)` |
| `data/fetch.sh` | `44ea8141…` | `data/fetch.sh`; adapted text, same digests |

Data goes to `data/`, uncommitted (`.gitignore`).

## Steps

1. **Seam.** `Guide::step(&mut self, pos, mover, attacker, children, plain,
   depth)`; `Hand`/`NoGuide` ignore the context and keep today's body. The
   model guide owns `Model`, `Network`, per-depth `Accumulator` frames,
   `Transformed` and `RefreshCache`; `Dfpn` only passes depth and children.
2. **Model.** Load, 15 features from the attacker (material, pieces, touching,
   check, moves, forcing, strong, cheapest, open, good, losing, fifty, net,
   `net_ahead`, `net_behind`), prior-centred logit, step `2/(1+e^-x)`, seed
   perturbation through the odds. `scale` gains `10^(±0.25·logit)`; steps
   0/1/2 keep the hand formula bit-for-bit.
3. **NNUE.** `PRV2` only: refresh/update, transform, stacks 1024→32→32→1;
   value in 208/pawn units, `DECISIVE = 5·208`; typed error on a wrong
   version or a mixed accumulator.
4. **Config/CLI.** `guide = "model"`, `--model FILE`, `--network FILE` (TOML
   keys under `[prove]`, default < file < flag); defaults `data/model.json`
   and `data/network.nnue`; missing/unreadable is a typed error; `--json` adds
   `guide`, `model_sha256`, `network_sha256`. The network loads once at the
   edge, outside the 192 MB search budget.
5. **Pin.** `serde_json = "=1.0.154"` in all three manifests (`C2`, lock
   unchanged); licence gate.
6. **Driver.** `--candidate-guide model --candidate-model --candidate-network`,
   candidate data digest gates, both digests in `env.json`; `make bench-model`;
   `bench/README.md`.
7. **Rows**, then `report1.md` with elapsed time.

## Tests

- **Parity:** a fixture FEN set (start, castling, legal en passant,
  explosion-adjacent, both sides) with expected network value, `Transformed`
  bytes and `predict` f32 bits, generated once from the pinned source by a
  script under `measurements/plan1/`, committed with a provenance row;
  bit-exact, mismatch is a veto.
- **Seam:** hand/none steps unchanged; model step in `[0, 2]`; prior centring;
  a wrong network version and a mixed accumulator are typed errors.
- **Config:** model requires both files; unknown keys and bad values error;
  the default stays `hand`; `--guide none` unchanged.
- **Hand byte-identical:** three guard cells, counters and `.pvr` bytes
  against the pre-plan binary, `core` `instructions:u` within +0.5%.
- **Determinism:** three model runs at fixed `--evals` identical.
- **Driver (new `bench/test_bench.py`, run by `make test`):** selection retry
  (fast 1/1, slow 2/3, two failures out), held-out split (every 5th), digest
  gates (corpus, `high200`, set, network, model), candidate command shape,
  `--split held-out`.

## The first row and the first held-out reading

Preflight `make test-full`; keep the pre-plan binary (sha256, `core`). One
host, one session, cap 10 s, memory 192 MB, 3 interleaved `ref,cand` repeats,
`N = 1` (`PD13` suspends calibration).

- **Guard:** 3 cells, both `--guide hand`; gate `<= 1.05`; evidence for gate 3.
- **`matched-v1` strong (20):** reference `--guide model --seed 0
  --threads 1`; candidate `--guide model` + data; claim runs with `--proofs`,
  both checkers. Books the ledger row.
- **First held-out (5):** the `matched-v1` split — `285455b84001`,
  `62e7209914b8`, `acb4a127c8c8`, `core`, `faee216ab7f0` — same protocol, run
  only after the strong row, never tuned on; beside the row, not in its
  geomean.
- **`goal-v1` at `N = 1`:** reference adds `--tablebases 3-4-5`; candidate as
  matched (no tablebase verdict, `PD14`); distance footnote, same session.

## Gates (pre-registered)

1. **Provenance:** rows and notices complete; licence gate green; data
   digests recorded and uncommitted; nothing from `/tmp` committed.
2. **Correctness:** `make test-full`; parity fixtures bit-exact; every
   candidate claim accepted by `470MI check` and `provari check`; a
   disagreement is a veto.
3. **Hand:** counters and `.pvr` bytes identical on the three cells,
   `instructions:u` within +0.5% on `core` (refactor gate; wall diagnostic);
   guard geomean `<= 1.05`.
4. **Determinism:** completed 1-thread model searches repeat identically; a
   censored search differs only at the wall cut (`foundation` finding).
5. **Port stop rule:** `deep-win`, seed 0, 10 s: candidate model proves in
   **`< 2.5 s`** with a claim accepted by both checkers; else stop before the
   rows and report.
6. **Measurement:** 3 repeats, medians, spreads; cap, `N`, memory, tablebases
   and coverage stated with each geomean. `matched-v1` strong: coverage `>=`
   the reference's (20/20) and the geomean booked; `< 1.0` meets the stage,
   `1.0–1.5` sends the L-ladder to plan2, `> 1.5` fails the port. The nine
   `foundation`-claimed common cells must fall to `<= 1.5`, else a finding.
   Held-out: coverage `>=` the reference's and geomean `<=` strong + 0.15, else
   a finding blocks the milestone claim.
7. **Scope:** opt-in only, default `hand`; no set edit, no cap change, no
   earlier row rewritten; `make test-full` green.

## Effort, split rule, report

~4–5 h: take-list and port ~2.5 h, tests and driver ~1 h, rows ~1 h. If the
NNUE split overruns one sitting, stop after the model + features + hand gate
(stage A), write `report1.md` with the gates that ran, and carry G4/G5 and the
rows into plan2 — a stated split, not an extension. The report
states goal and verdict, **elapsed time**, evidence paths, rows, gates, scope
changes, findings, open parts and next steps.

## Risks and non-goals

No training, fine-tuning, default switch, threads, candidate tablebases,
legacy network format, re-pin, set edit or checker change.

| Risk | Mitigation |
| --- | --- |
| Inference cost eats the tree gain | gate 5; profile; `--guide none` control |
| Rules-vocabulary adaptation changes values | bit-exact fixtures; veto |
| 69 MB network counted as memory | loaded once, outside the budget |
| Held-out becomes a tuning set | fixed upstream weights; held-out after strong |
