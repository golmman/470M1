# Audit 7 — `parallel` workflow

**Date:** 2026-12-08. **Type:** workflow. **Scope:** `parallel`'s
initiative, plans 1–3, reports 1–3, the dashboard questions and `PD24`.
**Session:** audit inside plan 3's closure; implements nothing. At most one
process change is proposed.

## Findings

### W1 — Medium: a host's fixed start-up cost read as a search change

Plan 3's expected single-thread band (1.00–1.07, "host noise") missed:
1.0828. The move sits entirely in the 7 cells under 0.2 s (0.898 ->
1.034); the 12 cells of 0.5 s or more held (1.144 -> 1.140). In plan 2
the same mechanism in the other direction would have read as -0.65%
"noise". A single geomean over cells from 11 ms to 7 s mixes per-run fixed
cost with search speed, and every re-baseline (`PD19`) moves the fixed
cost. **Proposed process change (the one):** every single-thread score in
a report and a ledger footnote is shown with two band geomeans beside it,
cells under 0.2 s and cells of 0.5 s or more (reference wall), and a
plan's expected band names which band it expects to move. The ruler, the
sets and the headline number do not change. Cost: a few lines in
`run_bench.py`'s summary and a test. **Owner action:** Direction
(question 4).

### W2 — Low: "met" depends on the host's core count

The multi-thread score read 0.387 on 4 cores and 0.245 on 8 against the
same one-thread reference. `PD19` (no fixed host) and `PD24` (all cores)
are both right, but together they make the goal's margin a property of the
machine. Plan 3 handled it as its owner decision required (re-read before
closing). **Owner action:** an input to the next-goal question (option b
in report 3), not a process change.

### W3 — Low: estimates ran long, and the readings ran fast

Plans estimated 3–4 h; reports record ~2.2 h, ~1 h and ~1.7 h. Plan 3's
readings took 34 min against 1.5 h estimated. **Owner action:** none;
elapsed time is now recorded in every report, as audit 4 asked.

## Checklist

| Question | Answer |
| --- | --- |
| Did plans fit one sitting? | yes, all three; plan 3 did not need its `report3a` split |
| Did gates catch real defects? | yes, in plan 1: a per-stage one-thread wall check caught a 0.9% crowding cost at one thread, fixed before the gate; review rounds caught code issues. No correctness gate fired in about 850 checked threaded proofs |
| What cost the most time? | plan 1's code and its three review rounds (~1 h), then one-process-at-a-time readings in every plan (~1 h, ~0.6 h, 0.6 h) |
| Which rule was ignored or useless? | none ignored. The `PD14` "split by the first plan that changes it" rule was not applied to `dfpn/mod.rs`, `numbers.rs` and `config.rs` because the byte unit is unclear (audit 5 C1) |
| Were owner questions Goal or Direction? | yes: question 1 (Goal, all cores) answered; question 2 (Goal, the ruler) unanswered over two plans, recorded at its default as `PD25`; questions 3 (Goal) and 4 (Direction) in report 3 |
| Did the goal move mid-initiative? | no. The goal score's host changed twice (`PD19`, pre-authorised), announced as re-baselines |

## Passes

- **Correctness first.** Every threaded claim passed both checkers; the
  stall gate counted stalls, not medians, and never had to be relaxed.
- **Stop rules were real.** Plan 1's `deep-win` bar, plan 2's revert rule
  and plan 3's closure condition were pre-registered and each was checked
  before the next step.
- **Tools reused.** Plans 2–3 used `stress.py`, `ab.py`, `identity.py`
  and `run_bench.py`; plan 1's one-off stress script became a tool
  (`PD22`).

## Verdict

The cycle worked: three plans, each in one sitting, all gates
pre-registered and passed, owner silence handled by recorded defaults.
The one process change worth making is W1's band split.
