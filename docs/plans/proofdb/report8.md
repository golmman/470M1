# Report 8 — B7: closing `proofdb`

**Plan:** [plan8](plan8.md). **Session:** execution, 2026-12-16.
**Elapsed time:** ~35 min (preflight/tests 8, proof recheck 3, audits 12,
docs/report 12). **Status:** executed; gates 1–5 pass; `proofdb` closes
**met**.

## Owner summary

1. **Did it work?** Yes. The proof database initiative is closed: runs add
   proofs to a durable, crash-safe database, exports pass both checkers,
   and warm and cold runs are reported apart.
2. **Where are we?** Headline **0.735x** provari's time on one thread
   (previous 0.735x, target below 1.0x, met), goal **0.235x** all cores
   (target 0.5x or less, met here), guard **0.940x** (target 1.05x or less,
   met). This closure books no score.
3. **Surprise.** None. The missed warm root-hit check in plan 6 found a real
   cold-run cost; plan 7 removed it, so cold and warm root-hit both read
   20/20 at both thread settings.
4. **Needed from you.** Nothing blocking. One carried Direction: a
   documentation session to bring the three over-budget standing documents
   under budget; recommendation in audit 16.
5. **Next.** Plan the next milestone (a proof for the position after
   1. Nf3 d6) on threads and the proof database; commit the closure.

## Goal and verdict

Goal: close `proofdb` per its done definition — the three audits, the
closing report, the status line and the warm/cold evidence. **Met.** No
product, format, checker, rules, search, default, ruler, score or ledger
change.

Readback: goal the fastest win prover, twice provari at its best; headline
**0.7345x** one thread (host `0aa5dec9aa8f`), goal **0.2354x** all cores,
guard **0.9396x**. No number moved.

## Done definition

| # | Item | State | Evidence |
| --- | --- | --- | --- |
| 1 | Durable and crash-safe | **pass** | B2/B3 store codec, dominance and compaction; cut, bitflip and kill matrices green in `make test-full`; earlier frames and sibling `.pvr` intact ([report2](report2.md), [report3](report3.md)) |
| 2 | Runs add and warm runs read | **pass** | `prove --db` cold adds, warm root/inner lookups, one coordinator, batched frames, counters; `db stats/verify/compact/export` with typed config and `--json` ([report4](report4.md), [report5](report5.md); `tests/proofdb.rs`, `tests/db_commands.rs`) |
| 3 | Exports checkable | **pass** | plan 5 guard 3 + strong 1 exported 4/4 accepted by both checkers; plan 7's 90 evidence `.pvr` rechecked 90/90 by both in closure; an entry is never a claim ([report5](report5.md), [report7](report7.md)) |
| 4 | Warm and cold reported apart | **pass** | plan 7 cold 20/20 both configs, prefill 3,110,837 live, held-out 5/5 both, root-hit 20/20 both; separate results, no mixed geomean or warm-vs-cold/provari factor, no ledger row ([report7](report7.md)) |
| 5 | Regression guard | **pass** | `make test-full` green: 241 fast + 5 ignored Rust tests, 86 Python, `unsafe-feature`, veto; `tree-v2` 48/48 and no-db vs fresh-db counters/`.pvr` bytes equal on three cells (plan 7); no default changed |
| 6 | Licence and provenance | **pass** | no copied fragment in proofdb; `PROVENANCE.md` has no new row; `scripts/licence.sh` green; `Cargo.lock` unchanged |
| 7 | Closure | **pass** | this report; audits [15](../../audits/audit15.md), [16](../../audits/audit16.md), [17](../../audits/audit17.md); status/dashboard/architecture updated; warm/cold evidence in [`measurements/plan7/`](measurements/plan7/README.md) and closure check in [`measurements/plan8/`](measurements/plan8/README.md) |

## Warm/cold evidence

The final readings are plan 7's re-read on host `2dfe37a03b4b` (aarch64,
8 CPUs, CPU 4 pinned), plain bundled release `00b3cc9a…`, cap 10 s, 192 MB,
seed 0; evidence under [`measurements/plan7/`](measurements/plan7/README.md).
Plan 7 supersedes plan 6's 18/20 root-hit result; report 6 is unchanged as
history.

- **Cold** (`goal-v1` strong 20, fresh empty database per cell): **20/20**
  at defaults and **20/20** at `--threads 1`; all 40 found proofs accepted
  by `470MI check` and `provari check`; every database verifies with
  `entries_added > 0`, `root_hits = 0`, `entries_used = 0`,
  `ignored_tail_bytes = 0`.
- **Prefill** (20 one-thread cold databases): union 3,862,878 records,
  3,110,837 live entries after compaction (752,041 dead dropped), 77,269,128
  → 62,216,788 bytes; second compact byte-identical; base sha256
  `2dec2107…71a45ea`.
- **Warm** (fresh copy of the compacted prefill per run): held-out 5
  **5/5** at both configurations (4/5 root hits at each; the remaining cell
  uses inner hits and adds entries); root-hit pass **20/20** at both, every
  run `root_hits = 1`, `entries_added = 0`, `entries_used > 0`, copied
  database byte-identical; base prefill sha unchanged; all 50 warm proofs
  accepted by both checkers. All 90 plan 7 evidence `.pvr` files were
  rechecked 90/90 by both checkers in this closure.
- **No factor.** Cold and warm are reported apart: no mixed geomean, no
  warm-vs-cold or warm-vs-provari factor, no scoreboard or ledger row.

Closure preflight: `make test-full` green (241 fast Rust, 5 ignored Rust,
86 Python, `unsafe-feature`, veto 9 accepted / control rejected); `make doc`
green; product tree identical to `be41c51` apart from the owner's
`docs/notes/notes1.md` edit. Details in
[`measurements/plan8/`](measurements/plan8/README.md).

## Audits

- **15, code / architecture.** No layer, licence, panic, `unsafe`,
  dependency or `String`-error defect; `store` depends only on rules,
  `ProofSink` is a default no-op seam and the no-db path compiles it out.
  Findings: **C1 Low** three non-test files just over ~10 KB
  (`store/error.rs`, `prove.rs`, `config.rs`); **C2 Low** batching window
  implemented twice (app `Pending`, store `Batch`); **C3 Low**
  `bench/proofdb.py` copies `runs.prove` and reads private `runs._rusage`;
  **C4 Low** four public store items have no product caller; **C5 Info**
  committed profile stale, owned by drafted `speed` plan 8.
- **16, documentation.** One home per fact holds; dashboard matches the
  scoreboard. **D1 Medium** carried over-budget standing docs
  (`decisions.md` 28.3 KB, `bench.md` 34.1 KB without ledger,
  `gotchas.md` 9.3 KB now over); **D2 Low fixed** 3 dead relative links
  and the stale architecture anchor; **D3 Low fixed** stale proofdb status
  in dashboard, initiative, architecture and speed row; **D4 Low** glossary
  lacks proofdb terms and carried rule names (deferred to D1's cut);
  **D5 Low** drafted `speed` plan 8 names the pre-closure tree; **D6 Info**
  `workflow`/`proof-format` at the ceiling.
- **17, workflow.** **W1 Low, one process change:** a missed pre-registered
  gate with a named fixable cause should recommend the fix plan first,
  waiver second; report 6 recommended closure at 18/20 and plan 7 fixed it
  in ~25 min to 20/20. Plans 1–7 fit one sitting; gates caught the
  first-create dir sync, stale-profile artifact and cold `--db` cost;
  report 6's question was Direction; no goal or ruler moved; PD22 was bent
  only by the copied run helper (C3).

No correctness or licensing finding.

## Scope changes

- **Docs and closure evidence only (Detail).** Added plan 8, report 8,
  audits 15–17 and `measurements/plan8/`; updated proofdb initiative,
  dashboard, architecture growth path/heading, `AGENTS.md` anchor, three
  dead links and `speed` plan 8's dead report link. No product code,
  `Cargo.lock`, score or ledger change. The owner's uncommitted
  `docs/notes/notes1.md` edit was left untouched.

## Problems, open parts, missing tests

- **Carried docs debt.** `decisions.md`, `bench.md` (without ledger) and
  `gotchas.md` are over budget; glossary rows wait for the same cut
  (audit 16 D1/D4). One Direction is named in the owner summary.
- **Code debt for the next touching plans.** The three over-size files
  (C1), duplicated batching/run helpers (C2/C3) and over-wide store `pub`
  surface (C4).
- **Committed profile stale.** Proofdb plans 4–5 predate `pgo/aarch64`;
  evidence used the plain bundled binary. Drafted `speed` plan 8 owns the
  refresh and its HEAD/sequence need updating if opened (audit 16 D5).
- **Missing tests.** Process-kill/power-loss durability remains B3's
  blind spot; the batching window is pinned with injected clocks, not a
  kill mid-sink-buffer; no other missing test for closure.

## Next steps

1. Commit the closure.
2. Plan the openings initiative for `nf3-d6` on `parallel` + `proofdb`.
3. A documentation session when the owner opens one: audit 16 D1/D4/D5/D6.
4. Next plans touching store/app/bench pay audit 15 C1–C4.
