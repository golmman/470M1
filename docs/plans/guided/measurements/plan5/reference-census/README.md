# `guided` plan5 — reference census (diagnostic)

**Not a row, not a measurement result: one run per binary, no repeats.** It
answers one question left open by [`../../../report5.md`](../../../report5.md): the
44.8% "child generation + legality" reading of plan 4's census — is that
share ours, or is it the shape of the search?

The reference pays it too, slightly higher. On the two census cells, under
the same position, `--guide model`, 192 MB and a matched reported tick count
(13,559), the pinned oracle's self cost is:

| Cell | Reference Ir | Reference children+legality | Ours Ir | Ours children+legality |
| --- | ---: | ---: | ---: | ---: |
| `core` | 407,230,179 | **48.36%** (27.05 + 21.30) | 498,839,387 | 44.78% (28.75 + 16.03) |
| `18985b7b1ff9` | 439,079,678 | **43.98%** (28.04 + 15.94) | 449,945,588 | 41.67% (26.63 + 15.04) |

The split is not transferable, only the total: our child's check bit lives
inside `child_effect_with_occupancy` (generation), provari's in
`Position::checked_after`. Charging that to generation gives the reference
34.23% + 14.13% on `core` and 31.48% + 12.50% on `18985…` — the same 48.36%
and 43.98%.

The other side of the reading: the guide is the only per-node gap left
against the reference (28.75% vs 35.95% on `core`, 31.67% vs 37.87% on
`18985…`); the non-guide work is within ±10%. That is `L3`
([`../../../initiative.md`](../../../initiative.md)), not the scan.

## Evidence

Produced by [`reference_census.py`](reference_census.py);
[`census.json`](census.json) holds the per-function top and the category
totals. Our side is plan 4's `census/apportion.json` (same host, same
command family).

```
valgrind --tool=callgrind <oracle> prove <fen> \
  --guide model --threads 1 --memory 192 --nodes 13559
```

| Item | Value |
| --- | --- |
| Oracle | `aiorla/provari` `b87d179`, v0.5.0, `--features bundled`, external, never committed |
| Host | one container, one session, 2026-12-01 |
| Our side | plan 4's census: 498,839,387 and 449,945,588 Ir, `--evals 200000` |
| Mapping | plan 4's `apportion.json` rules, translated to provari's symbols |

## Blind spots

- **One run per binary.** Instructions only; no repeats, no interleaved wall.
  The oracle varies by ~4 Ir between runs (hash-map seed), which moves no
  printed digit.
- **Tick counts matched, trajectories not.** The two binaries have different
  table geometry, so their root numbers differ at the same tick count
  (`[506,10592]` vs `[483,9194]` on `core`). The shares are the comparison;
  Ir per tick is indicative, not a ratio.
- **Different rules layers.** The reference is shakmaty-based; ours is
  `atomic-movegen`. Per-function cost is not transferable, only the block.
- **No figure here is citable as a lever.** Nothing was changed; no row was
  booked; report 5's no-adoption verdict stands. Re-run three interleaved
  repeats on both binaries to promote this to a measurement.

`python3 reference_census.py --oracle /tmp/470M1-oracle/provari/target/release/provari`
reproduces `census.json` (≈2 s).
