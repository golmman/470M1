# Correctness gotchas (binding)

Short index of bugs already found in the source projects and the invariant
that prevents them. These are load-bearing: a change that breaks one needs a
test and a report finding. Read before touching search, table, proof, checker
or measurement code. Moved from `plans/parity/` (product-wide, `PD11`).

## Search and values

- **`Open` numbers saturate below `INFINITY`.** `INFINITY` marks decided
  values only. An `Open` value that saturates at `INFINITY` invents false
  refutations. atomi found this in plan1; keep the same distinction.
- **Proofs never live in the TT.** TT partial keys are sound only because a
  collision can cost a win, never invent one. Every proof goes to the
  full-key proof table.
- **A guide memo caches only the transform-derived part.** The line's
  accumulator is inherited from the parent's, so a memo hit at depth `d`
  must still follow the first layer from depth `d-1`; skipping it leaves the
  children's and the grade step's accumulators stale. Cache the network's
  value and the model arm's dot by full hash, never the `Transformed`.
- **The filter changes no result.** A test pins identical counters with the
  filter on and off. A filter may only cause a miss, never a false hit.
- **A length-bounded pass must not store bound-dependent refutations.** If a
  remaining-length bound is ever introduced, "no win within `L`" is not "no
  win". A proof found under a bound is a genuine proof and may be stored; a
  refutation found under a bound may not go into the full-key table unless
  the key carries the moves left. A too-long proof is not a bounded
  refutation: keep it `Open` so the search looks for a shorter proof.
- **The per-file en passant key is derived.** If the movegen's Zobrist tables
  are private, derive the en passant key and pin it against
  `hash_after_with(EnPassantMode::Legal)`.

## Rules and terminality

- **Repetition and the 50-move limit are never wins.** A line that repeats a
  position, or reaches the 50-move limit, is a draw. The checker enforces the
  same rule as the prover.
- **Identity excludes the clocks.** Positions are compared by board, side to
  move, castling rights and the en passant square only when an en passant
  capture is legal. The 50-move counter is carried separately as a proof
  limit.
- **The checker's insufficient-material rule is the checker's.** shakmaty's
  atomic insufficient-material draws may be broader than another rules
  implementation's. For parity, adopt the checker's rule in the prover's
  rules layer and validator. Anything else is a `rules-divergence` veto.
- **`Board::legal` is not a legality oracle on terminal positions.** If a
  fast path replaces a move list, pair it with the extinction rule. A
  commoner capture is never legal; a side without a king is not in check.
- **Touching kings are never in check.** Do not apply a pin or check rule
  that ignores this.

## Proofs and the checker

- **The checker shares no code with the prover.** A helper both sides need is
  written twice. A test reads the checker source and fails on a prover import.
- **The checker generates every defence.** The compact proof writes only the
  attacker's moves. A proof that relies on a written defence is malformed.
- **Move order is part of the format.** Checks first, then by from-square,
  to-square and promotion. The walk takes defences in square order. A
  different order changes the indices and invalidates the proof.
- **The header has exactly the required fields.** `attacker` appears only
  when the attacker is not the side to move. `tablebases` is 0 when no
  tablebase verdict ends a line.
- **A proof is accepted only if every line ends in a win.** A missing move, a
  draw, a repetition, the 50-move limit or a malformed index is a reject.
- **Proof length is not checked for minimality.** The checker checks
  soundness, not shortness. A longer proof is still a proof; compare length
  as a diagnostic, never as a correctness gate.

## Measurement and evidence

- **A censored cell is a result.** `>= cap / reference` is a lower bound on
  the factor, never a factor. A longer run is its own row.
- **Geomeans are compared only within one cap.** The geomean is non-monotone
  in the cap because a longer cap can claim more cells. A cap chosen per plan
  to improve the headline is cap shopping.
- **Same session, same host.** A factor compares two walls measured back to
  back on one host. Cross-host precision is not enough to call a lever.
- **Wall is the product metric; counters are the mechanism metric.** A
  counter cut that does not move the wall is a mechanism finding, not a speed
  win.
- **A census share is not a lever.** Profile the reference on the same
  cell first: a share may be the search's shape, not our duplicate work
  ([`plan5/reference-census`](plans/guided/measurements/plan5/reference-census/README.md)).
- **A measurement states its blind spots.** No plan may treat the previous
  instrument's field of view as the list of levers.
- **`--seconds` sizes memory.** Both programs size the proof share from
  `--seconds`, so a longer cap (callgrind) changes the tree; check nodes
  against the plain run before reading per-node counts
  ([solo report1](plans/solo/report1.md)).
- **Short cells set an A/A's floor.** An 11 ms cell moved 9% between
  runs of one binary: size A/A bars per band. The
  unstable flag (reference spread `>= 0.20`) trips on one slow run: a
  13 ms cell at 5 repeats, a 0.45 s cell at 20
  ([solo report3](plans/solo/report3.md), [report4](plans/solo/report4.md)).
- **Proof length is a companion column.** Record our length beside the
  same-session reference mate. A row that cannot state both is incomplete.

## Product growth (PRD, 2026-11-24)

- **Counters are a 1-thread instrument.** At `--threads N > 1` counters may
  vary run to run; never use them as a regression fixture there (`PD2`).
- **A pin sets the thread default.** The default is the available cores,
  which honour the affinity: under `taskset -c 1` a default run is one
  thread. Multi-thread rows run under `taskset -c 0-(P-1)`; the
  driver checks every run's `config.threads` (`PD24`).
- **Five repeats can hide a threaded tail.** `atomic_solver`'s plan5b
  passed at 5 repeats and failed at 8 (a 6× tail). Read threaded cells as
  a stall count over many runs, never a 5-repeat median alone.
- **The 1-thread path stays identical.** Shared tables, stop flags and
  workers must leave `--threads 1` counters and `.pvr` bytes unchanged.
- **The guide's tables are borrowed until 100 ms.** The network's two
  weight tables are read in place (4 KB pages) until the wall tick passes
  100 ms, then copied once onto huge pages. Same bytes: counters and `.pvr`
  bytes must not move; a short cell's time per node is the borrowed one.
- **Observers are trajectory-neutral.** Logging reads state at clock ticks
  only and never changes node order, budgets or tables; a test pins
  counters with logging off and at `debug`.
- **Defaults are part of the bench.** Moving a default into a config struct
  must keep its value; a changed default is a bench event, not a refactor.
- **A store entry is not a claim.** Proof-database entries are claimed only
  through an exported `.pvr` that both checkers accept (`PD6`).
- **Warm is not cold.** A run reading a populated proof database is its
  own row, never compared with a cold run.
- **A refactor can move inlining.** Splitting hot modules can change
  instruction counts with identical counters (movegen plan 6); measure
  `instructions:u` on every hot-path refactor.
- **A profile goes stale, and the warning count does not see it.**
  `pgo_mismatch_warnings` fires only on a changed control-flow graph; a
  profile trained at an older tree or from a dirty worktree keeps reading
  **0** while costing ~9% (speed plan 3: 0 warnings, 0.9075 on the long
  band, from a profile trained at `8e5134c` with 10 dirty files). So the
  baseline and the candidate of every A/B share **one** profile digest
  (`build.json`), the profile is retrained on the parent commit before the
  A/A, and the warning count is a diagnostic, never the staleness test. A
  plan touching `dfpn/`, `moves/`, `board.rs`, `guide/`, `table/` or
  `proofs/` always retrains before its keep A/B.
- **A profile is data, not a host measurement.** It holds branch counts,
  not timings: at `--threads 1` the same commit gives the same weights on
  every machine, so one profile per CPU family (`pgo/$(uname -m)`) is the
  rule and per-host profiles are not. The one host-dependent ingredient is
  a training run that leaves `--threads` at its default, because the core
  count changes the interleaving; such a run must pin `--threads`, so the
  committed profile stays host-invariant. `pgo/train.json`'s two
  default-thread runs are the pending fix: editing the list retrains the
  profile, because `pgo/<family>.json` pins the list's digest.

## Licence and provenance

- **No GPL-incompatible dependency.** The licence gate is never weakened.
- **Every copy has a provenance row.** A copied file keeps its upstream
  copyright and licence notice. A re-copy is a deliberate change, never an
  implicit sync.
- **provari is an external process for the veto and the bench.** Its
  source, binaries and proofs are never committed.
