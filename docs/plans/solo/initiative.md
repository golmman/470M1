# Initiative: `solo` — the one-thread search, faster than provari's

**Serves:** `beat-provari` ([`PD26`](../../decisions.md#pd26--close-guided-open-solo)).
**Opened:** 2026-12-08. **Status:** closed 2026-12-09: `beat-provari` met at 0.979x, re-read 0.986x; plans 1–5 in the history ([report5](report5.md)).

## Goal

Bring the single-thread score below 1.0 with `470MI` defaults and
`--threads 1`, by first measuring where our one-thread run spends more than
provari's on one host, then removing the largest measured costs, whatever
part of the program they sit in.

## Evidence at opening

From the booked rows, no new run
([`guided/measurements/plan22a/`](../guided/measurements/plan22a/README.md),
[report22a](../guided/report22a.md)):

- The 12 long positions read 1.14 on three hosts (1.1396, 1.1442, 1.1420):
  a node ratio of 1.06–1.08 times a time per node of 1.06–1.08. On the
  8-core VM time per node is above 1.02 on 11 of the 12.
- The node ratio is the exact-tie ordering artifact of guided report 22.
  The time per node was last split on x86 (guided report 12: the model step
  and the number handling above provari's, legality and allocation below).
- The 7 short positions are mostly a fixed cost outside the search, about
  11 ms per run on both sides on the 8-core VM.

Estimate: time per node at parity takes the long positions to about 1.06 and
the score to about 1.0–1.02; below 1.0 needs both terms. An estimate, not a
measurement.

## Done definition

All rows: cap 10 s, 192 MB, 3 interleaved repeats (5 where a plan says so),
one host and session, `--threads 1` on both sides for the single-thread
lines; every reading also states the long positions' node ratio and time
per node (`bench/decompose.py`).

1. **Single-thread score.** `goal-v1` strong against `m1t`, defaults with
   `--threads 1`: geomean **`< 1.0`**, coverage `>=` the reference's, every
   claim accepted by `470MI check` and `provari check`.
2. **Held-out.** The `goal-v1` held-out 5, after strong, never tuned on:
   coverage `>=` the reference's, geomean no more than 0.15 above strong.
3. **Guard.** `--guide hand --threads 1`, 3 cells, geomean `<= 1.05`.
4. **Determinism.** At `--threads 1` repeats give identical counters; a
   tree-changing lever re-records `tree-v1` in its own plan, and its guard is
   wall plus claims ([`PD21`](../../decisions.md#pd21--table-size-and-the-hand-guard)).
5. **Goal kept.** The multi-thread score re-read at closure, still `<= 0.5`
   with coverage `>=` the reference's.
6. **Closure.** A closing report, the three audits, the status line, the
   ledger rows.

**Stop rule.** Plan 1 changes no product code. If its cost table does not
name levers whose estimates together reach below 1.0 on the 8-core VM (or
the plan's host), `solo` parks with that table and the recommendation goes
to `proof-db`.

## Non-goals

Threads and the multi-thread search beyond keeping its score; a ruler,
reference, set or cap change; new or retrained guide weights; checker,
`.pvr` or JSONL changes; `proof-db`; a fork or path dependency of
`atomic-movegen` (asks go in a `wishlistN.md`, `M7`).

## Items

| # | Item | Content |
| --- | --- | --- |
| S1 | **Cost table** | plan 1: both binaries on the long positions, one host, `--threads 1`; time per node by area (rules, guide, numbers, table, proofs, other) from sampled profiles; the extra nodes by cause (`census.py`, `divergence.py`); a trivial-budget start-up wall of both binaries, which also tests whether the two `ms` timers compare; a ranked lever list with estimates |
| S2 | **Band reading** | `run_bench.py`'s summary prints the short and long geomeans and the long node ratio and time per node beside the score, with a test (question 5; audit 7 W1, audit 8 W1) |
| S3 | **Levers** | one plan each, in S1's order; each pre-registers its estimate and keep bar and runs an A/A before its A/B. Candidates carried in: the length-capped first pass (`PD23`'s L4), the table size (L5) |
| S4 | **Upstream asks** | `wishlistN.md` requests where S1 puts a cost in `atomic-movegen` |
| S5 | **Closure** | audits, docs, status, ledger |

## Risks

| Risk | Mitigation |
| --- | --- |
| Levers of ~1% under the VM's noise, no PMU | an A/A before every keep A/B; 5 repeats; the owner may offer a host with counters |
| Sampled profiles skew without hardware counters | read areas, not lines; cross-check one area's share with an A/B that removes it |
| provari has no symbols | a separate symbol build at the pinned commit outside the repository; the oracle stays untouched |
| Tuning on strong | held-out after strong, never used to choose a lever |
| A faster tree proves a false win | both checkers on every claim; a veto stops the plan |
| Another loop of near-noise levers (audit 8 W2) | the stop rule after plan 1; each lever's estimate pre-registered |

## History

| Date | Session | Result |
| --- | --- | --- |
| 2026-12-08 | opening | opened on question 4 (`PD26`) from `guided`'s closure ([report22a](../guided/report22a.md)); plan 1 next |
| 2026-12-08 | plan 1 | drafted: the cost table with the band split (S2); start-up cost sized as a lever; question 6 ([plan1](plan1.md)) |
| 2026-12-08 | report 1 | S1, S2 done: per-node gap +7.3%, rules +0.061 and guide +0.048 us/node; four levers combine to 0.9385 (half 1.0111), so `solo` continues; callgrind kept as a diagnostic after its tree gate failed; question 7 ([report1](report1.md)) |
| 2026-12-08 | plan 2 | drafted on question 7's default: the guide's weight tables read in place, tree unchanged; probe: copied tables sit on huge pages, 4 KB pages cost +1.7% per node; question 8 ([plan2](plan2.md)) |
| 2026-12-08 | report 2 | weight tables read in place: start-up 12.70 → 5.09 ms, tree and `.pvr` bytes equal, claims 40/40; A/A 0.9942 missed gate 5 (0.004), so not adopted; diagnostic A/B 0.9081, long 1.0188; question 9: the mixed version next ([report2](report2.md)) |
| 2026-12-09 | plan 3 | drafted on question 9 (yes, by the kickoff): tables read in place, copied once after 100 ms, tree unchanged; per-band A/A; estimate ~0.90 of `base`; no question ([plan3](plan3.md)) |
| 2026-12-09 | report 3 | mixed version: start-up −7.21 ms, tree and `.pvr` bytes equal, claims 37/37; A/A passed per band; A/B 0.9666 on 18/20 (all 20 medians 0.9028), long 1.0057 > 1.005 and 2 unstable short cells, so not adopted; question 10: a re-read with repeats by band ([report3](report3.md)) |
| 2026-12-09 | plan 4 | drafted on question 10 (yes, by the kickoff): `base` vs `mixed` re-read, 5 repeats on 7 short cells, 20 on 13; `--cell-repeats`; question 11 yes: long band up to 1.01 ([plan4](plan4.md)) |
| 2026-12-09 | report 4 | re-read: A/A passed; A/B 0.9297 on 18/20 (all 20 medians 0.8975), long 1.0013, missed only on 2 noise-flagged cells; adopted on question 12; rows: strong **0.9791** (20/20), held-out 0.9424, guard 0.9417; question 13: close ([report4](report4.md)) |
| 2026-12-09 | plan 5 | drafted on question 13 (yes, by the kickoff): closure; `tree-v1`, goal score and one-thread re-read on `a7844942…`, audits 9–11; question 14: a re-read at 1.0 or more holds closure ([plan5](plan5.md)) |
| 2026-12-09 | report 5 | **closed**: gates 1–5 passed on `close` (`a7844942…`): one thread **0.9860** (20/20; long 1.1588 = nodes 1.0804 × per node 1.0752), held-out 0.9407, guard 0.9439, `tree-v1` 48/48, goal score 0.2448 (24/24; `18985`'s tail), stress 87/87; question 14 moot; audits [9](../../audits/audit9.md), [10](../../audits/audit10.md), [11](../../audits/audit11.md); question 15: next goal ([report5](report5.md)) |
