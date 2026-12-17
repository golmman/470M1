# Plan 1 — O1: scale probe and estimate for the opening proofs

**Item:** O1 ([initiative](initiative.md)).
**Session:** plan 2026-12-17, HEAD `7860054`. **Status:** planned.
**Report:** [`report1.md`](report1.md); evidence in `measurements/plan1/`.

## Goal

Measure, read-only, how the current release behaves on `nf3-d6` (after
`1. Nf3 d6`, White to move) and `start` (starting position, White to move):
rates, fills, root-number growth, the proof-memory ceiling, and whether a
warm restart from the proof database preserves work. State an
order-of-magnitude wall, memory and size estimate, the resume design for
O2–O5 and the remaining effort. No product code.

**Readback.** Goal: the fastest win prover, twice provari at its best.
Headline **0.735x** provari's time on one thread (target below 1.0x, met),
goal **0.235x** all cores (target 0.5x or less, met here), guard **0.940x**
(target 1.05x or less, met). This plan moves no score; it sizes the opening
milestones.

**Expected.** No speed gain or product change. Both positions are outside the
bench and expected to stay unproved in the bounded probe; 192 MB should hit
`proofs_full` before the cap. Confidence is high on "no score", low on the
solve wall. A found win is verified and recorded; the plan is not extended.

## Probes (read-only, from the tree)

| Fact | Value |
| --- | --- |
| Positions | `nf3-d6`: `rnbqkbnr/ppp1pppp/3p4/8/8/5N2/PPPPPPPP/RNBQKB1R w KQkq - 0 2`; `start`: `rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1` |
| Binary | `make release` (`bundled-data`), digests recorded; defaults model guide |
| Split and ceiling | `--seconds` sizes the proof share, so cap and memory are pinned per probe; `solve` stops at `proofs_full`, while a full table only costs speed |
| Tools | no existing tool records per-second progress with database stats; `bench/runs.py` keeps only the stderr tail |
| Signals and resume | no SIGINT/SIGTERM handling, no snapshot/resume; stop knobs are `--seconds` and `--evals`; no move-limit flag |

## Design (Detail, recorded)

1. **One-off probe.** `measurements/plan1/probe.py` drives one run at a time,
   tees stderr progress to a parsed series (elapsed, nodes, rate, root
   numbers, fills, iteration, proofs full) and records final JSON, wall, exit
   code and `db stats`/`db verify` where used. It reuses `bench/runs.py`
   helpers, books nothing, and is one-off because no tool captures the series
   plus database stats (PD22); if reusable, promote it to a tested tool.
2. **Environment.** Preflight records host, CPU map, `nproc`, RAM, free disk,
   pin; clean tree; `make test`; release and data digests; checkers and oracle
   available. One process at a time; probes at defaults (all cores under
   `taskset -c 0-(P-1)`, learned guide); effective config recorded per run.
3. **Probe A — default-memory ceiling.** Both positions, 192 MB,
   `--seconds 300`, fresh database under `/tmp` (deleted after stats), cap
   5 min. Record time to `proofs_full` if hit, final root numbers, counters,
   fills and database stats; if not full, record fill at cap.
4. **Probe B — growth at large memory.** Both positions, `--seconds 600`, at
   `M` MB: `4096` if half of RAM allows, else the largest power-of-two MiB at
   most half of RAM (recorded; if below 1024 use what fits and say why). Fresh
   `/tmp` database, cap 10 min. Record the series, final root numbers,
   counters, fills, database size and fact rate; if `proofs_full` hits, record
   time and stop, no extension.
5. **Probe C — warm segments (`nf3-d6` only).** At 1024 MB, `--seconds 150`
   and `300` give the same split (table 512, proof share 511, memo 1 MB): one
   continuous 300 s cold run against two 150 s runs sharing one fresh database
   (the second warm from the first). Compare nodes, root numbers at 150 s and
   300 s, facts added and reused, fill and database state — bounded segments
   with warm seeding against a continuous run at equal wall.
6. **Found wins.** If a probe finds a win, check `--proofs` with `470MI check`
   and `provari check`, record both verdicts and copy the accepted `.pvr` to
   `measurements/plan1/proofs/`; stop runs on that position. An entry or
   checkpoint is never a claim; a proof is reported as a milestone candidate,
   not a milestone claimed here.
7. **Estimate and recommendation (report).** State nodes/s, evals/s, facts/s,
   bytes/fact, fill times and root proof/disproof trend; an order-of-magnitude
   wall and memory estimate for both positions with assumptions and
   uncertainty (say if the trend supports no finite estimate); the capacity
   verdict against `proofs_needed` and `proofs_full`; the resume verdict —
   full-state checkpoint, warm segments or hybrid, plus capacity remedy —
   from Probe C and A/B; and an effort estimate for O2–O5 in sessions and
   wall.

## Steps

0. **Preflight (25 min).** Environment, clean tree, `make test`, release and
   data digests, disk/RAM check, checkers and oracle; `env.json`.
1. **Probe A (15 min).** Design 3 for both positions; parse; database stats and
   verify; remove `/tmp` database after stats.
2. **Probe B (25 min).** Design 4 for both positions; parse; fact rate, fill,
   database size; remove `/tmp` database.
3. **Probe C (15 min).** Design 5; compare warm segments with continuous.
4. **Found wins (≤ 20 min, only if any).** Design 6: check, copy accepted
   proof, record verdicts.
5. **Estimate and report (50 min).** Design 7; `report1.md`, README,
   initiative history/status, dashboard.

**Effort** ~2 h 30 min wall (about 40 min of search). Overrun: drop Probe C
only if host resources block it and say so; never extend a cap.

## Gates (pre-registered, in order)

1. **No product change.** `git status`: only `docs/` and
   `measurements/plan1/` (owner's `notes1.md` untouched); `make test` green;
   no source, checker, format, rules, search, default, ruler or set change. A
   difference stops.
2. **Probe integrity.** Every run exits 0 with its recorded config; series
   parse and are monotone in elapsed/nodes with fills in `[0, 1]`; final JSON
   counters are at least the last sample's; database runs verify and record
   stats; a panic, OOM or unexpected exit stops.
3. **Completeness.** A covers both positions; B covers both at the recorded
   memory; C covers `nf3-d6` continuous and two-segment; `proofs_full` times
   and any lowered-memory reason recorded; no raw transcripts or large
   database files committed.
4. **Estimate and recommendation.** The report states rates, fill times and
   root trend; an order-of-magnitude wall and memory estimate for both with
   assumptions and uncertainty; the capacity verdict; the resume verdict with
   O3 mechanism and capacity remedy; and an O2–O5 effort estimate. No solve is
   claimed without both checker verdicts.
5. **Correctness and licence.** `scripts/licence.sh` green; no copied source
   or new dependency; every found proof accepted by both checkers; database
   verified; no proof claimed from an entry alone.
6. **Closure.** `report1.md` opens with the owner summary and states the
   verdict; measurement README, initiative history/status and dashboard
   updated; next plan named.

**Stop rule.** Gate 1, panic/OOM, unexpected exit or missing data stops. Caps
are hard: a longer probe is a new pre-registered plan. A found win ends runs
for that position. An inconclusive estimate names one next probe or flag; no
extra runs here.

## Owner questions

None. All choices are Detail (owner may veto). Direction: probe first, then
O2 interruption/inspection, then O3 sized by this report. If `start` reads
out of reach, the report recommends a Direction decision; no goal change.

## Risks and non-goals

Ten minutes may not extrapolate to days; threaded counters vary;
host noise affects rates; large memory and a database need disk and RAM
(recorded); a proof may take checkers time. No search, table, CLI, checker,
`.pvr`, rules, default, ruler or set change; no checkpoint or signal code; no
ledger row or score claim; no cap shopping; no claim from an entry or
checkpoint.
