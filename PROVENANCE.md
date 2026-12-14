# Provenance

Every file or fragment copied or adapted from another repository gets a row
here. `verbatim` means byte-identical; `adapted` lists what changed. Source
sha256 is computed at copy time against the pinned commit.

This repository is GPL-3.0-or-later. provari is GPL-3.0-or-later; `atomi` and
`atomic_solver` are MIT. All three are compatible with this repository's
licence. A copied file keeps its upstream copyright and licence notice.

## Source pins

| Source | Pin | Licence | Use |
| --- | --- | --- | --- |
| `aiorla/provari` | `b87d179c01ef8eae92a8ae93e4ca8b3df924dd71` (`v0.5.0`) | GPL-3.0-or-later | Current reference (`F1`); built from source with `--features bundled` as an external oracle process |
| `aiorla/provari` | `bceb1ee1faf7d9cf2422eb89c931be69ae30619d` (`v0.4.0`) | GPL-3.0-or-later | Historical parity reference (rows up to movegen plan12); code may be copied/adapted with provenance; external oracle process |
| `aiorla/provari` | `v0.1.0` (`48686bc6c786d6ea70568f0b2ad4002cf0520206`) | GPL-3.0-or-later | Single-threaded search core copied/adapted in plan2; see the rows below |
| `golmman/atomi` | `a4802e7cbe7ea6338e99dd21d3b84dbd6f871f76` | MIT | Ideas, measured levers, bench/planning structure; code/data may be copied with provenance |
| `golmman/atomic_solver` | `14abcf27ae34ec71f46d8bc82f300d44e02f5f57` | MIT | Ideas, fixtures, bench driver; code/data may be copied with provenance |
| `golmman/atomic_movegen` | `12099e6eeaa6bb8ede2bd24c71fcd6a5cbaef9ca` (`v2.11.1`) | MIT | Prover rules layer since movegen plan 3; adopted at 2.11.1 by speed plan 6 (`W11` castling-rights fast path; previously 2.11.0 by movegen plan 10, `W10` evasion-aware legality, and 2.10.0 by plan 4), including move generation, legality, effects/child keys, null moves and the differential harness; released dependency, no copied source. Plan 11 (`MD9`) enables the crate's `unsafe-optimizations` feature: three audited blocks — `board.rs` `piece_key_raw` (`sq < 64`, `raw < 16`) and `magic.rs` `bishop_attacks`/`rook_attacks` (the `idx` shift bound and the builder's exact allocation; the preceding `ENTRIES[sq]` load is safe and still panics on `Square::NONE`). Guarded by `make unsafe-feature` (the pinned crate's own feature tests) and the prepared upstream CI patch; no copied source |

## Copied material

| Destination | Source | Source sha256 | Date | Mode |
| --- | --- | --- | --- | --- |
| `crates/atomic-470m1/src/table.rs` | provari `v0.1.0` `src/table.rs` | `daf99ebff66e6d0defd7bcc8c717ecd849174ec08f4024bd3b8cab439a8c3226` | 2026-11-17 | adapted: provenance header; single-threaded table only |
| `crates/atomic-470m1/src/proofs.rs` | provari `v0.1.0` `src/proofs.rs` | `7526e614980d43e94524021e5bf86beaafeb0120447258ac0aa38bab0337348c` | 2026-11-17 | adapted: provenance header; single-threaded proof table only |
| `crates/atomic-470m1/src/dfpn/` (was `src/dfpn.rs`) | provari `v0.1.0` `src/dfpn.rs` | `ab14aef938e98d59eefc865b74124d10f822959cfca7ff624c6d44200644875f` | 2026-11-17 | adapted: tablebase, network, model, progress and sampling removed; hand guide and single-threaded DF-PN kept. Split by plan 5 (2026-11-29) into 15 files, each with a `Provenance:` line; no code re-copied |
| `crates/atomic-470m1/src/dfpn/*.rs` | provari `v0.1.0` `src/dfpn.rs` | `ab14aef938e98d59eefc865b74124d10f822959cfca7ff624c6d44200644875f` | 2026-11-29 | split row: `budget`, `evaluate`, `expand`, `guide`, `mates`, `memory`, `mid`, `numbers`, `record`, `replay`, `simulate`, `solve`, `tick`, `mod`, `tests`; a move of the adapted file, not a re-copy |
| `crates/atomic-470m1/src/search.rs` | provari `v0.1.0` `src/search.rs` | `ecee17115f66adbf4f40347865695fc907282575ccf992458f4b6a6aa0d49ec6` | 2026-11-17 | adapted: tablebase code removed |
| `crates/atomic-470m1/src/eval.rs` | provari `v0.1.0` `src/eval.rs` | `8952fec24000d7f37e242e7af4732ed694684878199e6a5eaa3a0a3a0828571a` | 2026-11-17 | adapted: provenance header; `material` rewritten to per-role counts by plan 13 (2026-12-02) |
| `crates/atomic-470m1/src/clock.rs` | provari `v0.1.0` `src/clock.rs` | `46d0134bf254f66741bd37306c00cd485e06f357a0e5ae74d191f437db893f83` | 2026-11-17 | adapted: provenance header |
| `crates/atomic-470m1/src/board.rs` | provari `src/board.rs` | `71c091d16b640cefba5e2a1d2acf6ad67eefcec89cf1cf547a4b57b92cb7c33a` | 2026-11-17 | adapted: provenance header; tablebase/NNUE/model/web/UCI absent upstream |
| `crates/atomic-470m1/src/moves/` (was `src/moves.rs`) | provari `src/moves.rs` | `43c5f687b0719ec82b691e4bc277399f023a3a75645f676077c700e60d3e0612` | 2026-11-17 | adapted: provenance header. Split by plan 6 (2026-11-29) into 9 files, each with a `Provenance:` line; no code re-copied |
| `crates/atomic-470m1/src/format/` (was `src/format.rs`) | provari `src/format.rs` | `fbdfeb9ab16c2db75787bfee2040ffd31dde6c3e6e36ea97caf64ad038bec90a` | 2026-11-17 | adapted: tablebase verdicts removed; header `tablebases > 0` refused by the walk. Split by plan 6 (2026-11-29) into 9 files, each with a `Provenance:` line; no code re-copied |
| `crates/atomic-470m1/src/moves/*.rs` | provari `src/moves.rs` | `43c5f687b0719ec82b691e4bc277399f023a3a75645f676077c700e60d3e0612` | 2026-11-29 | split row: `check`, `explosion`, `exposure`, `map`, `material`, `mod`, `rules`, `tests`, `threat`; a move of the adapted file, not a re-copy |
| `crates/atomic-470m1/src/format/*.rs` | provari `src/format.rs` | `fbdfeb9ab16c2db75787bfee2040ffd31dde6c3e6e36ea97caf64ad038bec90a` | 2026-11-29 | split row: `decode`, `encode`, `error`, `jsonl`, `mod`, `order`, `source`, `tests`, `walk`; a move of the adapted file, not a re-copy |
| `crates/atomic-470m1/src/walk.rs` | provari `src/walk.rs` | `d01949496dcda9cce727c62b48d25eec6fd85e86e0bf889a0f15aa6a20979229` | 2026-11-17 | adapted: tablebase verdicts removed; status/hash from this crate |
| `crates/atomic-470m1/src/lines.rs` | provari `src/lines.rs` | `7d2fa8c507453393b7dd523aa7804fc6b696db6cb26f6f4ff1ea37e4250b46a7` | 2026-11-17 | adapted: tablebase branches removed |
| `crates/atomic-470m1-check/src/` | provari `src/check.rs` | `f35ba263cfa614df1a0dd89faee478905abb44e23e546ee9d66742be2186e232` | 2026-11-17 | adapted: shakmaty-syzygy and all tablebase code removed; `tablebases > 0` is unchecked. Moved to its own crate and split by plan 7 (2026-11-29) into 10 non-test files under `crates/atomic-470m1-check/src/`; no code re-copied |
| `crates/atomic-470m1-check/src/*.rs` | provari `src/check.rs` | `f35ba263cfa614df1a0dd89faee478905abb44e23e546ee9d66742be2186e232` | 2026-11-29 | split row: `lib`, `error`, `limits`, `run`, `compact`, `jsonl`, `rules`, `checker`, `walk/mod`, `walk/prove`, `tests`; a move of the adapted file, not a re-copy |
| `crates/atomic-470m1/src/guide/model.rs` | provari `v0.5.0` `src/model.rs` | `94a64d7d6249da65e1ee1718bd5f96aced46713df6fcc489fc3acbe0715f1a4b` | 2026-11-30 | adapted: typed errors, `dot` beside the network; `guide` namespace |
| `crates/atomic-470m1/src/guide/nnue/mod.rs` | provari `v0.5.0` `src/nnue/mod.rs` | `7c8ca4d73fb77022a94601bc4e67ac8dea5360f847746afdf185842974b01f10` | 2026-11-30 | adapted: pruned `PRV2` only, legacy format absent |
| `crates/atomic-470m1/src/guide/nnue/format.rs` | provari `v0.5.0` `src/nnue/sfnnv20.rs` | `c74902ba89220c47a67779e1650528e5a13650f6cd8fb3c6abb75ced686586a6` | 2026-11-30 | adapted: typed reason, `prune` and varifish header removed; `PRV2` only |
| `crates/atomic-470m1/src/guide/nnue/accumulator.rs` | provari `v0.5.0` `src/nnue/sfnnv20.rs` | `c74902ba89220c47a67779e1650528e5a13650f6cd8fb3c6abb75ced686586a6` | 2026-11-30 | adapted: portable paths only, shakmaty → `atomic-movegen`, typed mixed-accumulator error |
| `crates/atomic-470m1/src/guide/nnue/inputs.rs` | provari `v0.5.0` `src/nnue/sfnnv20.rs` | `c74902ba89220c47a67779e1650528e5a13650f6cd8fb3c6abb75ced686586a6` | 2026-11-30 | adapted: input tables at runtime (`LazyLock`), `atomic-movegen` attacks |
| `crates/atomic-470m1/src/guide/nnue/transform.rs` | provari `v0.5.0` `src/nnue/sfnnv20.rs` | `c74902ba89220c47a67779e1650528e5a13650f6cd8fb3c6abb75ced686586a6` | 2026-11-30 | adapted: portable `products` |
| `crates/atomic-470m1/src/guide/nnue/stacks.rs` | provari `v0.5.0` `src/nnue/sfnnv20.rs` | `c74902ba89220c47a67779e1650528e5a13650f6cd8fb3c6abb75ced686586a6` | 2026-11-30 | adapted: portable dense stacks, SIMD modules removed |
| `crates/atomic-470m1/src/guide/nnue/shared.rs` | provari `v0.5.0` `src/nnue/legacy.rs` | `3358ff4eb63535510aa907ef4e5f9fa82ea302ade0a5e4963d5481e1603bdc6f` | 2026-11-30 | fragment: `Reader`, `Transformed`, `changed_squares`; portable `fill`/`list` |
| `crates/atomic-470m1/src/guide/nnue/{board,update,rows,threats}.rs` | provari `v0.5.0` `src/nnue/sfnnv20.rs` | `c74902ba89220c47a67779e1650528e5a13650f6cd8fb3c6abb75ced686586a6` | 2026-11-30 | split row: `Board`, the update path, the from-scratch sums and the threat tables split to the file budget; no code re-copied |
| `crates/atomic-470m1/src/guide/nnue/avx2/mod.rs` | provari `v0.5.0` `src/nnue/sfnnv20.rs` | `c74902ba89220c47a67779e1650528e5a13650f6cd8fb3c6abb75ced686586a6` | 2026-12-02 | adapted: `mod avx2`'s purpose, split to `layer`/`dense` for the file budget; notice and re-exports only |
| `crates/atomic-470m1/src/guide/nnue/avx2/layer.rs` | provari `v0.5.0` `src/nnue/sfnnv20.rs` | `c74902ba89220c47a67779e1650528e5a13650f6cd8fb3c6abb75ced686586a6` | 2026-12-02 | adapted: `change_rows_in_tiles` (single-arch), `avx2::{widened, change_rows, products}`; visibility `pub(in crate::guide::nnue)`, asserts carry `invariant:` messages |
| `crates/atomic-470m1/src/guide/nnue/avx2/layer.rs` | provari `v0.5.0` `src/nnue/legacy.rs` | `3358ff4eb63535510aa907ef4e5f9fa82ea302ade0a5e4963d5481e1603bdc6f` | 2026-12-02 | adapted: `avx2::list` takes `values`/`chunks` and returns the counts (`Transformed`'s fields stay private); `SET_BITS`, `SET_COUNTS` without the multi-arch `cfg` |
| `crates/atomic-470m1/src/guide/nnue/avx2/dense.rs` | provari `v0.5.0` `src/nnue/sfnnv20.rs` | `c74902ba89220c47a67779e1650528e5a13650f6cd8fb3c6abb75ced686586a6` | 2026-12-02 | adapted: `avx2::{first_layer, later_layers, activations}`; visibility `pub(in crate::guide::nnue)`, asserts carry `invariant:` messages |
| `crates/atomic-470m1/src/guide/nnue/kernel_tests.rs` | provari `v0.5.0` `src/nnue/sfnnv20.rs` and `src/nnue/legacy.rs` | `c74902ba89220c47a67779e1650528e5a13650f6cd8fb3c6abb75ced686586a6`, `3358ff4eb63535510aa907ef4e5f9fa82ea302ade0a5e4963d5481e1603bdc6f` | 2026-12-02 | adapted: test `kernels_as_portable` (same seed and trials, `list` vs `list_portable` added) and test `Random` |
| `crates/atomic-470m1/src/guide/nnue/{accumulator,transform,stacks,shared}.rs` | provari `v0.5.0` `src/nnue/sfnnv20.rs` and `src/nnue/legacy.rs` | `c74902ba89220c47a67779e1650528e5a13650f6cd8fb3c6abb75ced686586a6`, `3358ff4eb63535510aa907ef4e5f9fa82ea302ade0a5e4963d5481e1603bdc6f` | 2026-12-02 | adapted: the `avx2` dispatch (`is_x86_feature_detected!` per call) added to `change_rows`, `products`, `first_layer`, `later_layers` and `Transformed::list`, each keeping its `*_portable` twin |
| `crates/atomic-470m1/src/guide/nnue/neon/mod.rs` | this repository's `avx2/mod.rs` | `9de3ffa329c95aefa9ab2f5eb7ef8015dd10af516e7fbc35899502596081bf68` | 2026-12-06 | adapted: NEON/dotprod module purpose, same re-exports; upstream provari/Stockfish notice kept |
| `crates/atomic-470m1/src/guide/nnue/neon/layer.rs` | this repository's `avx2/layer.rs` | `1a9e1facd8f91415ee32351090ec1c45bb2ffb42db0edd7b0e97fbf0e36fee93` | 2026-12-06 | adapted: `change_rows_in_tiles` with 8-lane NEON registers, `products` with `vmulq_u16`, `list` with a NEON chunk mask; `SET_BITS`/`SET_COUNTS` and the `avx2` provenance header kept |
| `crates/atomic-470m1/src/guide/nnue/neon/dense.rs` | this repository's `avx2/dense.rs` | `5abec83ad5f40a788a9fee3df948dc310b3388f9ae7729447ce0c5f6b76a5435` | 2026-12-06 | adapted: `first_layer`/`later_layers` on `vdotq_s32`, `activations` with widening squares and saturating narrowing; `avx2` provenance header kept |
| `crates/atomic-470m1/src/guide/nnue/{accumulator,transform,stacks,shared}.rs` | this repository's `avx2` dispatch | `690855a3d89c86e2a3f35fefc0cea8341144c88edfeb22c90e963a46158021e2`, `32b3682cf35d2e8817b45e077ad07778653ebc3222d1d1f7dd7fc78773dd1a92`, `6b7ed63668828174c01c46b142e30754c26ed501ceba4bd10e0f100a3bf5056e`, `9c248bf1cc48f344b4b71c4f151f939bda975e84d1e678aeb4d3a7f301244a15` | 2026-12-06 | adapted: the `neon`/`dotprod` dispatch (`is_aarch64_feature_detected!` per call) added beside the `avx2` one, each keeping its `*_portable` twin |
| `crates/atomic-470m1/src/dfpn/guide.rs` | provari `v0.5.0` `src/dfpn/atomic.rs` | `b8cb9dc74305b2f124c0ec55e87643c42ee923df7f303b2c07410ce6d7b0d54c` | 2026-11-30 | adapted fragment: the model guide, the model's 15 features and its step; `Hand` remains the v0.1.0 body |
| `crates/atomic-470m1/src/dfpn/model_guide.rs`, `crates/atomic-470m1/src/dfpn/model_guide/grade.rs`, `crates/atomic-470m1/src/dfpn/model_guide/features.rs` | provari `v0.5.0` `src/dfpn/atomic.rs` | `b8cb9dc74305b2f124c0ec55e87643c42ee923df7f303b2c07410ce6d7b0d54c` | 2026-11-30 | adapted fragment: the model guide split out of `dfpn/guide.rs` (a move, not a re-copy) and the grade step (`GRADED`, `UNGRADED`, `grade`); split again to the file budget (grade, then features) |
| `crates/atomic-470m1/src/dfpn/numbers.rs` | provari `v0.5.0` `src/dfpn/atomic.rs` | `b8cb9dc74305b2f124c0ec55e87643c42ee923df7f303b2c07410ce6d7b0d54c` | 2026-11-30 | adapted fragment: the model `scale` branch, `perturb_model_step`, `DECISIVE`, `FITTED_QUIET` |
| `crates/atomic-470m1/src/dfpn/expand.rs` | provari `v0.5.0` `src/dfpn/atomic.rs` | `b8cb9dc74305b2f124c0ec55e87643c42ee923df7f303b2c07410ce6d7b0d54c` | 2026-11-30 | adapted fragment: pass the expansion context and depth to `Guide::step` |
| `crates/atomic-470m1/src/eval.rs` | provari `v0.5.0` `src/eval.rs` | `8952fec24000d7f37e242e7af4732ed694684878199e6a5eaa3a0a3a0828571a` | 2026-11-30 | fragment: `material(pos, color)` for the model's features |
| `data/fetch.sh` | provari `v0.5.0` `data/fetch.sh` | `44ea8141e50b90226a11ad3e1f24d88068241d441db433c80c333e63b2096d86` | 2026-11-30 | adapted text: same network/model digests, legacy network fetch removed |
| `docs/proof-format.md` | provari `FORMAT.md` | `9c005510ffec4423e05fe9a1cedf795ef834abdf2e709d7ccebfc1fcd069587d` | 2026-11-17 | adapted: provenance note; tablebase verdicts are not supported by this checker |
| `tests/fixtures/veto.tsv` | atomi `tests/fixtures/veto.tsv` | `34a23421fb0d3d35ed8b8fdcd63d50cc1f0a18bf37315cc503f60ac56c36dba9` | 2026-11-17 | verbatim |
| `tests/fixtures/never_prove.tsv` | atomi `tests/fixtures/never_prove.tsv` | `3568aad7d9cf44066dc7ab4be2366405687456fc5c239eebb38786ce2f5a6900` | 2026-11-17 | verbatim |
| `bench/corpus.json` | atomi `bench/corpus.json` (`corpus-v1`) | `9cd0169a30bb7d5b162b6a1ec119fe194b776c8a24a46cdf1582c07062847d0e` | 2026-11-17 | verbatim |
| `bench/high200.jsonl` | provari `v0.5.0` (`b87d179`) `bench/high200.jsonl` | `857496451612904ef4eddc77a93ae4328f00d603b7755c49b8ae114d89682af6` | 2026-11-24 | verbatim |
| `crates/atomic-470m1/src/table/` | provari `v0.5.0` (`b87d179`) `src/table.rs` | `128c9ac2477bf9d07cd2e0ceb4d0e7a9fe4bb15b17536edbedf5d756e85345cf` | 2026-12-07 | adapted: the shared slots (two `AtomicU64`, the check bits mixed with the second word by `mix`), the shared filter insert by `fetch_or` (`insert_shared`), `filter_is_dense`/`drop_filter`/`count`, `Padded`, `add`; onto our `Pages`-backed table |
| `crates/atomic-470m1/src/proofs/` | provari `v0.5.0` (`b87d179`) `src/proofs.rs` | `1379cc21e0585a58e6de5966f95b26d3f2e86765afe74743070967f6d41307a2` | 2026-12-07 | adapted: the stretch versions (`Locks`, `lock`, `wait`, the versioned `read`/`read_locked`, the shared `take`) onto our v0.1 unordered 12-byte table with wrap-around (the locks are cyclic); the ordered table and `drop_short` are not taken |
| `crates/atomic-470m1/src/dfpn/pause.rs` | provari `v0.5.0` (`b87d179`) `src/pause.rs` | `79c7c8662862b9fe4f5b266370e45543176a1038aa544f950f8f7a1b2d35f4e4` | 2026-12-07 | copied whole, with its tests; `Provenance:` line added |
| `crates/atomic-470m1/src/dfpn/{store,together,spread,numbers,mid,tick,memory,record,solve}.rs` | provari `v0.5.0` (`b87d179`) `src/dfpn.rs` and `src/lib.rs` | `b3831c535dc0a3b717585382ac574b1bafd30d8aa20501a38ba131e5b624e19b`, `088d091b5e396fb89fd29244e06a38f32dfa09f8c58b2dcb4800bbea012eafb1` | 2026-12-07 | adapted: `Store` (Stage A) + `Part`, `search_together`, `search_root`, `flush`, `refresh`, `crowded`/`crowd`/`busy_slot`, `REFRESH_AFTER`, `SEED_SPREAD`, `SPREAD`, `BUSY_BITS`, `tick_together`, `change_filter_alone`, `drop_mates_alone`, the helper, `combine`'s `seen` closure, `STACK` from `src/lib.rs`; provari's variant plumbing, `mates_dropped`/`short_drops`, `Settings`, `keep_level` and `V::gather` do not exist here |
| `docs/plans/tune/measurements/plan1/cells/U.json` (the 53 `as-*` cells) | `atomic_solver` `14abcf2` `tests/fixtures/`: `decisive_positions.txt`, `decisive_remaining.txt`, `move_order_positions.txt`, `positions.txt`, `smoke_positions.txt` | `44ef2df9437b70697ab7ee2e26e7492a1077b23ea3a9cc3e98625358280424c8`, `f43f1efebb1d966b00097a7d6f427fd87ceef00e98837ea5471f963f83106814`, `26bfb5ec26a4c1f3936b81515f4dce79fca3096ead0cdc8aab49ef3561d2b0f3`, `f16e41f98a805da8932ce4b5a2db04b621859ee9aec8ce96951a45deb8717957`, `a91fc1c1694c90670e2f9ec8b31fca8bce74f80b52b8642d6a04fa291e3b8603` | 2026-12-09 | adapted (MIT, Copyright (c) 2026 golmman): `Win` rows only, deduplicated by board, side, castling and en passant (56), the 3 FENs `470MI` refuses as illegal dropped; ids `as-<name>`; **measurement record only**, not shipped |

## Data pins

Not committed; fetched by `data/fetch.sh` (network and model) and
`scripts/fetch_tablebases.sh` (3-4-5 win tables).

| Data | sha256 |
| --- | --- |
| provari `data/network.nnue` | `3d76258c556ce216d088f89ff094dadab4310e3838110c64f66049b6ab5c40b1` |
| provari `data/model.json` | `51be8f472304ce535a385ad88906c75a976e5c8d2b267162bd9818a59231882b` |
| Lichess Atomic `3-4-5/3-4-5.atbw.md5` | `a0c7a69bc720dae8c77a776810d2f33486c153655cebdef229e27a40fdeefc37` |
| `docs/plans/guided/measurements/plan22/lever.patch` | provari `v0.5.0` `src/board.rs` (`pseudo_legal`, `pawn_moves`, `pawn_moves_to`) | `598ab83c11407d6ce5764dbf998291d3717175fb58887f972eb203ce3013140b` | 2026-12-07 | adapted: the generation order as a sort key for a model-path prototype; **measurement record only**, reverted by plan 22 and not shipped |

## Independent material

- `tests/fixtures/proofs/*.pvr` — generated by the pinned provari oracle from
  the FENs in `tests/fixtures/veto.tsv` and the `core`/`easy-win` bench cells,
  except `deep-win.pvr`, generated by this crate's prover in plan2.
- `tests/fixtures/model-parity.json` — generated once from provari `v0.5.0`
  (`b87d179`) by
  `docs/plans/guided/measurements/plan1/generate_parity.py`: network values,
  `Transformed` bytes and model predictions for a fixed FEN set.
- `tests/fixtures/controls/core-truncated.pvr` — a damaged copy of
  `proofs/core.pvr`, generated here.
- `crates/atomic-470m1-check/tests/fixtures/{small.jsonl,small.pvr,small-defended.pvr}`
  — written here from `format::tests::{SMALL, small_defended}` before the
  checker left the prover crate (plan 7); static checker fixtures, not copied
  from an external source.
- `docs/plans/parity/measurements/plan1/` — parsed reference measurements and
  the adapted driver; no raw transcripts or oracle artifacts.
