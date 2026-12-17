# Initiative: `speed` — cheaper nodes, the same search

**Serves:** the one-thread margin and the goal score, before `proof-db`
([`PD28`](../../decisions.md#pd28--speed-first-ε-into-tune)).
**Opened:** 2026-12-09. **Status:** open; V1 adopted, V2/V4 negative, V5 negative at plan 7 probe, V7 adopted (0.7551/0.9549), V3 integrated by plan 6 (2.11.1; 0.7345/0.9396), V7 refresh negative at plan 8 (long 0.9512 vs bar 0.95; `pgo/` untouched).

## Goal

Lower the single-thread score with `470MI` defaults by making each node
cheaper while the search stays exactly as it is: identical counters and
`.pvr` bytes at `--threads 1`.

## Evidence at opening

From the opening probe ([`measurements/probe/`](measurements/probe/README.md)):

- A profile-guided build read **0.904** of the plain build's time on the 12
  long positions and 0.927 on 6 short ones, counters identical. Not yet
  read on threads, the hand guide, held-out or x86.
- `change_rows` costs 0.140 us/node against provari's 0.093; provari's NEON
  kernel tiles 16 registers, ours 8.
- `atomic-movegen`'s own calls are ~10–15% of the time; our move tests
  in `moves/` are ~20%. `castling_rights_after` alone is 1.9%.
- 23–32% of expansions revisit a position; they hold 20–28% of child
  scoring, 63–90% within 2^14 expansions.
- `combine` is 6.9% self (0.115 us/node, provari 0.092).

Estimate: V1–V5 together 0.83–0.88 of today's time per node if they
compose; the headline ~0.82–0.87 from 0.986. Only V1 is measured.

## Done definition

All rows: cap 10 s, 192 MB, one host and session, band split
(`decompose.py`), A/A before every keep A/B (audit 11 W1).

1. **Same search.** Every adopted lever keeps `tree-v2` 48/48 and `.pvr`
   bytes; every claim accepted by `470MI check` and `provari check`.
2. **Single-thread score.** `goal-v1` strong vs `m1t`, defaults with
   `--threads 1`: below the same session's reading of the program before
   the initiative, coverage `>=` the reference's.
3. **Held-out** no more than 0.15 above strong; **guard** `<= 1.05`.
4. **Goal kept.** The multi-thread score re-read `<= 0.5`, stalls counted.
5. **Closure.** Report, the three audits, status, ledger rows.

**Stop rule.** If V1 and V2 are both not adopted, `speed` closes after
its report.

## Non-goals

Any change of nodes, `child_evals`, mate or proof bytes at one thread
(those belong to `tune` or their own initiative); threads beyond keeping
the goal score; guide weights; checker, `.pvr` or JSONL changes; a ruler,
set or cap change; a fork or path dependency of `atomic-movegen` (asks go
in a `wishlistN.md`, `M7`); x86-specific tuning.

## Items

| # | Item | Content |
| --- | --- | --- |
| V1 | **Profile-guided build** | plan 1: a training tool, a committed profile per CPU family, `make release` and `build_bin.sh` use it; keep rule on wall |
| V2 | **Accumulator tiles** | `change_rows` NEON at 16 registers; `instructions` not available, so wall A/B on the long band |
| V3 | **Upstream ask** | `wishlistN.md`: a castling-rights fast path in the child effect, and any other `atomic-movegen` cost V1's profile names; integrated only by an owner-triggered plan |
| V4 | **Children layout** | `Child` smaller or split so `combine` reads less; tie order must not move |
| V5 | **Child-list cache** | probe first: the position-pure part of `children` cached by full key, sized by the census; a miss must cost less than the memo's did (`PD20`) |
| V6 | **Closure** | audits, docs, status, ledger |
| V7 | **Profile refresh** *(adopted)* | plan 4: retrain the committed profile on the current tree (it was stale; HEAD alone read 0.9075 on the long band), replace its provenance pair, run the V1 gates; the A/B long band reads 0.9060 and the profile is committed |

## Risks

| Risk | Mitigation |
| --- | --- |
| A stale profile after code changes quietly loses the gain | `build.json` records the profile digest and mismatch warnings; a plan touching hot code re-trains |
| A profile from one guide or thread count slows the others | training covers the model guide, the hand guide and default threads; guard and goal score are gates |
| Profiles are per CPU family; owner hosts may be x86 | one profile per family; a family without one builds plain and says so |
| Training on bench cells biases the headline | training cells come from outside every set |
| ~1–3% levers (V2, V4) under the VM's noise | A/A first, band bars, 20 repeats on the long band |
| A "neutral" change moves the tree | `tree-v2` and `.pvr` bytes gate every lever |

## History

| Date | Session | Result |
| --- | --- | --- |
| 2026-12-09 | opening | opened on the owner's yes to the performance review (`PD28`); probe evidence in [`measurements/probe/`](measurements/probe/README.md); plan 1 drafted ([plan1](plan1.md)) |
| 2026-12-09 | report 1 | **V1 adopted**: profile-guided `make release`, same search; vs `close` 0.9112 (long 0.9066); one thread **0.8866** (20/20; long 1.0472 = nodes 1.0804 × per node 0.9722), held-out 0.8400, guard 0.8024, goal score 0.2065 (24/24); gate 4 passed after one resize ([report1](report1.md)) |
| 2026-12-12 | report 2 | **V2 negative**: the probe's `change_rows` gap did not reproduce at the CPU-4 pin (self +0.0078/0.0007 us/node, 0.33%/0.03% of node time; calls 2.8–3.0 per node, 4.3 rows per call), so no candidate and no A/A; the three lines were re-baselined on the new host: one thread **0.8263** (17/20), guard **1.1021**, goal score **0.2377** (15/24); next V4, then V3 ([report2](report2.md)) |
| 2026-12-12 | report 3 | **V4 negative**: the split layout is **1.0050** on the 20-repeat long band (12/12 cells worse; counters, `tree-v2` and `.pvr` bytes identical), while a profile retrained on the unchanged HEAD tree is **0.9075**: the committed profile is stale, and that refresh (V7, proposed) is the gain; no row, guard diagnostic **1.1068** ([report3](report3.md)) |
| 2026-12-13 | report 4 | **V7 adopted**: the stale profile is retrained on HEAD (`52cd23a5…`), the A/B long band is **0.9060** (12/12 cells better; counters, `tree-v2` and `.pvr` bytes identical), `make release` reproduces the measured binary; one thread **0.7551** (17/20; same-session old 0.7828), goal **0.2404** (17/24), guard **0.9549** (3/3, target met), held-out 0.8932; next V3 ([report4](report4.md)) |
| 2026-12-13 | report 5 | **V3 closes with one ask**: `W11` in [`../movegen/wishlist4.md`](../movegen/wishlist4.md); `castling_rights_after` **18.32 Ir/call** at **13.26 calls/node** (**1.16%** of `dfc0`), `child_effect_with_occupancy` **35.48** at **81.20**; a local prototype removes the out-of-line helper and reads **-13.84%** on the two functions; probe build wall gate missed (1.1052), symbol-only profile fallback; no row, pin or profile change; next `proof-db` ([report5](report5.md)) |
| 2026-12-13 | report 6 | **V3 integrated**: `atomic-movegen` **2.11.1** (`W11`) is pinned and adopted; the two crate functions' census instructions fall **-14.01%** (castling inlined, child effect 30.55 Ir/call), the 20-repeat long band is **0.99094** (12/12 cells better; counters, `tree-v2` and `.pvr` bytes identical), the profile is retrained (`72a4722e…`), `make release` reproduces `4a5d7e5b…`; one thread **0.7345** (18/20; same-session old 0.7442), goal **0.2354** (17/24; old 0.2326), guard **0.9396** (3/3), held-out 0.8832; next `proof-db` ([report6](report6.md)) |
| 2026-12-14 | report 7 | **V5 negative at probe**: on host `59e85b8531f6` the three probe cells revisit 28–31% with median 12–14 and max 44–51 scored moves; a 16 B header + 12 B/move cap-32 direct-mapped template slot (400 B) gives 8,192 slots at 4 MB and hits only **51.3 / 48.8 / 58.1%** of re-expansions (bar 60%), so gate 3 misses and the candidate is reverted; host re-baseline diagnostics (baseline `4a5d7e5b…`) read one thread **0.7464** (17/20), guard **0.9395** (3/3), goal **0.2210** (15/24); no row, `pgo/` untouched; next `proof-db` ([report7](report7.md)) |
| 2026-12-16 | report 8 | **V7 refresh negative at gate 5**: profile retrained on HEAD (`805dbb6b…`) differs from committed (`72a4722e…`), 0 warnings; 20-repeat long band **0.95119** (bar 0.95, miss 0.00119), 12/12 cells better, counters and `.pvr` bytes identical; guard 0.928, defaults 0.954, 0 stalls; host re-read 0.7904/1.0262/0.2397; `pgo/` untouched, no row; next openings ([report8](report8.md)) |
