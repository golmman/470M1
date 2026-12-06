# `guided` report17a evidence — the 144 MB short-search cost

Profile session, 2026-12-06, aarch64 host `f2b6c2efbcae`, CPU 4 pinned,
`N = 1`, cap 10 s, 192 MB, seed 0. The two plan17 binaries are reused
unchanged (`df4b8e2b…` baseline, `bda409f3…` candidate); env-only diagnostics
live in `/tmp` and are never a product path. Host, hashes and method are in
[`env.json`](env.json).

**Verdict: the 16–30 ms loss is not reproducible.** Allocation, first touch,
page faults, huge-page coverage and instructions are the same for both
binaries; the same plan17 candidate now reads strong **0.9776** (5 repeats,
16 claimed) and hand guard **1.0105**, against plan17's 1.0049 and 1.0654.
The tree change is mostly the flat multiply-shift index: a 128 MB flat-index
build reads strong **0.9753** but fails the hand guard (**1.1283**, `db6a`
3.553M -> 5.007M nodes), while 144 MB keeps `db6a` at 3.670M and the guard at
1.033. A 144 MB table retry is therefore worth a short plan.

## Results

| Question | Reading | File |
| --- | --- | --- |
| Short cells, 15 interleaved repeats | medians base/cand equal on 4 of 5 (`29/29`, `23/23`, `12/12`, `134/135` ms); `4445` `76/84` ms | [`short_ab.json`](short_ab.json) |
| Allocation only (`--evals 1`, 20 repeats) | `10.0 / 10.0` ms | [`short_ab.json`](short_ab.json) |
| Page faults / instructions, `4445` | `9899 / 9901` faults, `776.75M / 776.75M` instructions | [`perf.json`](perf.json) |
| Cycles, `4445` | median `221.1M` base / `211.9M` cand | [`perf.json`](perf.json) |
| Huge pages, 6 runs each, table+proofs VMA | `131072 / 131072` kB (128 MB) median; no candidate deficit | [`thp.json`](thp.json) |
| Strong 20, 5 repeats | **0.9776**, 16 claimed, 3 unstable, 1 censored | [`strong_5.json`](strong_5.json) |
| Guard, 5 repeats | **1.0105**, 3/3 | [`guard_5.json`](guard_5.json) |
| Flat index at 128 MB, strong 3 repeats | **0.9753**, 16 claimed; `1afa` 1.884M nodes, `c2bf` 3.116M | [`strong_index_3.json`](strong_index_3.json) |
| Flat index at 128 MB, guard 5 repeats | **1.1283**; `db6a` 3.553M -> 5.007M nodes, 1.416x | [`guard_index_5.json`](guard_index_5.json) |
| Size vs index on the six moved cells | 128-flat matches or beats 144 on five; `c2bf` 128-flat 3.116M vs 144 3.423M | [`index_probe.json`](index_probe.json) |

The plan17 short-cell loss had identical counters and no page-fault or
instruction difference; it is a session/wall artifact, not an allocation,
first-touch, huge-page or index cost. The original row recorded no frequency
or cycles per run, so that cannot be confirmed after the fact. The short
cells remain at the instrument's edge.

## Reproduce

```
# plan17 binaries are the exact hashes from plan17/env.json
python3 short_ab.py                 # short A/B and allocation probe
python3 perf_stat.py                # page faults, instructions, cycles
python3 thp_samples.py              # /proc/<pid>/smaps huge-page sample
python3 ab_rerun.py --set /workspace/470M1/bench/sets/goal-v1.json \
    --guide model --repeats 5 --out strong_5_runs.json
python3 ab_rerun.py --set /workspace/470M1/bench/sets/guard.json \
    --guide hand --repeats 5 --out guard_5_runs.json
# index-isolation uses the diagnostic build in /tmp/470M1-g8:
python3 index_probe.py
python3 ab_rerun.py --set /workspace/470M1/bench/sets/goal-v1.json \
    --guide model --repeats 3 --out strong_index_3_runs.json \
    --env G8_TABLE_MB=128 G8_INDEX=flat
python3 ab_rerun.py --set /workspace/470M1/bench/sets/guard.json \
    --guide hand --repeats 5 --out guard_index_5_runs.json \
    --env G8_TABLE_MB=128 G8_INDEX=flat
```

`ab_rerun.py` writes raw rows; the summaries here were folded from them with
median and the bench's 20% unstable rule. The diagnostic build is not the
product path and its env overrides are not proposed.

## Blind spots

- One aarch64 host; 5 repeats, and the sub-0.2 s cells are noisy.
- The plan17 binaries were reused, not rebuilt from current HEAD; their
  sha256 match plan17's recorded builds, and the source diff between them is
  only `split` and tests.
- No `goal-v1` row against provari was booked; this profile measures only
  the candidate A/B. A plan must still run the held-out set, claims and the
  headline row.
- The index-isolation build changes only the env override; it is evidence
  for the mechanism, not a product candidate.
