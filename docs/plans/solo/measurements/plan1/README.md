# `solo` plan1 evidence — the cost table

One session, 2026-12-08 (UTC), 19:53–20:20, host `0a94a44e9403` (parallel
plan 3's 8-core aarch64 VM, no PMU, `/tmp` tmpfs; [`env.json`](env.json)).
Cap 10 s, 192 MB, seed 0, `--threads 1`, every timed process under
`taskset -c 1`, one process at a time (callgrind excepted: exact counts, run
six at a time on CPUs 2–7 with nothing timed). Every command is in
[`readings.sh`](readings.sh) (`env build reading profile files startup
fixed callgrind census report`); the sizing is [`sizing.py`](sizing.py).

## Binaries

| Name | sha256 | What |
| --- | --- | --- |
| `solo1` | `64012768…7c5189` | `build_bin.sh solo1 HEAD` (`fb5b1fa`): **equal to parallel plan 3's `final`** ([`builds/solo1.json`](builds/solo1.json)) |
| `solo1-lt` | `401e33b6…6da707` | the same tree, `CARGO_PROFILE_RELEASE_DEBUG=line-tables-only` |
| provari oracle | `3cd1a4ec…118842` | `v0.5.0` at `b87d179`, untouched |
| `provari-lt` | `077ea6a2…5deb8` | the oracle's source, line tables, own `CARGO_TARGET_DIR` under `/var/tmp/470M1-solo1/` ([`builds/provari-lt.json`](builds/provari-lt.json)) |

## Files

| File | Content |
| --- | --- |
| [`goal-strong/`](goal-strong/README.md) | session reading, `goal-v1` strong vs `m1t`, 3 repeats, claims; not booked |
| [`decompose.json`](decompose.json) | its band split |
| [`profile/long.json`](profile/long.json) | `bench/profile.py record`, the 12 long cells, 4000 Hz, 3 repeats (5 on `69b38`, to reach 8,000 samples) |
| [`profile/files.json`](profile/files.json) | the same, 1 repeat, with the per-file split (added to the tool after `long.json`) |
| [`startup/arms.json`](startup/arms.json) | `bench/ab.py`, six start-up arms on `e026f93c8241`, 20 interleaved repeats: wall, page faults, CPU (rusage, in place of `perf stat`) |
| [`startup/fixed.json`](startup/fixed.json) | `profile.py record` on `e026f93c8241`, 20 kHz, 30 runs per side |
| [`profile/table.json`](profile/table.json) | `profile.py report`: us/node per area, side and cell |
| [`profile/callgrind.json`](profile/callgrind.json) | `profile.py callgrind`, 4 cells, `--seconds 600`: diagnostic only (gate 3) |
| [`census.json`](census.json), [`census-all.json`](census-all.json) | `bench/census.py` at its 1.15 threshold and at 0 |
| [`sizing.json`](sizing.json) | the score per lever and combined |

## Results

**Session reading** 1.0837, 20/20, claims 20/20 on both checkers; every
cell's mate, nodes and `child_evals` equal parallel plan 3's on both sides.
Long (12) W 1.1407, node ratio 1.0628, time per node 1.0738; short (7) W
1.0300.

**Time per node by area**, us/node, mean of the 12 long cells (provari
1.5952, ours 1.7116, gap +0.1164):

| Area | provari | ours | ours − provari | cells of that sign | noise | read |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| rules | 0.7732 | 0.8343 | **+0.0612** | 11 | 0.018 | yes |
| guide | 0.3795 | 0.4276 | **+0.0481** | 12 | 0.015 | yes |
| search | 0.3182 | 0.3329 | +0.0147 | 12 | 0.015 | no (< 0.02) |
| table | 0.0353 | 0.0516 | +0.0163 | 12 | 0.006 | no (< 0.02) |
| proofs | 0.0209 | 0.0173 | −0.0036 | 11 | 0.005 | no |
| libc/alloc | 0.0292 | 0.0275 | −0.0017 | 10 | 0.005 | no |
| kernel | 0.0005 | 0.0023 | +0.0018 | 10 | 0.002 | no |
| other | 0.0370 | 0.0170 | −0.0200 (−0.01999) | 12 | 0.006 | no (< 0.02) |
| unsampled | 0.0013 | 0.0010 | −0.0003 | 8 | — | — |

Guide + search (provari's feature step sits in `dfpn/atomic.rs`, ours in
`dfpn/model_guide.rs`): +0.0628, 12/12. Rules per file (`files.json`): ours
0.54 in `atomic-movegen`, 0.29 in our `board.rs` and `moves/`; provari 0.50
in its `board.rs`/`moves.rs`, 0.27 in shakmaty. Guide: ours 0.21 in
`nnue/neon/layer.rs` (`change_rows`, provari's 0.10).

**Start-up** (`e026f93c8241`, median wall ms / page faults): provari
`m1t` 10.35 / 3377, `m1` 10.08 / 3419, `h1` 4.82 / 1294; ours 11.55 / 2762,
`--guide hand` 1.83 / 263, `--memory 1` 10.30 / 3094. The learned guide's
set-up: ours 9.71 ms, provari 5.26 ms. Sampled CPU per run (20 kHz):
provari 11.39 ms (kernel 6.75, guide 2.79, libc 1.29), ours 11.32 ms
(kernel 7.45, guide 2.95, of which the network parse `many<1, i8>` 2.55;
libc 0.40). F (the session's `e026` median wall): provari 11.8 ms, ours
12.9 ms.

**Callgrind** (instructions per node, provari / ours): `61e7` 24777 /
25895, `db6a` 27055 / 26855, `dfc0` 26082 / 29440; guide 6492 / 6709,
6301 / 6480, 6844 / 7148; table about 2x ours. Only provari's `61e7` tree
equals its plain run (`--seconds 600` changes both memory splits), so these
are per-node diagnostics.

**Census** (all 20 cells): longer carries log node excess 0.929, wider
−0.618; the longer class's excess removed reads 1.0346.

**Sizing** (`sizing.py`; our wall = F + nodes x time per node, provari's
walls fixed): session model 1.0838; rules at parity 1.0516; guide at parity
1.0587; longer-class nodes at parity 1.0349; network parse removed (2.88 ms
off F) 1.0384. **Combined 0.9385**; at half of each 1.0111; without the
start-up lever 0.9804; without the node lever 0.9829. Diagnostics: time per
node at parity on the 13 cells of 0.2 s or more 1.0378, plus node parity
1.0194; F at provari's F 1.0671; guide set-up removed entirely 0.8876.

## Notes and blind spots

- `startup/fixed.json` was first written with 8 runs (a `profile.py` bug:
  `--max-repeats` capped `--repeats`); fixed and re-run with 30 before any
  report was computed.
- Profiled walls: each run's own `ms` was 1.000–1.038 of the plain median,
  so areas are scaled by plain `ms` / run `ms`.
- "other" is 2.2–2.5% on provari and 1.0% on ours, mostly `core` frames
  with no non-`library/` caller in the line tables; its −0.02 us/node
  (ours cheaper) is likely attribution, not work.
- No PMU (no cycles, no IPC); kernel symbols hidden (the kernel is one
  area); 1 repeat in `files.json`; one host, one session.
