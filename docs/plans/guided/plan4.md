# Plan 4 — G8: the edge cost — the per-run tax the matched set punishes

**Item:** G8. **Session:** plan 2026-11-30 → execution. **Status:** executed
2026-11-30; row 1.5924 (19/20), held-out 1.4607. **Report:**
[`report4.md`](report4.md).

## Goal

After plan 3 closed L2 as a measured miss and dropped L1 on placement, the
largest lever left is **not in the search**. Every candidate `--guide model
--json` run pays a fixed ≈0.23 s the reference never pays: a 69 MB network
read (27 ms) plus two SHA-256 digests (205 ms). provari embeds its data
(`include_bytes!`, `src/main.rs:566` at `b87d179`) and prints no digest. Eight
of the 19 claimed cells have a reference wall at or below 0.31 s, so **there
the tax is the factor**. Remove it without losing evidence: digests verified
out of band by the driver (it already gates them), the load amortised as the
reference does it, one booked `matched-v1` row, and the census plan 5 needs.
No search change is claimed, whatever the row reads.

## Probes (read-only, 2026-11-30, HEAD `da63f1f`, one host)

| Fact | Value |
| --- | --- |
| Candidate floor/load/digest | `prove --evals 1`: 7.3 ms `--guide none`, **34.1 ms** `--guide model`, **239 ms** with `--json` (medians of 5, hot cache) |
| Where the hash is | `src/app/commands/prove.rs:36`: only the `Guide::Model` arm, only under `--json`; `hand` never paid it (the guard column is clean) |
| Reference data | bundled at build, no digest; `e026f93c8241` proves in **12.9 ms**, `ae8763570b09` 14.1 ms, `9a8566095b1f` 21.1 ms |
| The tax is the factor | plan 1 walls minus 0.234 s (arithmetic, not a row): geomean **3.4348 -> 1.7182**; the eight small cells move 12.7/17.9/19.6/10.4/5.0/4.1/3.5/2.2 -> 1.6/1.3/1.6/1.8/1.5/1.6/1.7/1.4 |
| Digest alone | minus 0.204 s: **2.0967** |
| L2 re-read | plan 3's 1.0353 carried the tax on **both** arms; minus it, **1.0482** — a stronger miss, not a rescued one |
| Driver | `data_digests()` already sha256-gates the files in Python and never reads the candidate's printed digests; `tests/model_guide.rs:68` pins them |

## Steps

1. **Baseline.** `git archive HEAD` to `/tmp/470M1-base-plan4`, release build,
   sha256. Record guard and model counters and `.pvr` on `core`, `deep-win`
   and three strong cells, and the three timings above. A mismatch with
   plan 3's values stops the plan.
2. **Digests out of band.** Add `--data-digest` / `[prove] data_digest`
   (default `false`) and print `model_sha256`/`network_sha256` only when set;
   without it `--json` hashes nothing. The driver keeps its own
   `data_digests()` gate, asserts the candidate argv omits the flag, and gains
   a test that a wrong `--candidate-network` still fails. Note in
   [`bench.md`](../../bench.md): digests are verified once per session, never
   inside a timed run; the plan 1 and 3 rows are not rewritten.
3. **Load path.** Mirror the reference: a `bundled-data` cargo feature on the
   **binary** crate that `include_bytes!`s `data/network.nnue` and
   `include_str!`s `data/model.json` when no `--network`/`--model` is named
   (`Network::from_bytes`, `Model::from_text` already exist for parity).
   Default off, so `make test` never needs the data; feature and no-feature
   builds must give identical counters and `.pvr`. If embedding breaks the
   build budget (time, ~74 MB binary), fall back to an mmap read; the row does
   not wait for this step.
4. **Row.** `matched-v1` `strong`, three interleaved repeats, one session,
   cap 10 s, 192 MB, `N = 1`, digests gated out of band; held-out **after**
   strong. Book the geomean even if `> 1.0`, with the fixed-cost
   decomposition beside it, so it is not read as a search win.
5. **Search census (diagnostic, time-boxed 1 h).** Callgrind function profile,
   `--guide model`, no `--json`, fixed `--evals`, on `18985b7b1ff9` and
   `core`; split plan 3's 65.39 % "search, rules and app" into movegen
   legality, child generation, table probe/store, numbers/iteration and
   proof/walk. Name the largest entry and its share; state the blind spot
   (instructions, not cache misses or wall). Implement nothing.
6. **Report** with elapsed time; if time runs out, steps 1–4 are the
   deliverable.

## Tests

- **Digest contract:** default off; on prints both digests, equal to
  `data/fetch.sh`'s; counters, mates and `.pvr` identical either way (pin
  `tests/model_guide.rs`); `--guide hand --json` still prints neither.
- **Driver:** candidate argv has `--json` and no `--data-digest`; the
  out-of-band gate still rejects a bad `--candidate-network` and
  `--candidate-model`; command-shape test updated.
- **Bundled load:** model-guide and parity tests run with and without
  `--features bundled-data`; `--guide hand` byte-identical; a build without
  the data files and without the feature still works.
- **Determinism:** three completed 1-thread model searches repeat counters.

## Gates (pre-registered)

1. **Correctness.** `make test-full` green (lint, licence, fast and slow
   tests, `unsafe-feature`, veto, differential 0/0, model parity bit-exact);
   every candidate claim accepted by `470MI check` and `provari check`.
2. **Hand (`PD14`).** `--guide hand` counters and `.pvr` bytes identical to
   step 1 on the three guard cells; guard geomean `<= 1.05`; `core`
   instructions within +0.5 %.
3. **Digests out of band.** With `--json` and no flag, `--evals 1` on
   `1eb80b92f92c` reads `<= 45 ms` (from 239 ms, 3 repeats) and no file is
   hashed; the driver's gate is unchanged and tested. Nothing is lost:
   `env.json` still records every digest.
4. **Load path.** If adopted, counters and `.pvr` identical with and without
   the feature, and `--evals 1` model runs read `<= 15 ms` (from 34 ms). If
   it is not adopted, that is a finding and the row still books.
5. **Row.** Coverage stated (plan 1 read 19/20; the milestone needs 20/20);
   every claim accepted; held-out coverage `>=` the reference's and geomean
   `<=` strong + 0.15; the decomposition printed beside the geomean;
   expectation **≈1.72**; above 2.0 is a finding, not a re-run.
6. **Measurement protocol.** Cap 10 s, 192 MB, `N = 1` (`PD13`), one host,
   one session, three interleaved repeats; sets and digests driver-gated; no
   earlier row rewritten.
7. **Scope and provenance.** No training, new data, threads, tablebases,
   default guide switch, checker or proof-format change, set or cap edit, or
   re-pin. Nothing is copied, so no `PROVENANCE.md` row; the `bench.md` note
   is the only standing-doc change.

## Reframe (the option that changes the formulation)

The tax says the **unit** of the product metric is a process, and a process
has a start-up bill: eight cells are decided by it, and plan 5's census may
show the 11 large ones are tree-bound. Option: a **session mode** (`470MI
bench --set FILE`, one load, many proves) with corpus throughput beside the
per-process column; the reference has none, so it is a new column, not a
`matched-v1` row, and `PD1` needs an owner decision. Estimated gain: up to
the whole 0.23 s per cell, which is this plan's own lever. Cheapest decisive
experiment: already measured (239 vs 34 ms; search 11 ms). Do not build it
here; the row is the deliverable.

## Effort, non-goals, risks

~4–5 h: baseline and digest flag ~1.5 h, load path ~1 h, row and held-out
~1.5 h, census ~1 h, report ~0.5 h. Non-goals: further L1/L2 work, training,
new data, a default guide switch, threads, candidate tablebases, a
proof/checker change, a set/cap edit, a re-pin, a session mode, a second row.
If the digest flag overruns, stop after its tests and write the report.

| Risk | Mitigation |
| --- | --- |
| The row looks like a metric trick | old rows stand, the decomposition is printed, `bench.md` notes it, the driver still gates digests |
| Evidence is lost with the digest | the driver hashes the files once per session; `env.json` records them |
| Embedding bloats the build | feature-gated, default off; measurement decides; falls back to a file read |
| L2 is re-litigated | plan 3's measurement stands; its footnote says the tax made it read *better* than it was |
| The census eats the sitting | time-boxed to 1 h, after the row; it names plan 5's lever or waits |
