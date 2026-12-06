# Plan 16 — G8: retire the 32 MB memo

**Item:** G8. **Session:** plan/execution. **Status:** planned 2026-12-06,
HEAD `f0d91fc`. **Owner:** readback — one thread **1.09x** provari's time,
19/20 proved, target below 1.0x; this plan should move it about 2%.

**Owner question (Goal).** May a later plan treat the table size as a tree
change and replace the hand guard's "counters and proof bytes identical"
clause with a wall/claims guard? **Recommendation: yes** — the table lever is
worth 2–4% and the guard exists to catch slowdowns, not to freeze the table.
**If nothing:** the table lever waits; this plan still lands the memo change.

## Goal

Retire the learned guide's 32 MB memo, which now costs more than it saves
after the NEON kernels, and return its share to the proofs; keep the table at
128 MB. The tree, numbers and proof bytes stay identical, and `--guide hand`
stays byte-identical, so the initiative's guard holds. Adopt if the four-cell
wall clears the keep rule, book a `goal-v1` row, report the headline.

**Why not the tree lever report 15 recommended.** The four-cell node ratio is
**0.997**; the row 1.0919 over time-per-node 1.07–1.10 leaves the full-set
ratio near **1.00–1.02**. The gap is per-node cycles, not extra nodes. The
32 MB memo reads **0.9785** (off/auto, four cells, identical nodes and mate):
the NEON kernels made the network cheap enough that the memo's cache misses
dominate its saved work. A 1 MB memo keeps 75–88% of the hits in cache.

**Table finding, not this plan.** A 256 MB table cuts `dfc0` from 1.84M to
1.73M nodes and its proof 34→31, but it moves the hand tree on `db6a`
(3.553M→3.490M nodes) and would break the guard's identity clause. It is
reported for the Goal question, not adopted here.

**Expected outcome: positive for the headline, not the milestone.** About
2.15%, row ~1.07. If the four-cell wall is within noise, book no row and
report the mechanism finding.

## Probes (read-only, 2026-12-06, HEAD `f0d91fc`)

| Fact | Value |
| --- | --- |
| Host | aarch64 Apple M1, container `f2b6c2efbcae` (plan15's), 8 online cores (4 Firestorm, 4 Icestorm), cgroup quota 4 CPUs, 8 GiB memory |
| Tools | rustc/cargo 1.100.1, `perf` 7.3.7 Apple PMU (`instructions`, `cycles`, `branches`, `branch-misses`; `perf record` works; no cache events), callgrind 3.27.1, Python 3.14.10; no network |
| Oracle | provari `v0.5.0` `b87d179`; tablebases 146 files; data digests checked; `/tmp/470M1-oracle` → `/workspace/.oracle` |
| Binaries | plan15 NEON candidate `7650e82b…`; plain baseline `adadb86c…` |
| Protocol | `taskset -c 4`, one process, 3 interleaved repeats, 10 s, 192 MB, seed 0, `N = 1`; same host and reference as plan15 |
| Memo A/B, four cells | `18985` 0.9768, `1afa` 0.9784, `core` 0.9784, `db6a` 0.9802; geomean **0.9785**; identical nodes and mate |
| Memo size | 0/1/2/4/8/16/32 MB on four cells: 32 is 1.5–2.5% slower than 0 on all four; 1 MB within 1.6% of 0 per cell; 1 MB hits 75–88% of 32 MB |
| Guard identity | hand `core`/`1eb80b92f92c`/`db6a741c723f`: memo auto, 0 and 1 give equal nodes, `child_evals` and mate |
| Table pressure | `dfc0` 192 (table 128): 4.36 s, 1.84M, mate 34; 384 (table 256): 4.13 s, 1.73M, mate 31; 320 (table 128, proofs 192) stays 1.84M, so the table is the cause; hand `db6a` moves at 384 |
| Cycles | `core`: `step` 12.2% with memo 32 vs 9.0% with memo 0; `follow` 8.6–9.5%; IPC 3.79–3.95 vs provari 4.06–4.13 |

## Decisions (Detail, recorded)

- **Memo.** Auto size becomes **1 MB** when the proof share has the surplus,
  else 0; `--memo` keeps its explicit override and 0 turns it off. The
  four-cell wall chooses 1 vs 0: 1 MB if within 0.005, else 0.
- **Split unchanged.** Table 128, proofs 64 (63 with 1 MB) at 192 MB/10 s; at 60 s
  proofs 90, memo 0. The table stays 128 so the hand guard's identity holds;
  the memo comes out of the proof surplus, never the table.
- **Table sweep.** A temporary build at 128/144/160/176 MB on the four cells
  and the three guard cells is a diagnostic only; reverted before the row.
- **Cells.** Four wall cells (`18985`, `1afa`, `core`, `db6a`) plus `dfc0`;
  the guard set is `core`, `1eb80b92f92c`, `db6a741c723f`.

## Steps

1. **Setup (30 min).** `env.json`; `ORACLE_ROOT=/workspace/.oracle make oracle
   tablebases`; `data/fetch.sh`; baseline `git archive HEAD` and candidate
   from the tree, both `--features bundled-data`; hashes, `N = 1`, seed 0,
   pin CPU 4.
2. **Census (50 min).** The four-cell memo A/B and size sweep; the table
   sweep diagnostic; `perf stat` and `perf record` on `core` and `dfc0`.
   Stop rules: memo off not better → keep 32 MB and book nothing; 1 MB not
   within 0.005 of 0 → use 0.
3. **Implement (50 min).** `memory::auto_mb`/`plan`: the 1 MB auto cap and
   the surplus rule; tests for 192/10, 192/30, 192/60, 64, 16 and the total;
   update the module comment and `--memo` help. No table change, new flag,
   dependency or `unsafe`.
4. **Verify (40 min).** `--memo 1` vs `--memo 32` on five cells at
   `--evals 200000 --seconds 60`, then 10 s: equal counters, `child_evals`,
   mate and `.pvr` sha256. Hand guard: equal counters, `child_evals`, mate and
   `.pvr` to baseline. `make test`, `make test-full`, `make veto`.
5. **Wall (40 min).** Four cells, baseline vs candidate, 3 interleaved
   repeats; `instructions:u`, `cycles:u`, callgrind `Ir` per node; keep rule.
6. **Row (50 min).** If adopted: `goal-v1` strong 20, defaults, 3 interleaved
   repeats; coverage, geomean, proof lengths; held-out 5 after strong; guard
   3; ledger, scoreboard, dashboard.
7. **Report (25 min).** `report16.md`, `measurements/plan16/` (README,
   `env.json`, census, table sweep, wall, instructions, row, guard, held-out),
   initiative History, decisions if the memo default is product-wide.

## Gates (pre-registered, in this order)

1. **Budget invariant.** `table + proofs + memo ≤ memory`; `proofs ≥
   proofs_needed` unless an explicit `--memo` gate; tests at 192/10, 192/30,
   192/60, 64, 16; no user value panics.
2. **Memo tree identity.** `--memo 1` vs `--memo 32`: equal counters,
   `child_evals`, mate and `.pvr` sha256 on five cells at the deterministic
   cap and at 10 s. A mismatch is a veto.
3. **Hand guard identity.** `--guide hand` on the three guard cells: equal
   counters, `child_evals`, mate and `.pvr` sha256 to baseline.
4. **Tests.** `make test`, `make test-full`, `make veto` green; no new
   dependency; no `unsafe`.
5. **Keep rule.** Adopt if the four-cell wall is `<= 0.99` with identical
   counters; within ±1% is a mechanism finding, not a row.
6. **Row.** Only after gate 5: coverage `>= 19/20`, every claim accepted,
   proof length beside the same-session reference mate; held-out coverage
   `>=` the reference's and geomean no more than 0.15 above strong.
7. **Guard and determinism.** `--guide hand` 3 cells: geomean `<= 1.05`,
   counters and `.pvr` identical to baseline; three repeats give identical
   counters.
8. **Docs.** Every figure traces to a measurement file; budgets hold; the
   dashboard headline comes only from this session's row.

## Blind spots

- One aarch64 host; the memo's sign may differ on x86 (plan 11's AVX2 row)
  and on a non-`dotprod` aarch64. `PD19` makes the score per host; 1 MB is
  the portable compromise.
- `perf` counts Firestorm only; callgrind stops before a mate, so its shares
  are diagnostics.
- The table finding is not adopted: it moves the hand tree on `db6a` at
  256 MB. The Goal answer decides whether it gets its own plan.

## Non-goals, risks

No table, search, ordering, proof-format, checker, set, cap, thread,
tablebase or re-pin change; no new dependency. Effort ~4 h.

| Risk | Mitigation |
| --- | --- |
| The 1 MB memo still misses on another host | `--memo` override; 0 if the wall says so |
| The proof share falls below `proofs_needed` | gate 1 tests; explicit `--memo` may cut it only for a bounded gate |
| The four-cell gain is noise | 3 interleaved repeats; gate 5; no row if within ±1% |
| The hand guard moves | the table is unchanged; gate 3 pins it |
