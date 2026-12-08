# `guided` report 22a evidence — the one-thread gap, split

No new run: `bench/decompose.py` read three booked single-thread rows
(`goal-v1` strong vs `m1t`, `--threads 1`, 3 repeats) on 2026-12-08.

```
python3 bench/decompose.py docs/plans/guided/measurements/plan20/goal-strong --out docs/plans/guided/measurements/plan22a/guided-plan20.json
python3 bench/decompose.py docs/plans/parallel/measurements/plan2/goal-strong --out docs/plans/guided/measurements/plan22a/parallel-plan2.json
python3 bench/decompose.py docs/plans/parallel/measurements/plan3/goal-strong --out docs/plans/guided/measurements/plan22a/parallel-plan3.json
```

`W` wall factor, `N` node ratio, `P` search time per node (each binary's own
`ms`), ours over provari's; `P` only where both medians are 20 ms or more.
Bands by provari's median wall: short < 0.2 s, long >= 0.5 s.

| Row (host) | Long: cells, `W`, `N`, `P` | Short: cells, `W` | All: `W`, `N` | Outside the search, short cells (provari / ours) |
| --- | --- | --- | --- | --- |
| guided plan20 (macOS VM) | 11, 1.1420, 1.0804, 1.0581 | 7, 0.9713 | 1.0477, 1.0156 | 10.0–11.3 / 9.4–11.0 ms |
| parallel plan2 (4-core VM) | 12, 1.1442, 1.0628, 1.0793 | 7, 0.8984 | 1.0341, 1.0156 | 16.2–17.5 / 12.0–13.5 ms |
| parallel plan3 (8-core VM) | 12, 1.1396, 1.0628, 1.0727 | 7, 1.0344 | 1.0828, 1.0156 | 10.7–11.7 / 10.0–12.1 ms |

Blind spot: both binaries' `ms` are assumed to start at a comparable point.
