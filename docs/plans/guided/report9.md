# Report 9 — `G11`: the learned guide as the default

**Plan:** [`plan9.md`](plan9.md) (`G11`). **Session:** plan→execution,
2026-12-02. **Elapsed time:** ~45 min, including the oracle and tablebase
builds. **Status:** executed. All eight gates passed. No search, guide,
inference, evaluation or proof change; the only product change is the
default guide, with the existing data resolution order left in place.

## Owner summary

1. **Did it work?** Yes. The learned guide is now what the prover uses by
   default, and both scores were re-read against the same provari setup.
2. **Where are we?** On one thread with defaults, `470MI` takes **1.58x**
   provari's time and proves 19 of 20 positions (was 2.84x, 15 of 20; target
   below 1.0x). Goal score: **1.52x**, 19 of 24 (was 2.28x, 15 of 24; target
   0.5x or less).
3. **Surprise.** The multi-thread position list improved more than the
   estimate, and one of its positions now beats provari. Provari itself
   missed one position it had selected, and one held-out position was too
   erratic to score.
4. **Needed from you.** Direction: start multi-threading (`parallel`), or
   close `guided` and hunt another single-thread lever? Recommendation:
   `parallel`; the one-thread score is now 1.58x, the goal score 1.52x.
5. **Next.** Without an answer, the next plan session opens `parallel`.

## Goal and verdict

`prove`'s default is now `Guide::Model`. The data resolves in one order —
named `--model`/`--network`, then the embedded copy of a `bundled-data`
build, then `data/` — with **no fallback to hand**; a missing file is a
typed error naming `data/fetch.sh`. `--guide hand` stays the guard, and the
bench `--guide` still selects provari's guide and stays `hand`.

The two product rows use a `/tmp` copy of the release binary built with
`--features bundled-data` (sha256 `081adb77…c3a1`) and name no guide, seed,
model or network. The reference is plan 8's `G12` choice `m1t` (`model`,
one thread, 3-4-5).

| Score | Reference / set | Candidate | Coverage | Geomean | Row |
| --- | --- | --- | --- | ---: | --- |
| multi-thread | `m1t`, `best-v1` strong (24) | defaults | 19/24 (reference 23/24) | **1.5188** | `best-strong/` |
| single-thread | `m1t`, `goal-v1` strong (20) | defaults | 19/20 | **1.5785** | `goal-strong/` |

Both are below the plan's "near 1.60" expectation on the single-thread side
and better on the multi-thread side. The plan's comparison point is plan 8's
hand default on the same reference and sets: **2.2801** and **2.8373**.

## Evidence

All files are under [`measurements/plan9/`](measurements/plan9/); the host,
binaries and data digests are in [`env.json`](measurements/plan9/env.json).

### Rows

- **Multi-thread**, 5 interleaved repeats: 19 claimed factors, 1.0375 to
  2.3652. Five censored: `1051b3d28a27` bound 1.6058, `3004d09cef79` 1.0708,
  `ca6a718431cc` 1.1385, `d5fc1d4aa522` 1.1609, and `9c659792e468` with no
  bound because the reference missed it too. Every candidate claim (19/19)
  was accepted by `470MI check` and `provari check`; every reference proof
  (19/19) by `provari check` with tablebases.
- **Its held-out, after strong:** 4 of 5 claimed, geomean 1.6853, delta
  +0.1665; `285455b84001` unstable (reference spread 103.9%), no factor.
- **Single-thread**, 3 repeats: 19 claimed factors, 1.0432 to 2.3909;
  `1051b3d28a27` censored at bound 1.4106. Every claim (19/19) accepted by
  both checkers; every reference proof (19/19) by `provari check` with
  tablebases.
- **Its held-out, after strong:** 5 of 5, geomean 1.4948, delta −0.0837.
- **Guard:** `--guide hand` 3/3, geomean 0.9371. Candidate mates 18/14/20,
  `child_evals` 904,368 / 3,896,430 / 44,828,946 and `.pvr` sha256
  `32ffb30d…8684` / `71472321…54b3` / `50f062de…f5d0`, identical to plan 8's
  tree. The pre-change fixture runs at `--evals 100000000` are in
  `fixtures/`.
- **Determinism:** three 1-thread default repeats of `core` give identical
  `nodes` 304,690, `child_evals` 3,929,183, `expansions` 177,479 and mate 15.

Details (factors in cell order, lengths against same-session reference mates,
`child_evals`, bounds) are in the ledger footnote
[`docs/bench.md`](../../bench.md) and the measurement README.

## Gates

1. **Correctness. Passed.** Every candidate claim in both rows and both
   held-out readings accepted by `470MI check` and `provari check`; every
   reference proof by `provari check` with tablebases. `make test-full` is
   green, including the veto and model parity.
2. **Default switch. Passed.** `default_guide_is_the_model_and_matches_it`
   pins counters, mate and `.pvr` bytes against explicit `--guide model`;
   `config`/`--json` say `guide=model`; the unit test pins default < file <
   flag; `--guide hand` is unchanged and works without data; a plain build
   in a no-data directory exits 2 naming `data/fetch.sh`, never panics.
3. **Tests without data. Passed.** `make test` is green in a copy with no
   `data/`; `cargo test --workspace --features bundled-data` is green with
   it. Model tests that need the data skip when it is absent.
4. **Determinism. Passed.** See the three repeats above; logging, proof
   collection and configuration are pinned by the existing neutrality tests.
5. **Protocol. Passed.** `v0.5.0` version gate, 192 MB, 10 s, seed 0, gated
   3-4-5 manifest, one host and session, `N = 1`, one process at a time; sets
   and digests gated the runs. No set, cap or memory changed.
6. **No shopping. Passed.** Both rows are recorded as measured; held-out was
   measured after strong; no re-selection, retuning or earlier-row rewrite.
   The held-out readings and the reference's own miss are findings.
7. **Guard. Passed.** `--guide hand` 3/3, geomean 0.9371 (`<= 1.05`);
   counters, mates and `.pvr` identical to plan 8's tree.
8. **Docs. Passed.** The scoreboard's opt-in line is replaced by the default;
   its values match the two new rows; dashboard, ledger, initiative history,
   `bench/README.md`, `architecture.md` and `README.md` agree.

## Scope changes and problems

- **The reference missed `9c659792e468`** on all five repeats, so the
  multi-thread row's reference coverage is 23/24; the cell has no bound and
  the scoreboard says so. The set was selected with the reference at 1/1
  under 9 s, so this is the reference's own cap-boundary instability, not a
  set edit.
- **`285455b84001` is unstable** in the best held-out reading (reference
  spread 103.9%); it carries no factor. The remaining four claim at 1.2442
  to 2.0907, and the held-out delta is +0.1665. The initiative's
  `<= strong + 0.15` guideline belongs to `matched-v1`; the row is recorded
  as measured and the default is not flipped back.
- **`candidate_guide` in `env.json` reads `hand`** because it is the
  driver's option default; `candidate_defaults: true` is the field that says
  the argv named no guide. The measurement README states this.
- **The rows book the bundled product build**, not a file-mode default (a
  file build reads `data/` inside the run). No file-mode diagnostic was
  taken this session; plan 4's file/bundled decomposition remains the
  reference for that edge cost.
- **Oracle and tablebases were built in this session** (`make oracle`,
  `make tablebases`); both digest-checked and never committed.

## Missing tests

The `--candidate-defaults` command shape and the require-bundled gate have
unit tests in `bench/test_bench.py`; the row arithmetic is the existing
driver's. No new proof shape was introduced. The guard fixtures are
measurement evidence, not a test.

## Open parts and next steps

- The default is now the model guide; its single-thread score is 1.5785 and
  the multi-thread score 1.5188, both still above 1.0. The next lever is not
  in this plan: `parallel` for candidate threads is the planned next
  initiative.
- Option 1: plan and execute `parallel`, starting from this report's
  reference (`m1t`) and `best-v1`.
- Option 2: close `guided` with the three audits and pick another
  single-thread lever from `docs/notes/ideas.md`.
- Option 3: run the documentation audit, including the `decisions.md`
  budget finding carried from report 7.
