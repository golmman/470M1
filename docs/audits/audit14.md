# Audit 14 — `tune` workflow

**Date:** 2026-12-10. **Type:** workflow. **Scope:** `tune`'s initiative,
plans 1–2, reports 1–2, and owner questions 16–17. **Session:** audit
inside plan 3's closure; implements nothing. At most one process change is
proposed.

## Findings

### W1 — Medium: the pick read only the band it was expected to win

Gate 2's score was the long pairs' node ratio; gate 6 also tests the
short band (`<= 1.05`). The pick chose 16 (long 0.612 at selection, 0.662
at confirmation). Gate 6 then read the short band at **1.1407** and
rejected it. The short *diagnostic* was pooled over 60 cells, mostly
`atomic_solver` fixtures, and read 0.98, which hid the seven bench short
cells (node ratio 1.17–1.19 at 16; 0.90 and 0.84 at 8). The data existed
before the run — report 2 says so — but the score that picked the value
did not use it.

Cost: one extra reading (8), one owner question (17), and an overnight
wait; about 1 h of work and one day of wall time. Had 16 been adopted,
the headline's short band would have regressed by about 14%.

**Proposed process change (the one):** a selection/pick score must read
every band its keep gate can fail on; a pooled diagnostic is not a
substitute. Cost: one column per band in the pick's score, no new run.
It is the pick-side twin of audit 11 W1 (a keep bar must be readable on
the plan's own A/A). **Owner action:** Direction, at the next plan that
picks a value by a score (the `EF_B` 10–12 backlog row).

### W2 — Low: plan 2 did not fit one sitting

It ran 22:50–23:50, then 08:00–08:40 after the owner's answer: two
sittings, split by a Direction question rather than the split rule. Not a
defect — the owner's answer is the sensor — but the effort line said one
sitting. **Owner action:** none; a plan that may need an owner answer
mid-run names two sittings and the wait.

### W3 — Low: "no pinned counters in `cargo test`" was wrong

Plan 2's design assumed no unit test pins the core tree. Two did
(`seed_zero_keeps_the_core_tree_unchanged`, `one_thread_repeats_exactly`)
and were re-pinned; a logging test's cell also changed. The correction
was found and recorded in report 2, at a cost of about 15 minutes.
**Owner action:** none (fixed in report 2); a plan that moves the tree
greps the counter tuples before claiming no pin.

### W4 — Info: the pre-registered rule earned its place

One true positive in 20 arms: `EF_B` passed selection (0.872) and
confirmation (0.811); the other 19 failed both. The confirmation sits
about six standard errors below 1.0, against a false-GO risk of about 1
in 13. The probe cost ~1 h 50 min against the plan's ~4 h.
**Owner action:** none.

### W5 — Info: gate 6 ran twice

Once for 16, once for 8 after question 17. Both used the same A/A and the
same base in one session, and the bars did not move; the multiple-testing
risk is recorded in report 2. **Owner action:** none.

### W6 — Info: questions and rulers

Questions 16 and 17 were both Direction, not Goal; the goal, rulers, sets
and cap did not move. Plan 3's host (`340fc781148c`) differs from plan
2's (`930c8996c999`), but plan 3 times nothing, so `PD19` needs no
re-baseline. **Owner action:** none.

## Checklist

| Question | Answer |
| --- | --- |
| Did plans fit one sitting? | plan 1 yes (~1 h 50); plan 2 no, split by the owner's answer (W2); plan 3 is a closure, one sitting |
| Did gates catch real defects? | yes: gate 6 caught 16's short-band regression (1.1407), which gate 2's long-only score hid (W1). Gate 5's A/A passed (1.0017; long 1.0024, short 1.0009). The probe's rule found the one real lever (W4) |
| What cost the most time? | the second value read and the overnight answer after gate 6 (W1), ~1 h of work and one day of wall time |
| Which rule was ignored or useless? | plan 2's "no pinned counters" was wrong (W3); the pooled short diagnostic was useless and hid the defect (W1). The pre-registered rule and the A/A were useful |
| Were owner questions Goal or Direction? | both Direction (16, 17); no Goal question |
| Did the goal move mid-initiative? | no; no goal, ruler, set or cap change |
| One process change | W1: a pick reads every band its keep gate tests. The alternative (a closure owns a dated documentation session for carried budget findings) was considered and not chosen: D1 needs an owner Direction, and a session choice is not a workflow rule |

## Passes

- **Correctness first.** T1 claimed nothing; T2's 163 row claims and 87
  stress proofs passed both checkers, and plan 3's veto is green.
- **The pre-registered verdicts were used as written.** GO/FLAT/ROUGH,
  the value pick, the keep bars and the row gates were fixed before the
  runs; the one amendment (question 17) is recorded.
- **No silent ruler move.** The host changed for plan 3, which times
  nothing; the scoreboard keeps each score's host.

## Verdict

`tune` spent two sittings plus an overnight answer to adopt one constant,
and the one miss was procedural: the pick's score and the keep gate looked
at different bands. W1 is a one-line rule for the next pick; it would have
saved the second read and the owner's question.
