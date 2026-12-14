# Plan 6 — V3 integration: adopt `atomic-movegen` 2.11.1 (`W11`)

**Item:** V3 ([initiative](initiative.md)); plan 5 filed `W11`
and closed its ask phase ([report5](report5.md)). **Session:** plan
2026-12-13, HEAD `14fcd93`. **Status:** done; 2.11.1 adopted (speed win); gates 1–9 pass. **Report:**
[`report6.md`](report6.md); evidence `measurements/plan6/`.

## Goal

Pin and adopt `atomic-movegen` **2.11.1**, the wishlist-4 patch that
implements `W11`'s castling-rights fast path, with the search unchanged:
identical one-thread counters, mate and `.pvr` bytes. The release is
crate-private; our call sites do not change. A fresh profile is part of the
adoption because the pin changes hot crate code.

**Readback.** Goal: the fastest win prover, twice as fast as provari at its
best. Headline **0.7551x** provari's time on one thread (host
`0aa5dec9aa8f`, CPU 4), goal **0.2404x** all cores, guard **0.9549x** at
target. This plan moves time per node only; a 0.3–1.0% long-band fall would
move the headline to about **0.748–0.753**.

**Expected.** The release's crate probe is **0.867** of 2.11.0 on `child`;
plan 5's prototype put the two-function census at **−13.84%**. In the product
the child effect is **11.10%** of `dfc0` instructions and the rights helper
**1.16%**, so expect a **1.0–1.5%** instruction fall and a **0.3–1.0%**
long-band wall fall (**0.990–0.997**). Goal about **0.238–0.240**, guard
about **0.950**. Confidence medium on the mechanism, low on the wall;
a neutral wall is a mechanism-only result.

## Probes (read-only)

| Fact | Value |
| --- | --- |
| Host / pin | `0aa5dec9aa8f`, 8 CPUs (0–3 Icestorm, 4–7 Firestorm), 16 KB pages; CPU 4; defaults `0-7`; no PMU |
| Release | **2.11.1**, 2026-12-13T20:14:08Z, MIT, rust 1.85; checksum `0052e1fa…`, commit `12099e6e…` (gate 3) |

`W11` stays open: the changelog says the wishlist's absolute child-effect
target was missed, though the relative gate passed. This plan records the numbers.

## Design (Detail, recorded)

1. **Pin and tools.** Both `Cargo.toml`s pin `=2.11.1`; regenerate
   `Cargo.lock`; update `PROVENANCE.md` (`12099e6e…`, `v2.11.1`) and
   `wishlist4.md` (released; relative gate passed, absolute target missed;
   `W11` open). `scripts/unsafe_feature_gate.sh` selects the package by name,
   not the `2.11.0` literal. No prover source change.
2. **Commit and profile.** Commit the pin and tools first. On the clean pinned
   tree run `PGO_DIR=/tmp/470M1-plan6-pgo scripts/pgo_train.sh aarch64 HEAD`;
   the list stays `c110f844…`. The baseline keeps `52cd23a5…`; the candidate
   uses the fresh pair. A pin change touches hot crate code, so retrain before
   the keep A/B (`gotchas`).
3. **Builds, one session.** `scripts/build_bin.sh` baseline from `14fcd93`
   with the committed profile, candidate from the pinned HEAD with the fresh
   profile. Both `bundled-data`; each `build.json` names its profile, 0
   warnings; the baseline reproduces `01343361…`.
4. **A/A, keep A/B.** `bench/ab.py` A/A, then `bench/run_bench.py --side cand
   --baseline-bin`: long 12 cells × 20 repeats, short 4 × 5, `--cpu 4`, one
   process. Long decides; short is a diagnostic.
5. **Census and adoption.** Callgrind on plan 5's ten-FEN probe
   (`--evals 200000`), no-PGO debug builds of both pins, two passes; reuse
   plan 5's `census.py` shape (promote to `bench/profile.py` if copied,
   `PD22`). On a keep, copy the fresh profile into `pgo/`, `make release`,
   then the rows and docs.

## Steps

0. **Preflight (30 min).** Clean tree; `make test-full`; `make release`
   `01343361…`; identity 48/48; oracle, tablebases, `env.json`.
1. **Pin and tools (45 min).** Design 1; tests, clippy, doc, differential;
   owner commit.
2. **Profile and builds (45 min).** Design 2–3; gates 3–4.
3. **A/A and A/B (90 min).** Design 4; gates 5 and 7.
4. **Census (45 min).** Design 5; gate 6.
5. **Adopt and rows (2 h, if kept).** Gates 8–9; then the report (45 min).

**Effort** ~6 h. Overrun: short band 3 repeats, guard 5; never gates 1–7.

## Gates (pre-registered, in order)

1. **Correctness.** `make test-full` (including `unsafe-feature` and `veto`)
   green; the full differential 0/0, EP 87/0/0; `tree-v2` 48/48 for both
   binaries at CPU 4; every claim accepted by `470MI check` and `provari
   check`; `.pvr` bytes equal on every A/B and guard cell. A veto stops.
2. **Same search.** Every A/B cell has the baseline's `found`, `mate`,
   `nodes`, `child_evals` and `expansions`; `.pvr` bytes equal. A difference
   stops the plan.
3. **Release identity.** Archive 2.11.1, checksum `0052e1fa…`, commit
   `12099e6e…`, MIT; `Cargo.lock` has exactly one 2.11.1; the changelog says
   no public API, legality, perft, move order, FEN, terminality, key or
   `ZOBRIST_VERSION` change. A mismatch stops.
4. **Profile.** Candidate profile: `source.commit` == pinned HEAD, no dirty
   field, train digest `c110f844…`, 10 runs/10 `.profraw`, LLVM 23.1.5 ==
   rustc's; both `build.json`s 0 warnings and named profiles; baseline uses
   `52cd23a5…`. A failed run, missing file or version mismatch stops; the
   training list is not edited.
5. **Host and A/A.** `env.json` names host, CPU map and pin; rows record
   `cpu` 4 (or `0-7`). Baseline vs itself: long `|r − 1| <= 0.004`; short
   recorded, resized once if it misses 0.02, and cannot carry a factor. A
   long miss with no resize left ends the plan negative.
6. **Mechanism (census).** Two passes within 1%; nodes identical; the two
   functions' total instructions fall **≥10%** vs 2.11.0; `castling_rights_after`
   is **≤16 Ir/call when out-of-line, or inlined with no call**;
   `child_effect_with_occupancy` is recorded against **≤31**. A <10% relative
   fall ends the plan negative; a missed absolute target is recorded, not a
   stop.
7. **Keep.** Adopt iff the mechanism gate passes and the 20-repeat long band
   is **≤ 1.002**, no long cell worse than **1.01**, counters identical,
   short **≤ 1.02**, guard candidate/base **≤ 1.02**, defaults candidate/base
   **≤ 1.02** with no more stalls. Long **≤ 0.995** is a speed win; **0.995 <
   r ≤ 1.002** is a mechanism-only update. Above 1.002 the release is
   negative: revert the pin and `pgo/`, leave `W11` open.
8. **Product build.** `make release` on the committed fresh profile
   reproduces the measured candidate digest; a difference stops before any
   row.
9. **Rows.** If adopted: headline `goal-v1` strong vs `m1t` at `--threads 1`,
   CPU 4, 3 repeats, old and new same session; held-out `<=` strong + 0.15;
   guard vs provari recorded (target 1.05); goal score `best-v1` strong,
   defaults, `0-7`, 5 repeats, `<= 0.5`, old and new, stalls counted. Both
   checkers. Append the ledger footnote, scoreboard/dashboard and pin row.
   If negative, no row; record the guard and census diagnostics.

## Stop rule

A release whose checksum, commit or changelog differs stops the plan. A
non-identical tree at gate 2 stops it. A census below the 10% relative gate
or a long band above 1.002 ends it negative: revert the pin and `pgo/`, leave
`W11` open. A missed absolute target is recorded; the list is not retuned.

## Owner question

**Direction — adopt on a neutral wall, or require a measured speed win?**
Recommendation: **adopt on neutral** (long `≤ 1.002` with the mechanism gate
passed): 2.11.1 is a patch with no API or key change and the `W11` relative
gate passed. A speed win (`≤ 0.995`) is booked as such; neutral as a
mechanism-only update. The alternative requires `≤ 0.995`. Silence adopts on
neutral. This trigger supersedes the dashboard's "after `proof-db`".

## Risks and non-goals

The release's numbers are crate-local, so the wall may be neutral; the product
A/B is the pin plus its fresh profile, while the no-PGO census isolates the
release. The profile refresh is part of the pin, not a second lever. The
`unsafe-feature` guard must follow the pin or `make test-full` fails. No
change to nodes, proofs, the checker, the ruler, sets, cap, memory, guide
weights, defaults or x86 tuning; no fork or path dependency. `W11` stays open
unless the census meets the absolute target.
