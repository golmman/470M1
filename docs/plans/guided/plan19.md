# Plan 19 — G8: re-baseline on the macOS VM, the stall test, the node census

**Item:** G8. **Session:** execution. **Status:** planned 2026-12-07, HEAD
`dd9d602`. **Owner readback:** goal below 1.0x provari's time on one thread
with defaults; headline **1.07x** (19/20) on the M1 host; this plan moves no
lever: it re-reads the headline on this host and picks the next lever.

**Owner question (Direction).** Should the plan spend its lever time on
diagnosis, the stall test and the node census, rather than a direct lever
attempt? **Recommendation: yes.** On this host's 4 KB pages the stall test
discriminates cheaply, and the node count (L4) is the larger untried lever.
**If nothing:** executed as written; it changes no product code, and the
re-baseline is pre-authorised (`PD19`).

## Goal

1. Re-read the single-thread line, held-out, the guard and gate 3
   (`matched-v1`) on this host, and book them as re-baseline rows.
2. Find out whether the 144 MB short-search stall exists on this host.
3. Size L4: split the node excess on the heavy cells into longer proofs and
   wider trees.

**Expected:** no gain. The headline moves to a new per-host value, roughly
1.0–1.15 on a different Apple core. The report names the next lever with an
estimated gain.

## Probes (read-only, 2026-12-07)

| Fact | Value |
| --- | --- |
| Host | macOS host, Apple Virtualization VM (podman machine), container `d71de0c90b21`; Fedora 44 container, kernel 7.2.7-200.fc44.aarch64, **4 KB pages**; Apple CPU, `asimddp`, `i8mm`, `bf16`, `sme2` (M4-class, unconfirmed); 6 vCPUs, all capacity 1024, no `cpufreq`; cgroup quota 4 (`nproc` 4), `memory.max` 8 GiB of 15.9 GiB |
| Pages | THP `madvise`, defrag `madvise`, `hpage_pmd_size` 2 MB. The M1 host ran a 16 KB kernel, where a huge page is 32 MB; `table::large` aligns its advice to a fixed 2 MB |
| Tools | rustc/cargo 1.100.0 (M1: 1.100.1), python 3.14.10, gcc 16.2.1, jq, taskset, valgrind; `perf` has **no hardware events** (`instructions:u` unsupported), but software events (`page-faults`, `task-clock`) work |
| Oracle | missing: no `/workspace/.oracle` and no `/tmp/470M1-oracle`; github reachable; `/tmp` tmpfs 7.8 GiB, `/` 44 GiB free |
| Repo | clean HEAD `dd9d602`; product source equals plan16's (later commits add tests only); `target/release/470MI` is stale (`081adb77…`), so rebuild |

## Decisions (Detail, recorded)

- **Oracle.** `ORACLE_ROOT=/workspace/.oracle make oracle tablebases`, with
  `/tmp/470M1-oracle` a symlink to it, as on the M1 host.
- **Binaries.** `base` = `git archive HEAD` + `data/`, `--features
  bundled-data`. `c144` = `base` with only `dfpn/memory.rs` carrying
  plan18's 16 MB split rule (plan18 Decisions: 192/10 -> 144/47/1). `c144`
  is diagnostic, never shipped.
- **Pinning.** Every run uses `taskset -c 1`, one process at a time. macOS
  places the vCPU on a fast or slow core and the guest cannot see which,
  which is why gate 3 exists.
- **Instruments.** Wall is the metric. Per run, also record the binary's
  `ms`, and the child's `ru_minflt`, `ru_utime` and `ru_stime` from
  `getrusage(RUSAGE_CHILDREN)` deltas. callgrind stands in for
  `instructions:u` if a per-node question comes up.
- **Node ratio.** As report 12's `measurements/plan12/sizing.py`.

## Steps

1. **Setup (45 min).** `env.json` with the `PD19` probe plus page size, THP,
   VM and tool versions; oracle and tablebases; `data/fetch.sh` digests;
   build `base` and `c144`; hashes.
2. **Tests (30 min).** `make test`, `make test-full`, `make veto` on HEAD;
   this is the first run on a 4 KB-page aarch64 kernel.
3. **Determinism (15 min).** Three repeats each of model `core` and `18985`
   and hand `core`; counters and `.pvr` across repeats, and against plan 16.
4. **A/A (20 min).** `run_bench.py --mode row --side cand --baseline-bin
   base --bin base`, `goal-v1` strong 20, 5 interleaved repeats.
5. **Rows (75 min).** `goal-v1` strong 20 against provari `m1t`, 3
   repeats, defaults, bundled, `--claim`; then held-out 5; then the guard
   (3 cells, `--guide hand`); then `matched-v1` strong. Ledger, scoreboard
   and dashboard as a re-baseline, "M1 -> macOS VM".
6. **Stall test (40 min).** `base` vs `c144`, interleaved, 10 repeats, on
   the 7 strong cells under 0.2 s (`4445`, `4610`, `ae87`, `1eb8`, `9a85`,
   `c580`, `e026`), with the instruments above.
7. **Node census (40 min).** No new runs: from step 5's rows, take each
   strong cell with factor `>= 1.15`. Per cell record the node ratio, our
   length against provari's mate, nodes per proof move, and the first
   attacker move of each `.pvr` (`470MI line`).
8. **Report (30 min).** `report19.md`, `measurements/plan19/`, initiative
   History and status.

## Gates (pre-registered, in this order)

1. **Owner answer.** Direction recorded; silence means yes.
2. **Correctness.** Every claim on a booked row is accepted by `470MI check`
   and `provari check`; every reference proof passes `provari check` with
   tablebases. A veto kills that row.
3. **Tests.** Step 2 green. A failure stops the plan before any row; a
   platform failure is a finding to fix first.
4. **Determinism.** The repeats are identical, and every cell completed in
   step 5 has the `nodes`, `child_evals` and mate that plan 16's
   `goal-strong` recorded. A mismatch stops the rows: same source with a
   different tree is a determinism defect, never a re-baseline.
5. **Host resolution.** Let `r` be the A/A geomean. The host resolves a 1%
   keep rule iff `|r - 1| <= 0.004` with at most 5 unstable cells. Otherwise
   the report says this host cannot gate a 1% lever, and no keep-rule A/B
   runs here. The rows still book under the existing unstable rule.
6. **Rows.** Booked as measured, with coverage and proof length beside the
   same-session reference mate; held-out after strong; guard `<= 1.05` or
   reported as a breach. Gate 3's value is recorded, not gated.
7. **Stall reading.** A stall means at least 2 of 10 `c144` runs on one
   cell exceed `base`'s maximum by `>= 20 ms`, or `4445`'s median ratio is
   `>= 1.10`.
   - **No stall:** the stall is host-specific. The report names the 32 MB
     huge-page coverage of a 144 MB table on 16 KB kernels as the leading
     hypothesis, with the fix sizing the advice from `hpage_pmd_size`.
   - **Stall:** correlate the stall runs with `ru_minflt` and `ru_stime`.
     Fault-linked points to huge-page fallback; otherwise it is unexplained,
     and a `perf record -e cpu-clock` profile is the next plan's step.
   - **Both cases:** report `base`'s system-time share on the 7 cells. At
     `>= 10%` of wall, table set-up is a lever: zero-on-demand pages, with
     the estimated gain.
8. **Census reading.** A cell is *longer* if our length exceeds provari's
   mate, *wider* if the lengths are equal, and *other line* if the first
   moves differ (a tag, not a class). Whichever of longer and wider carries
   more of the log node excess names the next L4 plan (why our search
   settles on longer mates, or why it is wider at equal length). The report
   gives the factor with that class's excess removed, as report 12 (c) did.
9. **Docs.** Every figure traces to a measurement file. The dashboard
   headline comes only from step 5's row and says "re-baselined".

## Blind spots, risks

One host, and a VM. The guest cannot see or choose fast against slow
cores, so gate 5 decides what this host can resolve. No hardware counters.
A no-stall reading cannot confirm the 16 KB-kernel hypothesis, because no
16 KB host is present. The census reads outcomes (length, nodes, first
move), not the search's internals. `best-v1`, x86 and non-`dotprod`
aarch64 are not read. No product source change; no flag, dependency,
`unsafe`, set, cap, thread, tablebase or re-pin change. Effort ~5 h.

| Risk | Mitigation |
| --- | --- |
| The VM is too noisy for the row | existing unstable rule; A/A first; noise stated beside the row |
| A platform-dependent tree | gate 4 stops before any row |
| The oracle build or tablebase fetch fails | report and stop; no row without the pinned oracle |
| The census is read as a lever | it sizes; the lever is plan 20's, with its own row |
