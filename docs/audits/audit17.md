# Audit 17 — `proofdb` workflow

**Date:** 2026-12-16. **Type:** workflow. **Scope:** `proofdb`'s initiative,
plans 1–7, reports 1–7, owner questions in reports 1–7, and plan 8's
closure. **Session:** audit inside plan 8's closure; implements nothing.
At most one process change is proposed.

## Findings

### W1 — Low: a missed gate with a named fixable cause recommended closure

Report 6's pre-registered warm root-hit gate read 18/20 at both
configurations, not 20/20. The same report named the cause — the fresh-db
one-thread path cost about 2.8 s, leaving two cells unproved — and offered
a Direction question whose recommendation was "continue closure and record
the overhead as a finding". The owner instead ran plan 7, which found the
sink-channel cost in a probe and removed it; the re-read reached 20/20 at
both configurations and cold 20/20 at both in ~25 min. Waiving would have
closed with weaker evidence while a cheap fix was already named.
**Proposed process change (the one):** when a pre-registered gate misses
and the same report names a fixable cause, the recommendation is the fix
plan first; waiving and recording the miss is the alternative. Cost: one
plan line and, only when the cause is already measured, one fix plan.
**Owner action:** Direction, at the next missed gate.

### W2 — Info: the plans fit one sitting

Plans 1–7 each ran in one sitting (~10–55 min; plan 7 ~25 min), including
the probe, fix, B6 re-read and regression. The closure fits one sitting too.
No plan needed a split or an overnight wait.

### W3 — Info: the gates caught the real defects

- Plan 3's recovery matrix found the missing parent-directory sync on a
  first-create commit; the failing test came first, then the fix.
- Plan 4's fair A/B caught a stale-profile artifact (1.049 with 46
  warnings) and separated it from the code result (1.00116 with fresh
  profiles).
- Plan 6's root-hit gate caught the cold `--db` cost that plans 4–5 had
  only checked functionally; plan 7's scratch `drop`/`memory`/`nosync`
  probe isolated it to the per-fact sink mutex + channel send.
- Plan 7's re-read passed cold 20/20 both configs, root-hit 20/20 both and
  held-out 5/5 with both checkers on every proof.

### W4 — Info: rules followed, one tool rule bent

One-off scripts in plans 1, 4, 5 and 7 each stated why no reusable tool fit
(PD22); plan 6 promoted the cold/prefill/warm workload to
`bench/proofdb.py` with stub tests and a README row. The bent part is code
audit C3: `proofdb.py` copied `runs.prove` instead of extending it. The
plan-1 overlap census stayed a read-only scratch hook, as required.

### W5 — Info: questions and rulers

Report 6's question was **Direction** (accept 18/20 or fix cold overhead),
with a recommendation; the next plan fixed it. There was no Goal question,
no goal change row, no ruler/set/cap change, and no ledger row: warm and
cold were reported apart throughout. The same host family (`2dfe37a03b4b`)
served plans 6–7 and closure.

## Checklist

| Question | Answer |
| --- | --- |
| Did plans fit one sitting? | yes: plans 1–7 ~10–55 min each; closure one sitting |
| Did gates catch real defects? | yes: first-create dir sync (plan 3), stale-profile artifact (plan 4), cold `--db` cost (plan 6/7), with the root-hit bar raised to 20/20 by plan 7 |
| What cost the most time? | the cold-store overhead and its re-read (plan 6 miss → plan 7 probe/fix/B6 re-read), ~25 min extra; plan 5's commands/export took ~55 min |
| Which rule was ignored or useless? | none ignored in workflow; PD22's extend-not-copy rule was bent by `bench/proofdb.py` (audit 15 C3). No gate was useless; the scratch cost-split probe earned its place |
| Were owner questions Goal or Direction? | report 6's question was Direction; no Goal question |
| Did the goal move mid-initiative? | no: no goal, ruler, set, cap or default change; no warm factor or ledger row |
| One process change | W1: a missed gate with a named fixable cause recommends the fix plan first, waiver second |

## Passes

- **Correctness first.** Every claimed or exported proof passed both
  checkers; plan 7 rechecked 90/90 evidence `.pvr`s in closure; the veto is
  green; `make test-full` includes the kill/bitflip/truncation tests.
- **Pre-registered gates were used as written.** Plan 6 recorded its 18/20
  miss rather than weakening the bar; plan 7 re-read against the same bar
  and reached 20/20. Plan 7's probe named the cost before changing product
  code.
- **Warm and cold stayed apart.** Separate cold, prefill and warm results,
  no mixed geomean, no warm-vs-cold or warm-vs-provari factor, no row.
- **Closure was cheap.** B7 re-ran the full suite, both checkers on all 90
  evidence proofs, link/budget checks and the three audits without touching
  product code.

## Verdict

`proofdb` delivered the milestone in seven short plans with no correctness
event, no ruler move and no warm-factor claim. Its one process miss was
recommending waiver of a known-fixable missed gate (W1); fixing first cost
one 25-minute plan and produced the 20/20 evidence the milestone wanted.
