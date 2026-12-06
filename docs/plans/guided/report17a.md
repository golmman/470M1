# Report 17a — `G8`: the 144 MB short-search cost

**Plan:** none — owner-directed execution follow-up of [report17](report17.md)
next step 1. Numbered `17a`, not `18`, because it has no plan of its own: a
plan-less session takes a letter on the plan it follows, so `planN` and
`reportN` stay paired. **Session:** execution, 2026-12-06. **Elapsed time:**
~1 h, including the two diagnostic builds, the short profile, the five-repeat
strong/guard reruns and the index isolation. **Status:** profile complete;
no product change, no row. **Decision: a 144 MB table retry is worth a short
plan.**

## Owner summary

1. **Did it work?** Yes. The 16–30 ms loss is not reproducible: the same two
   plan17 binaries now read strong **0.978** and guard **1.010**, so the table
   gates pass.
2. **Where are we?** **1.07x** provari's time on one thread, 19/20 proved,
   target below 1.0x — unchanged, because no row was booked.
3. **Surprise.** The short-cell loss was a session artifact, not allocation,
   first touch, huge pages or the index. The tree win is mostly the flat
   index: a 128 MB flat-index build matches the strong gain but wrecks the
   hand guard on `db6a`; 144 MB is what keeps that guard green.
4. **Needed from you.** One Direction question: may a short plan re-run
   plan17's table row with this protocol and adopt 144 MB if the gates hold?
   **Recommendation: yes.** If nothing, plan18 is written next session.
5. **Next.** A short `G8` table plan: 144 MB, five repeats, strong, held-out,
   claims, guard and the provari row.

## Goal and verdict

Goal: explain the 16–30 ms that plan17's 144 MB candidate lost on sub-0.2 s
cells, split by allocation, first touch, huge pages and index; then decide
whether a table retry deserves a plan. **Met.** None of the four mechanisms
carries the loss in a fresh session, and the same binary passes both
retry gates. Evidence:
[`measurements/plan17a/`](measurements/plan17a/README.md); host, hashes and
method in `env.json`.

## Results

- **Short cells** (`short_ab.json`). 15 interleaved repeats, five strong
  cells below 0.2 s: medians base/candidate are equal on four (`1eb` 29/29,
  `9a` 23/23, `ae` 12/12, `c580` 134/135 ms) and `4445` reads 76/84 ms. The
  plan17 `4445` reading was 89.7/116.5 ms.
- **Allocation** (`short_ab.json`). `--evals 1`, 20 repeats, `4445`: 10.0 /
  10.0 ms. The extra 16 MB does not add a measurable allocation cost.
- **First touch and huge pages** (`thp.json`). Six independent runs each:
  the table+proofs VMA holds 131072 kB of huge pages (128 MB) in both
  binaries; the 144 MB table's 16 MB remainder and the baseline's 16 MB
  larger proof share are both base pages. No candidate deficit.
- **Page faults and instructions** (`perf.json`). `4445`, five runs:
  **9899 / 9901** minor faults and **776.75M / 776.75M** instructions;
  median cycles **221.1M / 211.9M**. The candidate does not do more work.
- **Strong rerun** (`strong_5.json`). The exact plan17 binaries, 5 repeats:
  **0.9776**, 16 claimed, 3 unstable, 1 censored. Plan17 read 1.0049.
- **Guard rerun** (`guard_5.json`). `--guide hand`, 5 repeats: **1.0105**
  (`core` 0.990, `1eb` 1.009, `db6a` 1.033). Plan17 read 1.0654.
- **Index isolation** (`index_probe.json`, `strong_index_3.json`,
  `guard_index_5.json`). Forcing the flat multiply-shift index at 128 MB
  reproduces the node cuts (`1afa` 1.884M, `c2bf` 3.116M against 3.467M) and
  strong **0.9753**, but the hand guard reads **1.1283** because `db6a` goes
  from 3.553M to 5.007M nodes. At 144 MB the flat index keeps `db6a` at
  3.670M and the guard at 1.033. The table's 16 MB is therefore what buys the
  hand tree back; the size and index are one lever, not two.

## Scope changes and problems

- **No product change (Detail).** This session profiled and re-measured; the
  split is still 128 MB. The plan17 binaries were reused because their
  hashes match plan17's `env.json`; the only new builds are env-only
  diagnostics in `/tmp`, never a product path.
- **The plan17 gate failure is overturned by re-measurement (Detail).** The
  original short cells had identical counters but +16–30 ms wall; the fresh
  session has no such gap. The original row recorded no frequency or cycles
  per run, so its cause cannot be confirmed. The hazard is a one-session
  wall reading on cells at the instrument's edge, not the table.
- **Index versus size (Detail).** The 144 MB table is not a pure capacity
  change: not being a power of two changes the index. The experiment shows
  the index drives most of the tree move and the 16 MB is needed for the
  guard's `db6a`. The retry plan should say so, not attribute the win to
  capacity.

## Blind spots

- One aarch64 host; five repeats; the sub-0.2 s cells remain noisy.
- The rerun uses the plan17 binaries, not a rebuild from current HEAD; their
  source diff is only `split` and tests.
- No provari row and no held-out run: those are the retry plan's gates.
- The index build is an env override in a diagnostic binary, not a product
  candidate.

## Missing tests

None. No product code changed. The retry plan still needs the held-out set,
both checkers on every claim and the provari row.

## Next steps

1. Write `plan18`: re-apply the 16 MB split, 5 interleaved repeats, strong
   `<= 0.99`, held-out no worse, every claim accepted, guard `<= 1.05`, then
   one `goal-v1` row and the headline update.
2. Keep the index/size note in the plan: the tree change is the flat index,
   and 144 MB is what keeps `db6a` inside the hand guard.
3. If the row fails again, record the five-repeat result and stop; do not
   chase a third reading of the same lever.
