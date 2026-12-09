# Opening probe: where one-thread time goes, and four probes

Ideation session, 2026-12-09, 8-core aarch64 VM ([`env.json`](env.json)).
Scratch builds and patches only; no product change, no row, no claim.
Binary: `close` (`a7844942…`), the shipped program; provari `v0.5.0`.
Cells: the 12 long `goal-v1` strong cells. One thread, `--seconds 10
--memory 192`, `taskset -c 1`, one measuring process at a time.

| Dir | What | Tool |
| --- | --- | --- |
| [`profile/`](profile/) | sampled cost per function for both programs (`functions.md`), call-graph shares on `dfc0`, `1051` (`inclusive.md`), callgrind on `db6a`, `dfc0` (diagnostic: `dfc0`'s tree differs at `--seconds 600`), counters (`counters.md`); line-tables build gated equal to `close` (`gate1.json`) | `bench/profile.py`, `perf --call-graph dwarf` |
| [`movegen/`](movegen/) | ns per `atomic-movegen` call on the 12 roots (`mgbench.md`); one-off crate `main.rs` (no tool fits: it calls the crate, not `470MI`) | own |
| [`build/`](build/) | A: line-tables vs plain vs `close`; B: profile-guided build vs plain; 5 interleaved repeats | `bench/ab.py` |
| [`census/`](census/) | how often a position is expanded again; observation-only patch, counters equal to `close` | `census.patch` |
| [`arms/`](arms/) | ε and weak proof numbers, seeds 1–3, counters only | `arms.patch`, `driver.py` |

## Results

- **Cost** (inclusive, `dfc0`): building children 55.5%, of which child
  scoring 24.3%, the move effect and child key 8.7%, move generation ~7%;
  our move tests (`exposes`, `plain`, `legal`, `gives_check`, `threats`)
  ~20%; the learned guide 26.9% (first-layer update 14.6%, of it
  `change_rows` 6.9%); threat replay and simulation 26.9%; `combine` 7.8%;
  table ~3%, proofs ~1.4%. Shares nest; do not add them.
- **`change_rows`**: 0.140 us/node against provari's 0.093. provari's NEON
  path tiles 16 registers of 8 lanes; ours 8 (`neon/layer.rs`). A
  hypothesis for the gap, not tested.
- **Movegen** in isolation: pseudo-legal generation ~35 ns, legality ~3 ns
  per move, child effect ~7 ns per move, clone + `do_move` + key ~13 ns.
  Against ~2.3 us per expansion, the crate's own calls are about 10–15%
  of the time. `castling_rights_after` is 1.9% self.
- **A: line tables.** plain/`close` 0.9996, line-tables/`close` 0.9986:
  a line-tables build times like the product. `probe-plain` (12bb9a1) is
  bit-identical to `close`.
- **B: profile-guided build.** Trained once on 6 high200 cells outside
  every set (`pgo-train-cells.json`; none proves within 10 s, so all ran
  to the cap), `--threads 1`, model guide. Counters identical on all 12.
  **pgo/plain: long 0.9042 (every cell 0.895–0.912), short 0.9273
  (0.912–0.974), all 18 0.9142.** Not measured: threads, the hand guide,
  held-out, x86. The instrumented runs' profile files were renamed by hand
  between runs; a tool must give each run its own file.
- **Census.** 23–32% of expansions revisit a position already expanded;
  they hold 20–28% of child scoring. Median reuse distance 2^11–2^12
  expansions; 63–90% within 2^14. The guide's 1 MB memo hits 17–19%.
- **Arms** (35 pairs per arm; a lost run counts 3; `18985` seed 3 base
  dropped after two wall stops). Geomean node ratio arm/base:

| Arm | Nodes | Evals | Better / worse (5%) | Lost cells |
| --- | ---: | ---: | --- | --- |
| ε = 1/4 (`widen` divisor 4) | 0.979 | 0.964 | 16 / 11 | 0 |
| ε = 1/16 | 1.039 | 1.058 | 7 / 18 | 0 |
| weak proof numbers, defender nodes | 2.185 | 1.849 | 4 / 29 | 6 |
| weak proof numbers, both | 2.152 | 1.911 | 3 / 31 | 6 |

  Weak proof numbers are closed. ε is inside the seed spread (`tune` plan 1:
  0.22 log spread, standard error ~0.04 here) and goes to `tune` T1 as a
  tenth constant. Seeds 1–3 of the 12 long strong cells have now been seen
  for ε; `tune`'s confirmation seeds 4–6 have not.

## Blind spots

No PMU: no cycles or cache misses. Inclusive shares on two cells only.
The micro-bench runs on roots with hot caches. PGO read on one host, one
training set, one thread.
