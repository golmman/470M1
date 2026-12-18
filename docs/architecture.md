# Architecture

How `470MI` is built and how it must grow. Rules for writing the code are in
[`guidelines.md`](guidelines.md); the decisions behind this shape are in
[`decisions.md`](decisions.md). `as-built` describes the tree today,
`target` is binding for new code and is reached by `foundation`.

## Principles

1. **Two independent rules implementations.** The prover runs on
   `atomic-movegen`; the checker runs on shakmaty and shares no code with the
   prover (`D4`). A rules bug cannot hide in both.
2. **Layers depend downward only.** Rules <- search <- proof output <- store
   <- application. No cycles, no upward calls; an upper layer reaches a lower
   one through a narrow interface.
3. **Policy at the edge.** Only the application layer parses flags, reads
   config files and the environment, prints, writes files and picks exit
   codes. Libraries return values and typed errors.
4. **The hot path is closed.** Node expansion uses static dispatch, no
   allocation per node, no logging and no I/O; it calls `atomic-movegen`
   directly (`MD5`). Seams sit around the hot path, not inside it.
5. **Determinism at one thread** (`PD2`). Observers, proof collection and
   configuration never change the trajectory.

## Layers (target)

| Layer | Responsibility | Modules | May depend on |
| --- | --- | --- | --- |
| rules | position, moves, effects, keys, terminality | `board`, `types`, `moves`, status/ending | `atomic-movegen` |
| search | proof-number search, tables, guides, budgets, progress events | `dfpn`, `table`, `proofs`, `eval`/`guide`, `clock` | rules |
| proof | proof walk, `.pvr`/JSONL encoding, line display | `walk`, `format`, `lines` | rules, `ProofSource` |
| store | durable proof database (`proof-db`) | `store` | rules, proof |
| app | CLI, config, logging, errors, exit codes, bench driver | `main`, `cli`, `config`, `log`, `error`, `bench` | all of the above, checker |
| checker | independent verification | `check` | shakmaty, serde_json, zstd |

**Crate boundary (as built, plan 7; renamed by plan 2).** A Cargo workspace
makes the boundaries compile-time: `atomic-470m1` (prover library: rules,
search, proof, store), `atomic-470m1-check` (checker library, shakmaty only)
and `atomic-470m1-app` (the `470MI` binary/CLI), which depends on both.
Each package is `atomic-` plus the repository string, verbatim (`PD15`); Cargo
derives the lib targets `atomic_470m1` and `atomic_470m1_check`. The
source-reading independence test stays as a second guard.

## Seams

Each seam is a small trait or enum owned by the lower layer and implemented
or wired from above. Hot-path seams are generic parameters (monomorphised),
never `dyn`.

| Seam | Purpose | Shape |
| --- | --- | --- |
| `Guide` | move ordering and initial numbers: none, hand, model | trait, search generic over it; replaces `dfpn::Guide` branches |
| `Budget` | when to stop: deadline, evaluation limit, external stop | value checked at the existing clock ticks; shared stop flag for threads |
| `Observer` | progress events for logs | called only at clock ticks with a `Progress` snapshot; search never formats text |
| `ProofSource` | winning move per position for encoding | trait over the proof table, the store or a file (`format::encode` already takes a closure) |
| `ProofTable` | proven entries `(key, limit) -> (move, length, limit)` | shared by threads when `--threads > 1` (parallel plan 1, stretch versions); persistent backing for `proof-db` |
| `Config` | typed, validated settings per command | built by app (`PD9`), passed by value; no globals |
| errors | typed failure per layer | enum per layer; app maps to exit codes (`PD10`) |

## Data flow — `prove`

```
flags + config file -> ProveConfig -> Position (rules)
  -> Dfpn<G: Guide>(Table, ProofTable, Budget, Observer)   [search]
  -> result -> stdout ; Progress -> Observer -> log -> stderr
  -> ProofSource -> format::encode -> .pvr                  [proof]
  -> claim only after check (ours) and provari check accept [app, checker]
```

**Guide data (`G11`).** `prove`'s default guide is the learned model. Its
inputs resolve a named flag, then the embedded copy of a `bundled-data`
build, then `data/`; there is no hand fallback. A missing file is a typed
`guide::Error` naming `data/fetch.sh`; `--guide hand`/`none` need no data.
Product rows use bundled.

**Build (`speed` V1).** `make release` uses `-Cprofile-use` on
`pgo/<family>.profdata` if the CPU family has one, else plain with a
notice; `make pgo` re-trains it (rustup `llvm-tools`). Same search;
`cargo build` and tests stay plain.

## Growth paths

- **`parallel`** (built): shared `Table`/`ProofTable` and stop flag, after
  provari's (GPL, provenance); one worker keeps identical counters.
- **`proof-db`** (closed 2026-12-16): `store` persists facts,
  commits, compacts, serves warm snapshots; `prove --db` writes via one
  coordinator, batched and reads warm facts; `db` stats/verify/compact/export
  via `ProofSource`.
- **Openings (`nf3-d6`, `start`)**: long runs combine `parallel` and
  `proof-db`: resumable search seeded from the store, periodic checkpoints
  (exact one-thread `dfpn/checkpoint`, warm DB segments for capacity),
  progress logs, and proofs exported per subtree and checked.

## As-built map

Workspace (plan 7): app at the root (`src/main.rs`, `src/app/`, `tests/`),
prover at `crates/atomic-470m1/src/`, checker at `crates/atomic-470m1-check/src/`.

| Module | Size | Layer | Conformance |
| --- | ---: | --- | --- |
| `dfpn/` | 23 files, ≤ 10 KB each | search | conforming (plan 14; parallel 1; openings 3): `solve`, `mid`, `expand`, `evaluate`, `simulate`, `replay`, `mates`, `record`, `memory`, `memo`, `numbers`, `tick`, `store`, `together`, `spread`, `pause`; seams `guide`, `model_guide` (+ `grade`, `features`), `budget`; `tests` |
| `dfpn/checkpoint/` | 6 files, 6–16 KB, larger files carry size notes | search | conforming (openings 3): `mod`/`codec`/`error`/`frame`/`state`/`engine`; versioned checksummed format, explicit descent frames, exact one-thread resume, guide/table/proof state; no default-path use |
| `guide/` | 21 files, ≤ 8.9 KB each | search | conforming (guided plans 1, 11): `model`, `nnue/{mod,format,weights,shared,board,inputs,threats,accumulator,rows,update,transform,stacks,kernel_tests}`, `nnue/{avx2,neon}/{mod,layer,dense}` |
| `moves/` | 9 files, ≤ 6.4 KB each | rules | conforming (plan 6): `mod` (`Mover`, construction, `check_squares`), `rules`, `check`, `exposure`, `threat`, `explosion`, `material`, `map`, `tests` |
| `format/` | 9 files, ≤ 9.6 KB each | proof | conforming (plan 6): `mod` (public surface, `Header`, `Strategy`), `error`, `source`, `order`, `walk`, `encode`, `decode`, `jsonl`, `tests`; `save` in `app::write` |
| `atomic-470m1-check` | 11 files, ≤ 7.2 KB each | checker | conforming (plan 7): `lib` (docs, `VERSION`, `FIELDS`), `error`, `limits`, `run`, `compact`, `jsonl`, `rules`, `checker`, `walk/mod`, `walk/prove`, `tests`; surface: `CheckOptions`, `check_paths`, `check_proof`, `Error`, `Rejection` |
| `app/` | — | app | conforming: `cli` (clap), `values`, `config`, `dbconfig`, `log`, `error`, `write`, `data`, `digest`, `commands/{prove (+ db),check,line,bench,db}` |
| `table/` | 3 files + tests, ≤ 9.8 KB | search | conforming (parallel plan 1): `mod`, `filter`, `pages` |
| `proofs/` | 3 files + tests, ≤ 9.0 KB | search | conforming (parallel plan 1): `mod`, `entry`, `shared` (stretch locks) |
| `store/` | 9 files, ≤10.3 KB | store | conforming (plans 2, 4, 7; `error.rs`; audit 15 C1): `mod`, `error`, `crc`, `record`, `frame`, `compact`, `snapshot`, `coordinator`, `batch` |
| `lines.rs`, `board.rs` | 17–18 KB | — | — |
| `main.rs` | ≤ 10 KB | app | entry only: parse, dispatch, print error, exit |
| `progress.rs`, `eval.rs`, `search.rs`, `types.rs`, `lib.rs`, `walk.rs`, `clock.rs` | ≤ 10 KB | — | conforming; `search.rs` is a reference baseline, unused by the CLI |

Layers have error enums. Progress (plan 4): `Dfpn<G: Guide = Hand, O: Observer
= Noop, S: ProofSink = NoSink>` samples `Progress` per 1 s; `app::log` formats.
Seams (plan 5; proof-db plan 4): `Guide` (monomorphised; `Hand`/`NoGuide`),
`Budget` (value), `ProofSource` (closure/table/store; `Closure` keeps call
sites) and `ProofSink` (monomorphised; `NoSink` without a database): proof
writes out, warm lookups in. Tables share at `--threads N`
18 panic-like sites remain, all
`expect("invariant: ...")`: `board` 3, `moves` 6, `dfpn/model_guide` 4,
`guide` 3, `check` 1, `app/commands/bench` 1 (audit 6).
