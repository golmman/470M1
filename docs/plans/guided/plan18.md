# Plan 18 — G8: the 144 MB table retry

**Item:** G8. **Session:** plan/execution. **Status:** planned 2026-12-06,
HEAD `1eb60b8` (reworded to `a9b8ee6`, message only; re-read in step 1).
**Owner:** readback — one
thread **1.07x** provari's time, 19/20 proved, target below 1.0x; this plan
should move it about 2%, to ~1.045.

**Owner question (Direction, from report 17a).** May a short plan re-apply
plan17's 144 MB table split and adopt it if five-repeat strong `<= 0.99`,
held-out no worse, every claim accepted and the hand guard `<= 1.05`?
**Recommendation: yes** — the same plan17 binaries now read strong **0.9776**
and guard **1.0105**; the 16 MB is what keeps `db6a` inside the guard.
**If nothing:** the plan is not executed; the lever waits.

## Goal

At 192 MB / 10 s, re-apply the 16 MB split (144/47/1) and adopt it only if
the strong 20 improve against a same-session 128 MB baseline, coverage does
not fall, every claim passes both checkers, the held-out 5 do not regress and
the hand guard holds `PD21`'s wall/claims rule. Then book one `goal-v1` row
and update the headline. A failed gate records the result and stops.

**Expected: positive for the headline, not the milestone.** Report18 read
strong **0.9776** and guard **1.0105** on the same binaries; plan16's 1.0698
times 0.9776 is about **1.045**, a ~2% gain. The milestone stays above 1.0.

**Mechanism.** The tree win is mostly the flat multiply-shift index; 144 MB
is what keeps `db6a` at 3.670M and the hand guard green (a 128 MB flat-index
build reads 1.1283). Size and index are adopted together.

## Probes (read-only, 2026-12-06, HEAD `1eb60b8`)

| Fact | Value |
| --- | --- |
| Host | aarch64 Apple M1, container `f2b6c2efbcae` (plans 15–17, report17a), 8 cores: Firestorm 4–7 capacity 1024 at 2.99 GHz, Icestorm 0–3 capacity 493 at 2.06 GHz; cgroup quota 4 CPUs (`cpu.max` 400000/100000, `nproc` 4); `memory.max` 8 GiB (15 GiB total, 4.2 GiB available); `/tmp` tmpfs 7.7 GiB (3.1 GiB free); workspace 302 GiB free; governor `schedutil` |
| OS/tools | Fedora 44, Linux 7.3.4-401.asahi.fc44.aarch64+16k, glibc 2.43; rustc/cargo 1.100.1, python 3.14.10, perf 7.3.7 (Apple PMU; `instructions:u`/`cycles:u`/`perf record` work; paranoid 2), callgrind 3.27.1, gcc 16.2.1, clang 22.1.8, make, jq, git, taskset; no `hostname` binary |
| Network | github reachable (HTTP 200); `data/fetch.sh` usable; not assumed for a timed run |
| Oracle/data | `/workspace/.oracle` (symlink `/tmp/470M1-oracle`): provari `v0.5.0` `b87d179`, binary `19816d03…7504fec`, 146 3-4-5 tablebases; `data/network.nnue` `3d76258c…5c40b1`, `data/model.json` `51be8f47…31882b` |
| Repo | clean HEAD `1eb60b8` (`a9b8ee6` after the message-only reword; plan17 finish + report17a docs); `target/release/470MI` is stale `adadb86c…97051b49` (plan15's pre-NEON baseline), rebuild both sides |
| Sandbox | root in the container, no cpuset restriction (affinity 0–7), 4-CPU quota; perf per-process; no x86 host; one process at a time, pinned CPU 4 |

## Decisions (Detail, recorded)

- **Split.** For `--memory >= 128`, the table is the largest 16 MB multiple
  at most `min(3/4 memory, memory - proofs_needed)`; proofs take the rest,
  then the memo (1 MB when the proof share has a surplus). Below 128 the
  current power-of-two split stands. Expected: `plan(192,15) = 144/47/1`,
  `plan(192,45) = 144/47/1`, `plan(192,90) = 96/95/1`,
  `plan(128,15) = 96/31/1`, `plan(64,10) = 32/31/1`, `plan(16,1) = 8/7/1`.
- **Baseline.** `git archive HEAD` at `1eb60b8`, both sides
  `--features bundled-data`; the candidate is the tree with the split. The
  plan17 binaries are a sanity anchor only, never the row.
- **Repeats.** A/B gates use **5** interleaved repeats; the booked `goal-v1`
  row uses the initiative's **3**.
- **Cells.** Strong 20 = `goal-v1` strong; held-out 5; guard 3 (`core`,
  `1eb80b92f92c`, `db6a741c723f`).
- **Guard and keep rule.** `PD21` wall/claims, no identity: geomean
  `<= 1.05`, claims accepted. Adopt only if strong A/B `<= 0.99` with
  coverage `>=` baseline and every candidate claim accepted; held-out no
  worse; guard `<= 1.05`. A failure books no row.

## Steps

1. **Setup (30 min).** `env.json`; `ORACLE_ROOT=/workspace/.oracle make
   oracle tablebases`; `data/fetch.sh`; baseline `git archive HEAD` and
   candidate from the tree, both bundled; hashes; `N = 1`, seed 0, CPU 4.
2. **Implement (40 min).** `memory::split` 16 MB rule; update the module
   comment and `split_is_unchanged` (rename it); tests at 192/10, 192/30,
   192/60, 128/10, 64/10, 16/1, 127/10 and the 0, 128/1000 and `usize::MAX`
   budget cases; keep the 144 MB index test. No flag, dependency or `unsafe`.
3. **Verify (40 min).** Budget invariant and plan values; three-repeat
   determinism at 144 MB on `core` and `18985` with logging and a proof; hand
   determinism; `make test`, `make test-full`, `make veto`.
4. **A/B strong (60 min).** Baseline vs candidate, `goal-v1` strong 20,
   5 interleaved repeats; coverage, geomean, counters, claims. Gate 6.
5. **Held-out (30 min).** Same, after strong, 5 repeats; coverage and
   geomean. Gate 7.
6. **Guard (40 min).** `--guide hand`, 3 cells, 5 interleaved repeats;
   wall/claims. Gate 8.
7. **Row (50 min).** If adopted: `goal-v1` strong 20 against provari, 3
   interleaved repeats, defaults and bundled; coverage, geomean, proof
   lengths; every claim accepted. Ledger, scoreboard, dashboard.
8. **Report (25 min).** `report18.md` and
   `measurements/plan18/` (env, build, gate2, determinism, strong,
   held-out, guard, row); report17a's profile files stay in
   `measurements/plan17a/`. Then initiative History, and decisions if the
   table default moves.

## Gates (pre-registered, in this order)

1. **Owner answer.** A Direction **yes**, recorded; otherwise stop before
   code.
2. **Budget invariant.** `table + proofs + memo <= memory`; `proofs >=
   proofs_needed` on the auto path; the plan values above; the budget cases
   and the 144 MB index test pass; no user value panics.
3. **Correctness.** Every candidate claim accepted by `470MI check` and
   `provari check`; every reference proof on the booked row by `provari
   check` with tablebases. A veto kills the row.
4. **Tests.** `make test`, `make test-full`, `make veto` green; no new
   dependency; no `unsafe`.
5. **Determinism.** Three repeats of completed one-thread searches on `core`
   and `18985` at 144 MB give identical `nodes`, `child_evals`, `expansions`,
   mate and seed; logging and proof collection do not move them; the hand
   guard is likewise identical.
6. **Keep rule.** Adopt only if the strong-20 candidate/baseline ratio is
   `<= 0.99` with coverage `>=` baseline over 5 interleaved repeats;
   otherwise book no row, report the mechanism and stop.
7. **Held-out.** Coverage `>=` baseline and geomean no more than 0.15 above
   strong; a miss books no row and reports.
8. **Guard.** `--guide hand` 3/3, geomean `<= 1.05`, claims accepted; no
   identity clause (`PD21`).
9. **Row.** After gates 6–8: coverage `>= 19/20`, every claim accepted,
   proof length beside the same-session reference mate; 3 repeats, defaults,
   bundled.
10. **Docs.** Every figure traces to a measurement file; budgets hold; the
    dashboard headline comes only from this session's row; `PD20`/`PD21` are
    amended if the table default moves.

## Blind spots, risks

One aarch64 host; the table's sign may differ on x86 and non-`dotprod`
aarch64 (`PD19`). The sub-0.2 s cells are noisy; five repeats reduce but
not remove it. The A/B gate is our candidate against our baseline; the
provari row is the headline. The row rebuilds both sides; plan17 binaries
are not used. Held-out is 5 cells and noisy.

No search, ordering, guide, memo, proof, checker, set, cap, thread, tablebase
or re-pin change; no new flag, dependency or `unsafe`. Effort ~4.5 h.

| Risk | Mitigation |
| --- | --- |
| The short-cell loss returns | 5 repeats; same-session baseline; gate 6; no row |
| The 0.9776 reading was a session artifact | 5 interleaved repeats; no row above 0.99 |
| Held-out regresses | measured after strong; gate 7; no row |
| The hand guard moves | `PD21` wall/claims; gate 8 |
| A claim fails | both checkers; veto; no row |
