# Plan 17 — G8: the 144 MB table

**Item:** G8. **Session:** plan/execution. **Status:** planned 2026-12-06, HEAD
`4e87d59`. **Owner:** readback — one thread **1.07x** provari's time, 19/20
proved, target below 1.0x; this plan should move it about 2–4%.

**Owner question (Goal, from report 16).** May the table size be treated as a
tree change, replacing the hand guard's "counters and proof bytes identical"
clause with a wall/claims guard? **Recommendation: yes** — the 144 MB table
cuts `1afa` 22% and the guard exists to catch slowdowns, not to freeze the
tree. **If nothing:** the table lever waits; this plan is not executed.

## Goal

At the canonical 192 MB / 10 s budget, give the table **144 MB** instead of
128, on this host, and adopt it only if the `goal-v1` strong 20 improves
against a same-session 128 MB baseline, coverage does not fall, every claim
passes both checkers, and the held-out 5 do not regress. Re-baseline the hand
guard as a wall/claims row (only on a yes) and book one `goal-v1` row. This is
plan16's host, so its 1.0698 row is the comparison and no re-baseline is
needed.

**Expected outcome: positive for the headline, not the milestone.** Plan16's
forced-table diagnostic cut `1afa` model nodes 2.396M -> 1.884M and wall 5.37
-> 4.18 s at 144 MB; hand `db6a` moved 3.553M -> 3.670M, so identity cannot
hold. A 2–4% strong-20 gain moves the headline from 1.0698 to ~1.03–1.05.

## Probes (read-only, 2026-12-06, HEAD `4e87d59`)

| Fact | Value |
| --- | --- |
| Host | aarch64 Apple M1, container `f2b6c2efbcae` (same as plan16), 8 online cores: Firestorm 4–7 capacity 1024 at 2.99 GHz, Icestorm 0–3 capacity 493 at 2.06 GHz; cgroup quota 4 CPUs (`cpu.max` 400000/100000, `nproc` 4); `memory.max` 8 GiB (15 GiB total); `/tmp` tmpfs 7.7 GiB (5.1 GiB free); workspace 302 GiB free |
| OS/tools | Fedora 44 container, Linux 7.3.4-401.asahi.fc44.aarch64+16k, glibc 2.43, governor `schedutil`, load 0.67; rustc/cargo 1.100.1, python 3.14.10, perf 7.3.7 (Apple PMU; `instructions:u`/`cycles:u`/`perf record` work; paranoid 2), valgrind/callgrind 3.27.1, gcc/clang, make, jq, taskset, git; no `hostname` binary |
| Network | github reachable (HTTP 200); `data/fetch.sh` usable; not assumed for a timed run |
| Oracle/data | `/workspace/.oracle` (symlink `/tmp/470M1-oracle`): provari `v0.5.0` `b87d179`, binary `19816d03…7504fec`, 146 3-4-5 tablebases; `data/network.nnue` `3d76258c…5c40b1`, `data/model.json` `51be8f47…31882b` |
| Repo | clean HEAD `4e87d59` (plan16 tree); `target/release/470MI` is stale `adadb86c…97051b49` (plan15's pre-NEON portable baseline), rebuild both sides |
| Sandbox | root in the container, no cpuset restriction, 4-CPU quota; perf per-process; no x86 host; one process at a time, pinned CPU 4 |

## Decisions (Detail, recorded)

- **Auto split.** For `--memory >= 128`, the table is the largest 16 MB
  multiple at most `min(3/4 memory, memory - proofs_needed)`; the proofs take
  the rest, and the memo stays auto (1 MB when the proofs have a surplus).
  At 192/10 this is **144 / 47 / 1**; 192/30 is the same; 192/60 is
  **96 / 95 / 1**; below 128 the current power-of-two split stands
  (64/10 -> 32/31/1, 16/1 -> 8/7/1). No new flag.
- **Sizing.** A temporary forced-table build at 128/144/160/176 MB on four
  cells with `--memo 0` is a diagnostic only, never booked. The row uses the
  product default (`bundled-data`, memo auto) on the candidate and a
  `git archive HEAD` baseline at 128.
- **Guard.** On a yes, `--guide hand` 3 cells against a same-session 128
  baseline: wall `<= 1.05`, claims accepted; **no identity clause**. The yes
  is recorded as a dated decision and amends the initiative's gate 6 for the
  table row. On a no, stop before implementation.
- **Cells.** Four wall cells `18985b7b1ff9`, `1afa6ba696a7`, `db6a741c723f`,
  `core`; guard `core`, `1eb80b92f92c`, `db6a741c723f`.

## Steps

1. **Setup (30 min).** `env.json`; `make oracle tablebases`; `data/fetch.sh`;
   baseline `git archive HEAD` and candidate from the tree, both
   `--features bundled-data`; hashes; `N = 1`, seed 0, pin CPU 4.
2. **Probe (40 min).** Confirm the host; four-cell forced-table diagnostic;
   stop if 144 is not at least as fast as 128 on the four cells.
3. **Implement (60 min).** `memory::split`/`plan` rule and tests at 192/10,
   192/30, 192/60, 128/10, 64/10, 16/1; module comment; no flag, dependency
   or `unsafe`.
4. **Verify (40 min).** Budget invariant; `plan` values; three-repeat
   determinism; `make test`, `make test-full`, `make veto`.
5. **Row (70 min).** Same-session 128 baseline vs candidate, `goal-v1` strong
   20, 3 interleaved repeats; coverage, geomean, lengths; held-out 5 after
   strong; guard 3 with wall/claims; ledger, scoreboard, dashboard.
6. **Report (25 min).** `report17.md`, `measurements/plan17/` (env, table
   sweep, wall, row, held-out, guard), initiative History, decisions if the
   table default is product-wide.

## Gates (pre-registered, in this order)

1. **Owner answer.** A Goal **yes**, recorded as a dated decision; otherwise
   stop before code.
2. **Budget invariant.** `table + proofs + memo <= memory`; `proofs >=
   proofs_needed`; tests at 192/10, 192/30, 192/60, 128/10, 64/10, 16/1; no
   user value panics.
3. **Table size.** `plan(192, 15, None) = 144/47/1`; `plan(192, 90, None) =
   96/95/1`; `plan(64, 10, None) = 32/31/1`; a 144 MB table allocates without
   panic and uses the multiply-shift index (`turn = 0`).
4. **Correctness.** Every candidate claim accepted by `470MI check` and
   `provari check`; every reference proof by `provari check` with
   tablebases. A veto kills the row.
5. **Determinism.** Three repeats of a completed 1-thread search give
   identical counters; logging and proof collection do not move it.
6. **Keep rule.** Adopt only if the same-session strong-20 candidate/baseline
   ratio is `<= 0.99` with coverage `>=` baseline; otherwise book no row and
   report the mechanism.
7. **Row.** Coverage `>= 19/20`, every claim accepted, proof length beside
   the same-session reference mate; held-out coverage `>=` the reference's
   and geomean no more than 0.15 above strong.
8. **Guard and docs.** `--guide hand` 3/3, geomean `<= 1.05`, claims
   accepted; every figure traces to a measurement file; budgets hold.

## Blind spots

- One aarch64 host; the table's sign may differ on x86 and on a non-`dotprod`
  aarch64 (`PD19`). The 16 MB rule is a Detail guess; the 192/10 case is the
  only one with a measured target.
- The forced-table builds are diagnostics, not the product path; the filter
  and index change with a non-power-of-two table, so the row must be the
  product build.
- The 144 MB table leaves 47 MB of proofs at 10 s, above `proofs_needed`
  15 MB; a longer search may need more, which the 60 s tests pin.

## Non-goals, risks

No search algorithm, ordering, guide, memo, proof, checker, set, cap, thread,
tablebase or re-pin change; no new flag, dependency or `unsafe`. Effort ~4.5 h.

| Risk | Mitigation |
| --- | --- |
| The strong-20 gain is noise or negative | same-session baseline; gate 6; no row |
| Held-out regresses | measured after strong; gate 7; no row |
| The hand guard moves | the owner's yes replaces identity with wall/claims; gate 8 |
| The 144 MB table hurts a cell | four-cell diagnostic; coverage gate; report the cell |
| A non-power-of-two index is slow or collides | gate 3; compare counters; the row is the product build |
