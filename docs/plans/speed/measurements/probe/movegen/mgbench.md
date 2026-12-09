# Movegen micro-bench — atomic-movegen 2.11.0 (unsafe-optimizations)

Throwaway bench at mgbench/ (own crate, release + lto fat + codegen-units 1,
taskset -c 1, median of 5 batches). Calls mirror the hot path in
crates/atomic-470m1 (board.rs / moves/mod.rs):

- `pseudo_gen` — `movegen::for_each_pseudo_legal` into a MoveList
- `legal_gen` — `movegen::generate_legal` (own StateInfo internally)
- `state+context` — `populate_state` + `Counts::from` + `legality_context_with_state` (the crate part of `Mover::new`)
- `legal(m)` — `LegalityContext::legal` per pseudo-legal move
- `child_effect` — `Board::child_effect_with_occupancy(m, occ, counts, EnPassantMode::Legal)` (the child-hash-without-make API; `Position::effect` / `Mover::effect`)
- `do_move+hash` — clone board + `do_move` + `hash_with(Legal)` per legal move (`Position::play`)
- `checkers` — `Board::checkers` (in-check test)
- `outcome_with` — `Board::outcome_with(&state, moves_exist=true)`; all roots non-terminal so this is the cheap path
- `perft3` — legal movegen + do/undo, depth 3

| cell | pseudo_gen ns | legal_gen ns | state+context ns | legal(m) ns/move | child_effect ns/move | do_move+hash ns/move | checkers ns | outcome_with ns | perft3 nodes/s |
|---|---|---|---|---|---|---|---|---|---|
| 1051b3d28a27 | 42 | 101 | 3 | 3.0 | 7.0 | 13 | 2.0 | 0.0 | 1.613e8 |
| 18985b7b1ff9 | 41 | 102 | 3 | 3.0 | 7.0 | 13 | 2.0 | 0.0 | 2.001e8 |
| 1afa6ba696a7 | 37 | 85 | 4 | 3.0 | 7.0 | 14 | 2.0 | 0.0 | 1.651e8 |
| 61e7a0c5244b | 31 | 69 | 3 | 3.0 | 7.0 | 13 | 2.0 | 0.0 | 2.269e8 |
| 69b38a99ef0a | 36 | 80 | 3 | 3.0 | 6.0 | 13 | 2.0 | 0.0 | 2.600e8 |
| 889610a7f3d7 | 31 | 74 | 3 | 3.0 | 7.0 | 14 | 2.0 | 0.0 | 1.767e8 |
| 8ac94bdaadd9 | 33 | 68 | 3 | 3.0 | 7.0 | 13 | 2.0 | 0.0 | 2.381e8 |
| b9a7ed7eb368 | 31 | 63 | 3 | 3.0 | 7.0 | 13 | 2.0 | 0.0 | 2.459e8 |
| c2bf494a61e0 | 31 | 69 | 3 | 3.0 | 7.0 | 13 | 2.0 | 0.0 | 2.314e8 |
| db6a741c723f | 33 | 67 | 3 | 4.0 | 8.0 | 14 | 2.0 | 0.0 | 2.564e8 |
| dd3f89766a40 | 29 | 65 | 3 | 3.0 | 8.0 | 14 | 2.0 | 0.0 | 2.307e8 |
| dfc0cc9f9cf8 | 32 | 77 | 3 | 3.0 | 6.0 | 13 | 2.0 | 0.0 | 2.556e8 |
