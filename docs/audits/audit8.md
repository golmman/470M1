# Audit 8 — `guided` workflow

**Date:** 2026-12-08. **Type:** workflow. **Scope:** `guided`'s initiative,
plans 1–22 and 17a, reports 1–22a, `PD13`–`PD23`. **Session:** audit inside
the closure ([report22a](../plans/guided/report22a.md)); implements nothing.
The code and documentation audits of the same tree are
[audit5](audit5.md) and [audit6](audit6.md) (`PD26`). At most one process
change is proposed.

## Findings

### W1 — Medium: the gap was never split the same way twice

Report 12 split time per node on x86; the plan 21 census split nodes on the
macOS VM; report 19 measured the fixed cost. Each split ran once, on its own
host, and the next plan inherited its conclusion. "Per-node work is close
to provari's" stood in the initiative while the booked rows of three hosts
put the long positions at 1.06–1.08 per node
([plan22a](../plans/guided/measurements/plan22a/README.md)); the levers of
plans 16–22 all aimed at nodes or the table. **Proposed process change (the
one):** every single-thread row is read through `bench/decompose.py`, and
the report states the node ratio and time per node of the long positions
beside the score. It extends audit 7 W1's short/long split; cost: one
command per row. **Owner action:** Direction, folded into question 5.

### W2 — Medium: an open-ended item carried most of the initiative

`G8`, "lever beyond the port", had no done definition of its own and no
stop rule until `PD23`. Seventeen of 23 sessions ran under it; six levers
missed their bars (plans 3, 5, 6, 17, 18, 22), three of plans 16–22 at about
the host's noise (`PD23`). **Owner action:** none; `solo` opens with a stop rule after its
first plan (`PD26`).

### W3 — Low: the ruler moved mid-initiative

`PD16` and `PD17` (plan 7) replaced the matched column with best against
best and two scores, and `PD19` re-baselined on three hosts. Each was an
owner decision and announced, but no score of the initiative compares across
its life. **Owner action:** none.

## Checklist

| Question | Answer |
| --- | --- |
| Did plans fit one sitting? | yes; 17a re-read plan 17's binaries after a short-cell loss |
| Did gates catch real defects? | yes: bit-exact parity fixtures and tree identity held every adopted change; keep-rule A/Bs rejected six levers |
| What cost the most time? | plan 22 (~4.5 h), plans 14, 15 and 20 (~3 h each) |
| Which rule was ignored or useless? | the split-when-touched rule (`PD14`) on the guide files (audit5 C1) |
| Were owner questions Goal or Direction? | yes; plan 10's host question was Goal and led to `PD19` |
| Did the goal move mid-initiative? | the ruler did (W3), by owner decision |

## Verdict

`guided` delivered its port and default in nine plans; the later sessions
chased a gap they had not split on one host. The process change
worth making is W1.
