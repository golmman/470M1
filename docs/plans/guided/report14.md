# Report 14 — `G8`: the L1 memo, a pure wall lever

**Plan:** [`plan14.md`](plan14.md) (`G8`, lever L1). **Session:**
execution, 2026-12-03. **Elapsed time:** ~3 h, including the oracle and
tablebase fetch, the sizing, two builds, gate 1, the wall and instruction
readings, the rows and the docs. **Status:** executed on aarch64. The memo is
adopted; one `goal-v1` row is booked. Gate 2's slow suite and veto passed.

## Owner summary

1. **Did it work?** Yes. Remembering each position's network value and last
   scoring step removed about 2% of the wall on four measured positions and
   4% of the instructions per node, and moved no node, number or proof byte.
   On this machine the score is 1.57x provari's time, from 1.58x.
2. **Where are we?** **1.57x** on one thread, 19/20 proved, target below
   1.0x. The previous value on the same aarch64 machine was 1.58x; the 1.07x
   reading was on an x86 machine and is not comparable.
3. **Surprise.** The session ran on aarch64, not the plan's x86 probe host,
   so the headline is re-baselined and the plan's 1.02–1.00 expectation is
   not the reading here. `perf` also has no instruction counter in this
   container; callgrind supplied the instruction check.
4. **Needed from you.** Nothing.
5. **Next.** If nothing, the next plan takes the tree lever: the remaining
   distance is the node ratio, not per-node work.

## Goal and verdict

Goal: memoise the position-pure guide work per expanded position, keep every
number, child, proof byte and the tree identical, and adopt it only if the
four-cell wall clears the keep rule. **Met.** The four-cell wall is
**0.9779**, every counter and `.pvr` is identical, and `Ir` per node falls
on all four cells. The aarch64 row is **1.5716** (19/20), from plan 9's
**1.5785** on the same ruler and from a same-session pre-memo baseline of
**1.5812**. The row moves 0.4–0.6%; the row's tree depth and short cells
carry more noise than the memo's per-node saving. The wall is at the plan's
2–6% low end and the instructions at 3.9%. The milestone is not reached on
either ruler.

## Results

Evidence: [`measurements/plan14/`](measurements/plan14/README.md); host,
binaries and digests in `env.json`.

- **Sizing** (`sizing.json`, `hits.json`). Auto shares at 10/30/60 s and
  unbounded, table/proofs/memo MB: **128/32/32**, **128/48/16**,
  **102/90/0**, **128/32/32**; proofs stay above `proofs_needed` on every
  auto cell (15, 45, 90, 0 MB). The 10 s memo is 2.1M entries. Effective
  expansions per distinct position at 10 s are **1.301 / 1.342 / 1.352 /
  1.503** (`core`, `1afa`, `db6a`, `18985`), above the stop line of 1.2 and
  inside plan 3's 1.30–1.51 census.
- **Gate 1, tree and values** (`gate1.json`). 28 cases, no difference. The
  three cells at a deterministic `--seconds 60 --evals 200000` have equal
  counters, `child_evals`, `mate` and root for `--memo 0` vs `--memo 32` and
  against the baseline. That cap stops before a mate, so a second
  `--evals 100000000` pass carries mate and `.pvr` sha256; those are equal
  too. At 10 s the five cells (the four plus `easy-win`; `deep-win` is
  `db6a`) have equal counters and proof bytes with defaults, `--guide hand`,
  `--guide none`, and `--guide model --grade` on `core`.
- **Tests.** `make test`, `make test-full` and `make veto` passed. New tests
  pin an exact-hash hit, the zero-hash sentinel, a hit equal to a fresh
  value and dot on castling/en-passant/explosion/both sides, and the split
  invariant.
- **Wall** (`memo-wall/`, `wall.json`). Baseline `git archive HEAD` against
  the automatic 32 MB memo, 10 s, three interleaved repeats, time per node:
  `18985` **1.0448**, `1afa` **0.9565**, `core` **0.9696**, `db6a`
  **0.9439**; geomean **0.9779**. Counters and `child_evals` identical on
  every cell; coverage 4/4. One cell reads slower in this pass, inside the
  12.7% reference spread; the keep rule reads the geomean and the
  deterministic instruction counts.
- **Instructions** (`instructions.json`). `perf stat -e instructions:u`
  reports "No supported events found" on this aarch64 container, so
  callgrind's exact `Ir` was used on the same commands: ratios per node
  **0.9662 / 0.9581 / 0.9640 / 0.9552** (`18985`, `1afa`, `db6a`, `core`),
  geomean **0.9609**. All four fall, as the keep rule requires.
- **Row** (`goal-strong/`). Coverage **19/20**; geomean **1.5716** over the
  19 claimed cells; `1051b3d28a27` censored, bound **1.5375**; no unstable
  cell. Factors in cell-id order: 1.8074 / 1.5097 / 1.3406 / 1.3021 / 1.3882
  / 1.5301 / 1.9785 / 1.4320 / 1.9603 / 1.0083 / 1.3319 / 1.3484 / 2.1751 /
  1.8783 / 1.5355 / 1.7377 / 2.0685 / 2.0177 / 1.1613. A same-session
  baseline row (`goal-baseline/`, diagnostic, not booked) reads **1.5812**,
  so the row's memo effect is **0.994**. Lengths against the
  same-session reference mates 28/23, 37/37, 23/23, 18/18, 13/15, 17/17,
  29/25, 17/21, 31/24, 27/35, 11/11, 7/7, 31/31, 37/36, 13/13, 20/19, 24/24,
  34/32, 7/7; `child_evals` 15.66M / 31.42M / 0.10M / 1.84M / 0.39M / 0.87M
  / 11.59M / 3.75M / 22.86M / 30.11M / 0.08M / 0.02M / 31.93M / 47.48M /
  0.78M / 8.03M / 19.76M / 28.08M / 0.002M. Every claim was accepted by
  `470MI check` and `provari check`.
- **Held-out, after strong** (`goal-held-out/`): 5/5, geomean **1.4494**,
  delta **−0.1222** vs strong; every claim accepted.
- **Guard** (`guard/`): `--guide hand` 3/3, geomean **0.9381**; candidate
  counters identical across the three repeats, and counters and `.pvr` bytes
  equal the baseline on the gate cells.

## Scope changes and problems

- **Host (Goal, pre-authorised by `PD19`).** The probe host was x86_64 with
  AVX2; this container is aarch64 with no x86 kernels. The single-thread
  line is therefore re-baselined to the same aarch64 ruler plan 9 used:
  **1.5785 -> 1.5716**. Plan 11's x86 **1.0664** row stays in the ledger,
  not rewritten. This is the one owner-visible surprise.
- **Gate 1 cap (Detail).** `--evals 200000` stops before any mate on these
  cells, so the pre-registered cap pins counters only; a second completing
  cap supplies mate and proof bytes. Both are in `gate1.json`.
- **Instructions (Detail).** `perf` has no hardware event here; callgrind
  `Ir` is the substitute and is exact. It is not a wall measurement.
- **Auto rounding (Detail).** The memo allocates a power of two of 16-byte
  entries; the 30 s surplus of 19 MB becomes 16 MB, leaving the freed proof
  share exact. At 10 s it is exactly 32 MB.
- **Explicit `--memo` (Detail).** The auto path keeps proofs at or above
  `proofs_needed`; an explicit size may cut the proof share below that
  estimate, which is what lets gate 1 run `--memo 32` at 60 s. The three
  shares sum to at most `--memory`.

## Blind spots

- The census ratio is the memo's own effective hit ratio, not a separate
  distinct-position set. Evictions would make it a lower bound; at 2.1M
  entries over 0.18–1.55M expansions the risk is small, and the reading sits
  inside plan 3's range.
- Four cells, one aarch64 host; the x86 path with the memo is unmeasured.
- The 30/60 s plans are arithmetic plus the unit test; only the 10 s plan was
  run.
- Wall is per-node on four cells; the full row's six cells above 1.8 carry
  tree depth, not the memo.

## Missing tests

None. No tree, proof-format, checker, default, set, cap, memory or tablebase
change.

## Open parts and next steps

- **Option 1 (recommended): the tree lever.** With the memo kept, the
  remaining row is the node ratio; report 12 sized the six node-heavy cells
  as the whole of it. Cheapest decisive check: count extra nodes per proof
  move on one cell against provari's tree.
- **Option 2:** re-read the headline on an x86 host with the memo, to test
  the plan's 1.02–1.00 expectation. Cheapest decisive check: the same
  four-cell wall and row on that host.
- **Option 3:** the numbers step. It is second to the tree lever and larger
  than the memo was.

**Follow-up prompt (option 1):** "Execute an execution session in `guided`,
item G8, on the tree lever: find where our node count exceeds provari's per
proof move and size one tree change."
