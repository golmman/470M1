# `guided` plan13 evidence — `G8`, aligned boundaries and two clean-ups

**Diagnostic: no row, no scoreboard change.** One host, x86_64 AMD Ryzen 9
5950X (AVX2, no AVX-512), container `3b0615a1393a` (a different container
from plan 12's, same CPU model; `PD19`), cgroup quota 4 CPUs, one session on
2026-12-02. `N = 1`, cap 10 s, 192 MB, seed 0. Reference provari `v0.5.0`
(`b87d179`), sha256 `e2c7696d…f028`. Baseline `git archive HEAD`, sha256
`5ce0d396…6c9b`, the same candidate as plans 11/12. Hashes, events and the
host in [`env.json`](env.json).

## Result

### Aligned unit

Provari calls `step` from `children` (`src/dfpn/atomic.rs:528`) and `step`
calls `model.predict` (`:610`); neither has a profile symbol, so provari's
model work sits in `children`. Our `Dfpn::children` has no symbol either: it
is inlined into `mid`. The aligned unit is ours `mid`+`step` against
provari's `mid`+`children`+`features` ([`reconcile.json`](reconcile.json)):

| Cell | Total gap, cycles/node | Aligned gap | Share | Outside gap | Outside, instructions |
| --- | ---: | ---: | ---: | ---: | ---: |
| `18985b7b1ff9` | +949.7 | +92.4 | 9.7% | +857.3 | +2,015.7 |
| `core` | +577.7 | −13.0 | −2.2% | +590.7 | +764.8 |

Instructions per node: `18985` 27,745.8 ours / 25,766.9 provari's (+1,978.9);
`core` 28,302.3 / 27,815.8 (+486.5). The aligned unit's instruction gap is
−36.8 and −278.3: small against the outside gap. Plan 12's probes read
+223/−133/+129/−103 on four cells and +22 to +147 cycles; the instruction
event is sampled, so the per-symbol split moves by a few hundred between
sessions. The reading is unchanged: the aligned unit carries 0–10% of the
cycle gap, and the rest is outside it.

### What carries the rest

On our side the outside-aligned remainder is spread over the separate
child-generation and legality symbols, not one function. Top own-source
files of the outside part, cycles per node (`reconcile.json` →
`cycles_per_node_by_file_outside_aligned`): on `core`, `atomic-movegen`
`types.rs` 578, `board.rs` 380, `guide/nnue/shared.rs` 243, `dfpn/simulate.rs`
213, `atomic-movegen/position.rs` 212, `moves/mod.rs` 212, `dfpn/expand.rs`
211, `dfpn/replay.rs` 209. On `18985`: `types.rs` 567, `board.rs` 301,
`shared.rs` 252, `expand.rs` 240, `moves/mod.rs` 202, `movegen.rs` 191.
Provari keeps its equivalent move generation and model work inside
`children`, so the two sides' symbol boundaries, not their scalar code,
carry the difference.

### Arms

`perf stat -e instructions:u`, three repeats per side and cell
([`instructions.json`](instructions.json)):

| Cell | Baseline | R1 | R2 | R1 vs base | R2 vs base | R2 vs R1 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `18985b7b1ff9` | 27,749.9 | 27,573.8 | 27,519.9 | −0.63% | −0.83% | −0.20% |
| `1afa6ba696a7` | 27,947.7 | 27,784.0 | 27,740.0 | −0.58% | −0.74% | −0.16% |
| `db6a741c723f` | 28,781.5 | 28,585.6 | 28,545.2 | −0.68% | −0.82% | −0.14% |
| `core` | 28,316.6 | 28,141.8 | 28,103.8 | −0.62% | −0.75% | −0.14% |

Every candidate repeat is below every baseline repeat on every cell. The
pre-registered keep rule reads the cumulative build against the baseline:
both arms stay. R2's own increment is 0.14–0.20%, below the 0.2% bar on its
own; that reading is recorded, not hidden.

### Wall

Three interleaved repeats, baseline and R2, time per node
([`wall.json`](wall.json)): ratios 0.996, 0.994, 0.992 and 0.986; four-cell
geomean **0.9918**, inside the run-to-run spread. Diagnostic only; no row.

### `core` misses

`perf stat` medians per node ([`stat.json`](stat.json)):

| Event | Ours | Provari |
| --- | ---: | ---: |
| cycles:u | 10,875.6 | 10,308.3 |
| instructions:u | 28,316.6 | 27,841.0 |
| branch-misses:u | 64.8 | 58.0 |
| L1-dcache-load-misses:u | 606.6 | 609.9 |
| cache-misses:u | 106.4 | 101.6 |

## Gates

| Gate | Reading |
| --- | --- |
| 1 no tree change | **Pass.** [`gate1.json`](gate1.json): counters, `child_evals`, mate and `.pvr` sha256 equal on the four cells plus `easy-win` (`deep-win` is `db6a`), with the default guide, `--guide hand` and `--guide none`. A no-win config is capped at `--evals 100000000` (above the 84.8M of the longest proving run), so both builds stop at the same counter instead of a wall stop |
| 2 tests | **Pass.** `make test`, `make test-full`, the new `Mover` test and `make veto`. One pre-existing logging test asserted a `0.0s` prefix for a mate in one and read `0.1s` on a loaded host; it now pins the line's level and command, which is what it owns |
| 3 instrument | **Pass.** Line-table walls −0.7% to +2.0% of plain (all nodes and mates equal); cycles samples 9,004 / 9,164 per side on `core` and 30,913 / 35,493 on `18985`, above the 8,000 bar; the named symbols resolve 100% to a source file |
| 4 keep rule | **Applied.** Both arms stay by the cumulative reading; see the arms table |
| 5 wall | **Diagnostic.** 0.9918 geomean, no pass/fail, no row |
| 6 docs | Every figure traces to `reconcile.json`, `instructions.json`, `stat.json`, `wall.json` or `gate1.json`; budgets hold |

**Line-table wall deviations** (`debug.json` against `time.json`, ours /
provari's): `18985` +2.0% / +0.0%; `1afa` −0.1% / +0.7%; `db6a` −0.1% /
−0.7%; `core` +0.3% / +0.7%. All within ±5%.

## Reproduce

```
make oracle tablebases
mkdir -p /tmp/470M1-plan13/plain
git archive HEAD | tar -x -C /tmp/470M1-plan13/plain
mkdir -p /tmp/470M1-plan13/plain/data
cp data/{model.json,network.nnue} /tmp/470M1-plan13/plain/data/
cp -a /tmp/470M1-plan13/plain /tmp/470M1-plan13/debug
(cd /tmp/470M1-plan13/plain && cargo build --release --features bundled-data)
(cd /tmp/470M1-plan13/debug && CARGO_PROFILE_RELEASE_DEBUG=line-tables-only \
  cargo build --release --features bundled-data)
(cd /tmp/470M1-oracle/provari && CARGO_TARGET_DIR=/tmp/470M1-plan13/provari-target \
  CARGO_PROFILE_RELEASE_DEBUG=line-tables-only cargo build --release --features bundled)
python3 runs.py time && python3 runs.py debug && python3 runs.py profile \
  && python3 runs.py stat --cells core
# with R1 and R2 applied to the working tree, in /tmp/470M1-plan13/r1 and r2:
python3 runs.py arms --tag r1 --candidate /tmp/470M1-plan13/r1/target/release/470MI
python3 runs.py arms --tag r2 --candidate /tmp/470M1-plan13/r2/target/release/470MI
python3 reconcile.py && python3 instructions.py && python3 gate1.py
python3 runs.py wall --tag r2 --candidate /tmp/470M1-plan13/r2/target/release/470MI
```

Raw `perf.data` stays in `/tmp/470M1-plan13/perf/` and is not committed;
`profiles/` holds one table per repeat (symbols and inline source files) and
their sum. `runs.py parse` re-reads the `perf.data` files after a parser fix.

## Blind spots

- The file split relies on the inline line tables. `atomic-movegen`, where
  move generation and model code live, is split by function; a same-file
  merge can hide which function carries a sample.
- Miss counters say where the stalls are, not why.
- Four cells, one host, one session. aarch64 is unmeasured.
- R2's own instruction increment (0.14–0.20%) is below the keep rule's 0.2%
  bar; the decision uses the cumulative build, as the plan wrote it.
