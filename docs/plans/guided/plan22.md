# Plan 22 — G8: L4, why our search settles on longer mates

**Item:** G8. **Session:** execution. **Status:** planned 2026-12-07, HEAD
`ed23153`. **Owner readback:** goal below 1.0x provari's time on one thread
with defaults; headline **1.0477x** (20/20), macOS VM; this plan attacks the
four longer-mate cells, sized at **about 1.01x** with that excess removed
(0.9879x if the same cause also carries the two wider cells): it should move
the headline, not cross 1.0.

**Owner answer (Direction, 2026-12-07).** Plan 22 is the longer-mate work
([report21](report21.md)). No new question; the [Decisions](#decisions-detail-recorded)
branch runs on silence.

## Goal

1. Explain in code terms why our first proof is longer than the reference's
   on `61e7`, `889`, `c2bf`, `dfc0` — the four *longer* cells, whose proofs
   part after 2–5 shared attacker moves ([plan21](measurements/plan21/README.md)).
2. Turn that explanation into one lever in the model path, if it names one;
   `--guide hand` stays byte-identical.
3. Measure it: the four cells' lengths and wall, then the strong-20 A/B with
   `bench/ab.py`; adopt only on the pre-registered bar.

**Expected:** a gain of at most **3.6%** (the census's row with the longer
class's excess removed reads 1.0095), likely smaller. A null result is a real
outcome: then the product is the explanation, not a row.

## Probes (read-only, 2026-12-07)

| Fact | Value |
| --- | --- |
| Both sides single-pass | `prove.rs:105` calls `Dfpn::solve` once; `Dfpn::shorten` has no CLI caller and the reference runs provari with `--shorten` **off** (plan8). A length difference is ordering. |
| Divergence | Ours lasts 13/26/35/30 against 8/19/23/28. In `61e7` the reference keeps the check `Qh5+`, we play `Nf7`; in `dfc0` only the promotion piece differs. |
| Policy age | `dfpn/{numbers,expand,mid}.rs` come from provari **`v0.1.0`**, the guide and model from **`v0.5.0`**: the six constants, `combine`'s tie-breaks and `widen`/`share` are the older ones. The pin's own source is absent until `make oracle` clones `b87d179` to `/tmp/470M1-oracle/provari`. |
| Ordering inputs | `combine` breaks an exact tie by the defence history (`Child::score`), then the seed's hash. `Child` has `fresh` and `group`, but its fields and `combine` are `pub(super)`: plan21 left that decision here. |
| Host and tools | aarch64, 4 KB pages, no hardware `perf`; `build_bin.sh`, `bench/*.py`, golden `tree-v1.json`. |

## Where a longer first proof comes from (Detail, ranked)

- **H1 — the policy is older than the guide.** Constants, tie-breaks, the
  group delay or the model's step may differ from `v0.5.0`.
- **H2 — an exact tie.** The deciding numbers are equal and the history term
  picks ours.
- **H3 — a table hit.** A transposed child's known numbers outrank a cheaper
  fresh check.

Levers, in the order the evidence would choose them:

- **A (recommended) align one named behaviour** with the pin, model path
  only, with a provenance line.
- **B a tie-break of our own**: exact ties go to the lower model step.
- **C (formulation change) bound the length first**: a pass capped below our
  previous win, then unbounded. The loop exists and every key carries
  `remaining` (`memory.rs:28`), so the gotcha holds; the risk is a failed pass
  eating the cap.

## Decisions (Detail, recorded)

- **L4 only.** L5 (the 144 MB table under `PD21`'s guard) is plan 23; mixing
  them makes a miss unattributable.
- If the diff is clean and no prototype reproduces the reference's move, the
  plan adopts nothing and plan 23 stays the table retry.
- A fix touching `combine`/`expand` for **both** guides moves the hand tree,
  which gate 6 forbids: stop and say so; `PD21`'s guard is for a table change.

## Steps

1. **Setup (45 min).** `PD19` probe into `env.json`; `make oracle
   tablebases` (this also brings the pinned source); `data/fetch.sh` digests;
   `build_bin.sh base HEAD`; the three gates; `identity.py --expect
   bench/golden/tree-v1.json` (48/48).
2. **Source diff (60 min, H1).** Against `$ORACLE/provari/src/{dfpn*,model.rs}`
   at `b87d179`: the six constants, `widen`/`share`, `combine`'s order and
   tie-breaks, the group delay, `step`/`scale` (which children are `fresh`,
   the model's exponent), the features, the grade path. Write
   `policy-diff.md`: identical, or differs with both `file:line`.
3. **Numbers and prototypes (105 min, H2/H3).** Print a root's children —
   move, number, `fresh`, known, `group`, `score` — through a
   `#[doc(hidden)]` accessor on `Child` (no new public API), for the four
   FENs; classify each divergence. Then try history off, move order, and A's
   named difference: one `runs.py` run per FEN.
4. **Shorter-proof check (20 min, diagnostic).** At the four roots, run the
   existing `shorten` loop behind a temporary local flag: the minimal length
   and its cost. This fixes the ceiling: a shorter proof that costs more to
   find does not help the wall.
5. **The lever (90 min).** The smallest change the evidence names, model path
   only: a `Guide` hook whose default is today's behaviour, so `Hand` and
   `NoGuide` are untouched, or a named alignment with a `Provenance:` line.
   Not here: shortening as a default, `combine` for both guides, grading.
6. **Tree and claims (45 min).** `identity.py --repeat` on model and hand
   `core`; the four proofs through `470MI check` and `provari check`; a
   deliberate tree change writes `bench/golden/tree-v2.json` with
   `identity.py --write`, then `--expect tree-v2.json`.
7. **Wall A/B (45 min).** `ab.py --side base BASE --side lever LEVER
   --cells bench/sets/goal-v1.json:strong --repeats 5`. Gate 6 decides; if adopted, the
   `goal-v1` and `matched-v1` rows, their held-out 5 and the guard, then
   ledger, scoreboard and dashboard (75 min).
8. **Report (30 min).** `report22.md`, `measurements/plan22/`, History and
   status.

## Gates (pre-registered, in this order)

1. **Owner answer.** None asked; silence runs the Decisions branch.
2. **Correctness.** Every written claim passes `470MI check` and `provari
   check`; the reference's passes `provari check` with tablebases. A veto
   kills that reading. No shorter proof comes from a bounded pass that did
   not settle the root.
3. **Tests.** `make test`, `make test-full` and `make veto` green, plus a unit
   test that the hook's default leaves the hand numbers unchanged.
4. **Policy diff complete.** Every behaviour in step 2 has a verdict with
   both `file:line`, or "identical"; "unknown" is a miss.
5. **Explanation.** Per FEN: the first child searched, its number, whether it
   was known, and the class — with the reference's move and length beside it.
   An unexplained divergence is reported, never tuned away.
6. **Keep rule.** Adopt iff lever/base `goal-v1` strong-20 geomean
   **`<= 0.995`**, 20/20 claimed, no unstable cell, hand `core` counters and
   `.pvr` bytes identical, and gate 5 supports it. Miss: no row; report the
   split.
7. **Rows.** Coverage and length beside the same-session reference mate;
   held-out after strong; guard `<= 1.05`. The headline comes only from the
   `goal-v1` row and says "re-read", naming the host.
8. **Docs.** Every figure traces to `measurements/plan22/`; the report states
   the source-reading provenance.

## Blind spots, risks

One VM host without hardware counters; the explanation covers four nodes on
one booked row, not the tree, and divergence follows one line greedily. A
tie-break change may move unflagged cells either way, so the keep rule is a
wall A/B. Not in scope: sets, cap, threads, tablebases, table size, re-pin,
checker, proof format; no new dependency, no `unsafe`.

| Risk | Mitigation |
| --- | --- |
| The pinned sources agree, so H1 dies | gates 4–5 report the negative; plan 23 is L5 |
| An unreproducible table hit picks the first child | gate 5 records it; a lucky win fails gate 6's 5 repeats |
| A shared-code fix moves the hand tree | Decisions: stop and report; do not widen the guard |
| Reading the pin becomes a re-copy | named behaviour only, provenance line, owner commits |
| The VM is too noisy near the bar | same-session A/B, per-cell medians |
