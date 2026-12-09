# Audit 11 — `solo` workflow

**Date:** 2026-12-09. **Type:** workflow. **Scope:** `solo`'s initiative,
plans 1–5, reports 1–5, owner questions 6–15. **Session:** audit inside
plan 5's closure; implements nothing. At most one process change is
proposed.

## Findings

### W1 — Medium: keep bars the plan's own A/A already failed

Four noise bars decided plans 2–4, and none found a defect in the
program:

| Plan | Bar | Same-program reading | Outcome |
| --- | --- | --- | --- |
| 2 | gate 5, A/A \|r − 1\| ≤ 0.004 | 0.0058 | no A/B read, not adopted |
| 3 | gate 4a, A/A start-up ≤ 0.3 ms | 0.53 ms | owner: continue (in session, after the run) |
| 3 | gate 6, "no unstable cell" | the A/A already had 1 (`e026`) | not adopted |
| 4 | gate 6, "no unstable cell" | the A/A already had 1 (`e026`) | failed; owner: adopt (question 12, after the run) |

In three of the four, the A/A of the same shape had failed the clause
before the A/B started, so the A/B could not pass whatever the change
did. Question 11 (before plan 4's run) and question 12 (after it) were
the owner repairing bars the A/A had already shown to be unmeetable.
One lever, a 7 ms start-up cut, took three plans (~3.6 h of the
initiative's ~6 h).
**Proposed process change (the one):** a keep A/B runs only after each of
its clauses has been read on the plan's own A/A of the same shape. A
clause the A/A fails, or meets within its own spread, is resized or
dropped right there and recorded, never waived after the A/B. Cost: one
line per gate in the plan, no new run. It complements report 4's
noise-flag tool fix: the tool fix makes the flag measure noise, and this
rule keeps any bar from being unmeetable before the run. **Owner
action:** Direction, at the next plan that runs a keep A/B.

### W2 — Low: estimates were three times the work again

Plans estimated 4, 4, 4.5, 3.5 and 3 h; reports record ~1.2, ~1.3,
~1.1, ~1.2 h, and plan 5's readings took 24 min against 1.2 h. Audit 7 W3
saw the same. No plan needed its split rule. **Owner action:** none;
elapsed time is recorded, and a long estimate costs nothing in a
one-sitting session.

### W3 — Low: the delivered lever beat its estimate by about two

Report 1 sized the start-up lever at 0.045–0.049 on the score (2.9 ms of
data read). It delivered ~0.10: 1.083 → 0.979, the short positions 1.034
→ 0.777, because the read in place also removed most of the kernel time
(system 9.34 → 3.19 ms, page faults 2,753 → 1,153; report 2) that the
profile could not see in this VM. The stop rule (combined
levers < 1.0, or park) was checked once and said continue (0.9385). It
cost one table and was the right gate. Its estimate was conservative,
which a stop rule can afford. **Owner action:** none.

## Checklist

| Question | Answer |
| --- | --- |
| Did plans fit one sitting? | yes, all five, ~1.1–1.3 h each; no split |
| Did gates catch real defects? | measurement defects, yes: plan 1's tree gate caught callgrind's `--seconds 600` changing the tree (now a gotcha), and its runs found two `profile.py` bugs, fixed with tests before any number. Program defects: none to catch. No veto in any plan; identity gates held on every A/B and on `close` |
| What cost the most time? | re-reading one lever through noise bars (W1): plans 3 and 4 |
| Which rule was ignored or useless? | none ignored. The "no unstable cell" clause was useless as written (W1). Plan 1's stop rule earned its place (W3) |
| Were owner questions Goal or Direction? | yes: 6–13 Direction, 14 and 15 Goal; 6, 7 and 8 were recorded at their defaults, and 8 and 14 became moot |
| Did the goal move mid-initiative? | no; no ruler change, one host throughout |

## Passes

- **Correctness first.** Every claim of plans 1–5 passed both checkers.
  `close`'s 87 threaded stress proofs on all 29 `best-v1` cells were the
  first all-cell run of the copy code.
- **Band split.** Audit 7 W1 and audit 8 W1's split (short/long, node
  ratio and time per node) was printed on every row. It is what showed
  the gain was start-up and the long positions held at 1.14–1.16.
- **One host.** Plans 1–5 ran on one VM, so every ratio in the initiative
  compares directly.

## Verdict

`solo` reached its milestone in five sittings with no correctness event.
Its waste was procedural: keep bars that the plan's own A/A had already
failed. W1's rule would have saved plan 4 and, likely, plan 3's re-read.
