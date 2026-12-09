# Plan 1 — V1: the profile-guided build

**Item:** V1 ([initiative](initiative.md)). **Session:** plan 2026-12-09.
**Status:** executed; gates 1–6 passed, V1 adopted. **Report:** [`report1.md`](report1.md); evidence in `measurements/plan1/`.

## Goal

Ship `470MI` built with a profile of its own runs, the search unchanged,
if it lowers the single-thread score by the pre-registered bar.

**Readback.** Goal: the fastest win prover, twice as fast as provari at its
best. Headline: 0.986x provari's time on one thread (8-core VM); the long
positions read 1.16 = nodes 1.08 × time per node 1.075. This plan cuts the
time per node only.

**Expected.** Headline ~0.90 (0.88–0.93); long band ~1.05; short band
~0.93 of today. Goal score 0.22–0.245 (threads not yet read). Confidence
medium: one probe, one host, uniform on every long cell.

## Probes (read-only, 2026-12-09, [`probe/`](measurements/probe/README.md))

| Fact | Value |
| --- | --- |
| PGO vs plain, 5 interleaved repeats | long 0.9042 (0.895–0.912 per cell), short 0.9273, counters identical |
| Training | 6 high200 cells outside every set, model guide, one thread, each to its 10 s cap |
| Line-tables build vs plain | 0.9986: profiling builds time like the product |
| Toolchain | rustc 1.100.0, LLVM 23.1.5; rustup `llvm-tools` matches, `/usr/bin` llvm-profdata is 22.1.8 and must not be used |
| Profile size | 190 KB merged |

## Design (Detail, recorded)

1. **`build_bin.sh`** (`PD22`: extend, not copy) reads `PGO_GENERATE=DIR`
   or `PGO_USE=FILE` and sets `RUSTFLAGS` to `-Cprofile-generate=DIR` or
   `-Cprofile-use=FILE`; both set is exit 2. `build.json` gains `rustflags`,
   the profile's sha256 and the count of profile-mismatch warnings in the
   build log.
2. **`scripts/pgo_train.sh FAMILY REV`** builds `pgo-gen-FAMILY` with
   `PGO_GENERATE`, runs `pgo/train.json`'s list with
   `LLVM_PROFILE_FILE=DIR/%p.profraw` (one file per process; the probe
   lost files to a shared name), checks `llvm-profdata --version` against
   `rustc -vV`'s LLVM (exit 2 on a mismatch or a missing tool), merges to
   `pgo/FAMILY.profdata` and writes `pgo/FAMILY.json`: commit, toolchain,
   tool version, runs, file count, sha256.
3. **Training list** `pgo/train.json`: the probe's 6 cells, each with
   defaults and `--threads 1 --seconds 10`; two of them also with
   `--guide hand --threads 1`; two at defaults with all cores. No cell of
   any set or calibration list; a test pins that.
4. **`make release`** builds with `pgo/$(uname -m).profdata` when it
   exists, else plain with a notice on stderr; `make pgo` re-trains.
   `cargo build`, `cargo test` and `make test` stay plain. `aarch64` is the
   only profile this plan ships; another family builds plain (`PD19`: no
   CPU assumption, only a missing optimisation).
5. **Tooling.** `llvm-tools` is a rustup component, a build tool linked
   into nothing; the licence gate is unchanged. README's build section
   names it.
6. **Re-train rule** (`gotchas.md`): a plan that touches `dfpn/`, `moves/`,
   `board.rs`, `guide/`, `table/` or `proofs/` runs `make pgo` before its
   keep A/B and reads the mismatch count.
7. **Docs.** `architecture.md` (build), `bench.md` (product rows use the
   profiled release, its digest in `env.json`), glossary
   (profile-guided build), `PROVENANCE.md` untouched (our own data).

## Steps

0. **Preflight (15 min).** `env.json` (`PD19`); `make test`; `close`
   present at `a7844942…`, else rebuilt from `c6bb790` and gate 2 decides.
1. **Tool (60 min).** Design 1–4 with stub tests in `test_tools.py` and a
   README row; `make test` green.
2. **Train and build (20 min).** `make pgo`; `pgo` = `build_bin.sh` with
   `PGO_USE`; gates 2–3.
3. **A/A (40 min).** `close` vs `close`, solo plan 4's shape: 20 repeats on
   13 cells, 5 on the 7 short ones, `--claim`; gate 4.
4. **Keep A/B (40 min).** `close` vs `pgo`, same shape, `--claim`; the
   hand guard pair; the threaded diagnostic; gate 5.
5. **Rows (40 min, only if kept).** Gate 6.
6. **Report (30 min).** `report1.md`, measurement README, history,
   dashboard, scoreboard.

## Gates (pre-registered, in order)

1. **Correctness.** `make test-full` green; every claim of steps 3–5
   accepted by `470MI check` and `provari check`. A veto stops the plan.
2. **Same search.** `pgo`: `tree-v1` 48/48 (`identity.py --expect`); every
   A/B cell has `close`'s nodes, `child_evals` and mate; `.pvr` bytes equal
   on all 20 and on the 3 guard cells. A difference stops the plan.
3. **Tool.** Mismatched or missing `llvm-profdata`: exit 2. One profile
   file per training process. Mismatch warnings 0 on `pgo`.
4. **Host resolution.** A/A long `|r − 1| <= 0.004`, short `<= 0.02`, at
   most 5 unstable cells. A miss: resize the repeats once (audit 11 W1),
   else no keep A/B on this host, a negative result.
5. **Keep.** Adopt iff all hold: `pgo`/`close` strong-20 `<= 0.95`, long
   band `<= 0.95`, short band `<= 1.00`; hand guard `pgo`/`close`
   `<= 1.00`; defaults (8 threads) on `best-v1` strong, 5 repeats,
   `pgo`/`close` `<= 1.02` with no more stalls than `close`.
6. **Rows.** `goal-v1` strong vs `m1t` at `--threads 1` (the headline),
   held-out `<=` strong + 0.15, guard `<= 1.05`, goal score `best-v1`
   defaults `<= 0.5` with `18985` read apart. `tree-v1` is unchanged, so
   not re-recorded.

**Effort** ~4 h. Overrun: drop the threaded diagnostic to 3 repeats; never
gates 1–5.

## Owner question

None. Detail recorded for veto: a 190 KB binary profile per CPU family is
committed under `pgo/`, regenerated by `make pgo`.

## Risks and non-goals

The initiative's, plus: the profile is read on one host; x86 hosts build
plain until a plan trains there. No change to nodes, proofs, the checker
or any default flag.
