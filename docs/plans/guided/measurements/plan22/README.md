# `guided` plan22 evidence — `G8`, L4, why our first proof is longer

One session, 2026-12-07, container `b949c5df244a`: an aarch64 Apple
Virtualization VM of plans 19–21's class (4 KB pages, cgroup quota 4,
`N = 1`, cap 10 s, 192 MB, seed 0, one process on CPU 1). Base `git archive
HEAD` (4f828e0) with `bundled-data`, sha256 `0a0969a7…d2318d`, plan 21's
binary; the lever is the same tree with the model-path order hook, sha256
`0ed2debd…21cbbbe`. Host and tools: [`env.json`](env.json); builds:
[`build.json`](build.json).

**Verdict: the explanation holds; the lever misses.** The policy is identical
to the pin, the two searches are identical up to an exact tie, and the first
proof's length is an ordering artifact. Aligning the tie-break with the
reference's move order reads **1.0907** on the strong-20 (bar `<= 0.995`), so
it was reverted and no row is booked.

## 1. Source diff against the pin (`b87d179`)

Every behaviour on the model path has a verdict; `$ORACLE` is
`/tmp/470M1-oracle/provari`.

| Behaviour | Ours | Pin | Verdict |
| --- | --- | --- | --- |
| Constants `THREAT` 4, `QUIET` 9, `HANGING` 15, `WEAK_THREAT` 8, `EVASIONS` 8, `UNLIKELY` 2, `EF_A` 10, `EF_B` 5, `MAGNITUDE` 0.25, `DECISIVE` 5·208, `FITTED_QUIET` 16 | `dfpn/numbers.rs:10-44` | `dfpn/atomic.rs:61-95` | identical |
| `widen`, `share`, `capped` (ε = 8 = `Atomic::EPSILON`) | `dfpn/numbers.rs:290-311` | `dfpn.rs:1949-1970` | identical |
| `combine` order and tie-breaks | `dfpn/numbers.rs:194-288` | `dfpn.rs:1823-1945` | differs: ours has a seed tie-break after history, inert at seed 0; the pin's `seen`/`crowd` hooks are single-thread-inert |
| Group delay (`group = attacking`) | `dfpn/expand.rs:26` | `dfpn/atomic.rs:463-468` | identical (no tablebases) |
| `scale` (EF-PN and the model branch) | `dfpn/numbers.rs:124-192` | `dfpn/atomic.rs:1822-1857` | identical |
| `step` (band and prior-centred model) | `dfpn/guide.rs:35-102`, `dfpn/model_guide.rs:223-250` | `dfpn/atomic.rs:573-640` | identical |
| `features` (15) | `dfpn/model_guide.rs:137-220` | `dfpn/atomic.rs:666-740` | identical |
| `grade` path (`GRADED` 3, `UNGRADED` 3) | `dfpn/model_guide/grade.rs:23-70` | `dfpn/atomic.rs:790-853` | identical; off (`model.json` `"grade": false`) |
| Proof recording (`recomputed`, `keep_attacker`, `drop_mates`) | `dfpn/mates.rs:15-120`, `dfpn/record.rs:29-180` | `dfpn/atomic.rs:1250-1560`, `dfpn.rs:1427-1475` | differs only in the pin's `drop_short`/`short_proof`, inert until the proofs fill (2% here) |
| Child order, the tie-break's last term | `atomic-movegen` 2.11.0 order | `board.rs:435-506`, `855-875` (`pseudo_legal`, `pawn_moves`, `pawn_moves_to`) | **differs**; see §3 |
| Simulation's defence order | `dfpn/simulate.rs:105-190` | `dfpn/atomic.rs:1118-1210` | follows the same move order; see §4 |

So H1 (an older policy) dies on the model path: the constants, `combine`'s
order, `widen`/`share`, `scale`, `step`, the features and the grade path all
match. The one policy difference, the seed tie-break, cannot fire at seed 0.

## 2. The divergence FENs: starting numbers are identical

The four divergence positions of plan 21's `divergence.py`, each run fresh as
a root on both sides (`DUMP_ROOT` probe; the reference is a locally built copy
of the pin's source, never committed). [`divergence-roots.json`](divergence-roots.json):

| Cell | Step | Children's numbers | First child (number, fresh) | Reference's move there |
| --- | --- | --- | --- | --- |
| `61e7a0c5244b` | equal | equal, 10 | `d1h5` both (3, fresh) | `Qh5+` (8) |
| `889610a7f3d7` | equal | equal, 12 | `d1d5` both (1, fresh) | `c3` (19) |
| `c2bf494a61e0` | equal | equal, 9 | `d1h5` both (5, fresh) | `c3` (23) |
| `dfc0cc9f9cf8` | equal | equal, 16 | `d4b4` both (58, fresh, tied) | `dxc8=B` (28) |

Every child's proof number, disproof number, `fresh` bit and group bit is
equal move for move. The starting numbers are not the cause: the divergence
lives in the table state the root search builds before it reaches those
positions.

## 3. The first search divergence is an exact tie

`DUMP_TREE` on the four cell roots, base against the reference copy, line by
line. Each search is identical up to the line below; there the same position
has the same numbers and the same second-best deciding number, and the two
searches pick different children. [`first-divergence.json`](first-divergence.json):

| Cell | Line | Depth | Ours | Reference | Deciding / second | Class |
| --- | ---: | ---: | --- | --- | --- | --- |
| `61e7` | 14 | 2 | `a2a4` | `b2b3` | 74 / 74 | exact tie, attacker's plain group |
| `889` | 22 | 2 | `a2a4` | `b2b3` | 88 / 88 | exact tie, attacker's plain group |
| `c2bf` | 20 | 0 | `a2a4` | `b2b3` | 54 / 54 | exact tie, attacker's plain group |
| `dfc0` | 54 | 5 | `c6d5` | `e6d5` | 13 / 13 (disproof) | exact tie, defender's capture group |

The history scores are 0 for the tied children (they are first visited), so
H2's history term is not the cause: the tie falls to the child's index, i.e.
`pos.pseudo_legal()`'s order. `atomic-movegen` emits pawn moves per pawn
(single, promotions, double, captures, en passant); the pin emits en passant,
west captures, east captures, singles, doubles, then the pieces. H3 (a table
hit) is not the first cause either: the first difference is a tie, not a
known child.

## 4. With the tie-break aligned, the next difference is a simulation

The lever is a `Guide::order` hook, default no-op, implemented only by
`ModelGuide` with the pin's generation order (`model_guide/order.rs`). With it
the two searches agree for **6,224 `combine` steps** at the `889` root. The next
difference is a *proof*: our search proves the child after `c7d6`
(`f6d9b9508c090487`) by a Kawano replay (`simulate`, length 2, limit 97) and
keeps it, while the reference expands the same position and keeps a mate in
one (length 1, limit 99). `simulate`'s replay walks the defence list in the
rules layer's move order and spends a fixed 16-position budget, so the order
changes which positions it proves and how long the proof is. That is the
second and last named difference; the recording policy itself matches.

## 5. The lever's measurement

`ab.py`, base vs lever, `goal-v1` strong-20, 5 interleaved repeats, cap 10 s,
192 MB, CPU 1. [`ab-strong.json`](ab-strong.json):

| Reading | Value |
| --- | --- |
| lever / base geomean | **1.0907** (bar `<= 0.995`) |
| coverage | 20/20 both sides, every repeat found |
| unstable cells | none (largest base spread 15.9%) |
| counters identical | 2/20 (`ae87`, `e026`) |

The two cells whose tree the hook leaves alone still cost **1.0390** and
**1.0227**: that is the sort's cost on the wall. The four longer cells
([`four-cells.json`](four-cells.json)): `61e7` 29 → 26 (1.0169), `889` 31 → 28
(0.9286), `c2bf` 37 → 43 (1.1139), `dfc0` 34 → 37 (1.0570); the reference's
mates are plan 20's 25 / 24 / 36 / 32 (cross-session, for length only). Two shorter, two longer, and three of four slower: no prototype
reproduces the reference's proofs, so the plan's Decisions branch applies and
nothing is adopted. The hook and its test were reverted.

## 6. Shorter-proof ceiling (diagnostic)

The existing `shorten` loop behind a temporary flag, base binary, cap 60 s
([`shorten-ceiling.txt`](shorten-ceiling.txt)). First proof, then the length
and wall at which each shorter pass lands:

| Cell | First | Shortened | At | Reaches `shortest` |
| --- | ---: | ---: | ---: | --- |
| `61e7` | 29 | 25 at 1.4 s, 14 at 57.7 s | 60 s | no (16 passes) |
| `889` | 31 | 24 at 3.1 s, 16 at 3.4 s | 60 s | no (12 passes) |
| `c2bf` | 37 | 35 at 5.1 s, 14 at 18.2 s | 60 s | no (23 passes) |
| `dfc0` | 34 | 30 at 2.9 s, 17 at 22.9 s | 60 s | no (15 passes) |

The first proof is far from the shortest on every cell (the reference's is not
shortest either), so length is an ordering artifact, not a quality measure.
A shorter proof is cheap for the first few passes once the table exists; a
cold bounded first pass (the plan's lever C) is the open experiment, not this
plan's lever.

## Correctness

The four cells' `.pvr` from the base binary are byte-identical to plan 20's
candidate proofs (`a8385bd3…`, `2a8643ad…`, `87cb472e…`, `479f68a6…`) and each
passes `470MI check` **and** `provari check` (4/4, 8/8 checks). The reference proofs pass `provari check` (4/4). The hand tree is unchanged:
base vs lever `identity.py --repeat core 18985 --guide hand` gives identical
counters and proof bytes ([`hand-identity.json`](hand-identity.json)).
`make test`, `make test-full` and `make veto` are green.

## Files

| File | Purpose |
| --- | --- |
| `env.json`, `build.json` | `PD19` host probe; the base, lever and probe builds |
| `divergence-roots.json` | the four divergence FENs' children on both sides |
| `first-divergence.json` | the first differing line of each cell's search |
| `ab-strong.json`, `four-cells.json` | the keep-rule A/B and the four cells |
| `shorten-ceiling.txt` | the `shorten` passes at the four roots |
| `hand-identity.json` | hand counters and proof bytes, base vs lever |
| `commands.sh` | the exact commands behind every file |

## Reproduce

`BIN` is `$BINS/base/470MI` after `scripts/build_bin.sh base HEAD`; the lever
is `$BINS/lever/470MI` after the hook is applied (see `commands.sh`). The
oracle and the tablebases are `make oracle` and `make tablebases`.

## Blind spots

One VM host, no hardware counters. The tree diff follows the `combine`
sequence, not every table write; our probe is a temporarily patched worktree
and the reference probe a locally patched copy of the pin's source, neither
committed. The four-cell lengths are compared with
plan 20's reference mates, cross-session, for length only; no wall is
compared there. The A/B's `counters_identical` is per cell across repeats, so
it cannot separate the hook's tree change from its sort cost beyond the two
cells it did not move.
