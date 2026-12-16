# Plan 6 — B6: warm and cold readings

**Item:** B6 ([initiative](initiative.md)).
**Session:** plan 2026-12-16. **Status:** planned.
**Report:** [`report6.md`](report6.md); evidence in `measurements/plan6/`.

## Goal

Run the B1 §5 warm and cold workloads on one host and report them apart:
cold `goal-v1` strong 20 with a fresh empty database per cell; a compacted
prefill built from the 20 one-thread cold databases; warm `best-v1` held-out
5 and a warm root-hit pass on the 20 at defaults and `--threads 1`. Every
found proof must pass `470MI check` and `provari check`. Add a reusable bench
driver; no product-code change, score, factor or ledger row.

**Readback.** Goal: the fastest win prover, twice provari at its best.
Headline **0.7345x** provari's time on one thread (host `0aa5dec9aa8f`), goal
**0.2354x** all cores, guard **0.9396x**. This plan moves no headline; it
closes the `proof-db` evidence and books no row.

**Expected.** No headline gain. Likely positive for `proof-db`: cold runs add
entries, the prefill verifies and compacts, warm runs show root/inner hits,
and the root-hit pass finds 20/20 roots at both configurations with accepted
exports. B1's 38.8% shared-position census remains a candidate, not a speed
claim.

## Probes (read-only, 2026-12-16)

| Fact | Value |
| --- | --- |
| Sets | `goal-v1` strong 20; `best-v1` held-out 5; disjoint |
| Fixed workloads | B1 design §5: cap 10 s, 192 MB, seed 0, release `bundled-data`, defaults and `--threads 1`; both checkers |
| Surface | `prove --db PATH` with `--proofs`; `--json` `db` counters; `db verify/stats/compact/export`; default guide is learned, seed 0 |
| Store | v1 is a 12 B header then self-contained frames; no merge command; union is one header plus every source file's frames, then `db compact` |
| Bench | `bench/runs.py` and `run_bench.py` have no `--db` driver; plan 4/5 scripts are one-off checks, not workload readings |

## Scope (Detail)

- **Bench tool.** Add `bench/proofdb.py`, stub tests in `bench/test_tools.py`
  and a `bench/README.md` row (PD22: no bench `--db` tool). It uses
  `runs.py`/`runs.cells`, runs one process at a time, pins one-thread runs to
  CPU 4 and defaults to all available CPUs, records effective
  `config.threads` and refuses a mismatch. Output has no factor or geomean
  field. Stub tests cover argv, thread/CPU checks, JSON and checker verdicts,
  and a rejected non-header concatenation input.
- **Cold.** `goal-v1` strong 20 at both configurations, one run per cell per
  configuration, fresh empty `--db` path each, `--proofs` into evidence.
  Record exit, found, mate, wall, nodes/child_evals/expansions, all `db`
  counters, stats/verify, database bytes and proof verdicts. Found cold runs
  add entries, have zero hits/used and verify; an unproved cell is recorded
  coverage, never dropped or retried at a new cap.
- **Prefill.** Verify the 20 one-thread cold databases; concatenate one
  header with each file's frames in sorted cell order into a scratch file;
  verify it; `db compact` once, then verify and compact again, which must be
  byte-identical. Record stats, compact reports, bytes and sha256 in
  `prefill.json`. Warm runs never use the base directly.
- **Warm.** Copy the compacted prefill to a fresh path per run so all start
  from identical bytes and one run cannot feed another. Run held-out 5 at
  both configurations, then root-hit 20 at both, with `--proofs` and the same
  cap/memory/seed. Record root/inner lookups/hits, entries loaded/added/used,
  wall, work counters where a search runs, ignored tail, compacted, database
  bytes and both checker verdicts. Root-hit runs have
  `root_lookups = root_hits = 1`, add no entries and leave the copy
  byte-identical.
- **Reporting.** Separate `cold/results.json`, `prefill.json` and
  `warm/results.json`, with separate defaults/one-thread tables. Commit
  `env.json`, `build.json`, results, every produced `.pvr` under `proofs/`,
  and README; keep databases and logs in scratch, never commit oracle
  artifacts, transcripts or `__pycache__`. Descriptive wall/medians only: no
  mixed geomean, no warm-vs-cold or warm-vs-provari factor, no ledger or
  scoreboard change.
- **Boundary.** Only `bench/proofdb.py`, `bench/test_tools.py`,
  `bench/README.md`, docs and `measurements/plan6/` change. No `src/**`,
  `crates/**`, format, checker, rules, search-default, ledger, dependency or
  `Cargo.lock` change. No copied code or provenance row.

## Steps

0. **Preflight (10 min).** Clean tree; host probe `env.json` (`PD19`);
   `make test`, `make doc`, `make oracle`; release digest and data digests in
   `build.json`.
1. **Tool (45 min).** `bench/proofdb.py`, stub tests, README row.
2. **Cold (70 min).** 40 runs (20 × two configurations), both checkers,
   stats/verify, `cold/results.json`.
3. **Prefill (25 min).** Frame union, verify, compact twice, `prefill.json`.
4. **Warm (55 min).** Held-out 5 and root-hit 20 at both configurations from
   fresh copies, both checkers, `warm/results.json`.
5. **Regression/report (45 min).** One-thread no-db/fresh-DB identity;
   identity 48/48; `make test-full`; README; `report6.md` last; initiative
   history and dashboard (plan 6 done, B7 closure next).

**Effort** ~4 h. Overrun: cut descriptive summaries, never a run, checker
verdict or gate.

## Gates (pre-registered, in order)

1. **Boundary.** Only allowed bench/docs/measurement paths change; no
   product, format, checker, rules, default, dependency or `Cargo.lock`
   change; `make test`, `make doc` and licence gate green.
2. **Tool.** `python3 -m unittest discover -s bench -p 'test_*.py'` green;
   tests cover both configurations, filename/thread pinning, checker
   disagreement, frame union input errors and absence of ratio/geomean fields.
3. **Cold.** Exactly 20 cells × 2 configurations, fresh empty DB each,
   `--seconds 10 --memory 192 --seed 0`, release bundled binary, default
   guide; every found `.pvr` accepted by both checkers; every cold DB
   verifies with `entries_added > 0`, `root_hits = 0`, `entries_used = 0`,
   `ignored_tail_bytes = 0`; coverage/unproved recorded; no factor.
4. **Prefill.** All 20 source DBs and the concatenated union verify; compact
   preserves the live union (counts add up), second compact byte-identical;
   stats health ok; sha256, bytes and both compact reports recorded.
5. **Warm.** Root-hit 20/20 at each configuration: found, root hit 1,
   `entries_added = 0`, copied DB byte-identical, both checkers accept every
   exported `.pvr`. Held-out 5 all reported at both configurations with
   root/inner hits, entries added/used, wall, work counters, coverage and
   checker verdicts; every found proof accepted. Base prefill sha256 unchanged
   before/after all warm runs. No mixed geomean, warm-vs-cold/provari factor,
   ledger row or score change.
6. **No regression.** `make test-full` green including slow, unsafe-feature
   and veto gates; `bench/identity.py --expect bench/golden/tree-v2.json
   --cpu 4` 48/48; existing one-thread counter/`.pvr` byte tests unchanged;
   one-thread `4445f150cfad` no-db and fresh `--db` have identical counters
   and `.pvr` bytes; no default or score change.
7. **Closure.** `report6.md` opens with the owner summary, maps gates to
   evidence; README, env/build/results/prefill/proofs complete; architecture
   unchanged if no product change; initiative history and dashboard say plan
   6 done, B7 closure next.

**Stop rule.** A wrong accepted proof, missing checker verdict, failed
prefill verify/compact, mutated base or cross-run warm state, missing required
run/configuration, mixed factor or booked row, or boundary breach stops; no
gate is weakened. An unproved non-root cell is recorded, never hidden.

## Owner questions

None. Tool shape, per-run prefill copies, frame-concatenation union, result
schema and tables are Detail; the owner may veto.

## Risks

A shared prefill would leak warm writes: use fresh copies and gate the base
digest. Frame concatenation could hide damage: verify sources, union and
compact twice. Warm readings are not a speed claim: separate tables, no
ratios/geomeans or ledger row. Keep large scratch databases out of git.
