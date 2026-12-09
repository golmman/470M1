# Inclusive (dwarf call-graph) profile — probe-lt

perf record --call-graph dwarf,16384 -F 2000, taskset -c 1, `prove <fen> --threads 1 --seconds 10 --memory 192 --json`.
Dwarf unwinding worked (deep `mid` recursion resolved correctly).

`Children` = inclusive share of samples; `Self` = self share. Rows under each area are the matching symbols; nested rows sit inside wider ones (e.g. `change_rows` ⊂ `update` ⊂ `network_value` ⊂ `Guide::step`). The widest matching symbol is the figure to quote; do not sum nested rows.

## dfc0cc9f9cf8 — top 50 symbols by inclusive %

| Children | Self | Symbol |
|---|---|---|
| 87.59 | 10.86 | `Dfpn::mid` |
| 55.52 | 0.00 | `children<..> (inlined)` |
| 26.88 | 11.95 | `<ModelGuide as Guide>::step` |
| 25.37 | 0.00 | `network_value (inlined)` |
| 24.31 | 6.05 | `Dfpn::evaluate` |
| 16.48 | 0.80 | `Dfpn::replay_threat` |
| 14.63 | 0.00 | `update (inlined)` |
| 12.35 | 9.05 | `<nnue::stacks::Network>::follow` |
| 9.09 | 0.00 | `470MI::app::commands::prove::prove_with::<a::dfpn::model_guide::ModelGuide>` |
| 9.06 | 0.00 | `solve<a::dfpn::model_guide::ModelGuide, Logger> (inlined)` |
| 8.68 | 6.43 | `<am::board::Board>::child_effect_with_occupancy` |
| 7.77 | 0.00 | `combine<..>> (inlined)` |
| 6.92 | 0.00 | `change_rows (inlined)` |
| 6.54 | 5.97 | `<a::board::Position>::pseudo_legal` |
| 6.14 | 0.00 | `effect (inlined)` |
| 6.14 | 0.00 | `effect_with_occupancy (inlined)` |
| 6.13 | 5.28 | `<a::moves::Mover>::exposes` |
| 6.08 | 0.27 | `Dfpn::simulate` |
| 5.84 | 0.00 | `for_each_pseudo_legal<(), a::board::{impl#7}::pseudo_legal::{closure_env#0}> (inlined)` |
| 5.84 | 0.00 | `for_each_pseudo_legal<..>` |
| 5.03 | 5.01 | `<a::moves::Mover>::plain` |
| 4.72 | 4.72 | `<a::moves::Mover>::legal` |
| 4.51 | 0.00 | `transform (inlined)` |
| 4.51 | 0.00 | `transform_for (inlined)` |
| 4.32 | 0.34 | `Dfpn::simulate_defences` |
| 4.16 | 3.40 | `<a::moves::Mover>::new` |
| 4.15 | 0.21 | `<nnue::stacks::Network>::output_for` |
| 4.10 | 1.15 | `a::moves::material::replies` |
| 3.92 | 0.00 | `of (inlined)` |
| 3.51 | 0.00 | `{closure#0} (inlined)` |
| 3.25 | 0.00 | `products (inlined)` |
| 3.11 | 3.11 | `a::guide::nnue::neon::dense::first_layer` |
| 3.11 | 0.00 | `first_layer (inlined)` |
| 2.55 | 2.09 | `<a::board::Position>::play` |
| 2.36 | 1.77 | `<a::moves::Mover>::gives_check` |
| 2.22 | 2.22 | `<a::board::Position>::attackers_to` |
| 2.07 | 0.00 | `legal (inlined)` |
| 2.07 | 0.00 | `attackers_to (inlined)` |
| 1.99 | 0.00 | `next<core::slice::iter::IterMut<u8>> (inlined)` |
| 1.99 | 0.00 | `next<u8> (inlined)` |
| 1.98 | 0.00 | `open_group<a::dfpn::model_guide::ModelGuide, Logger> (inlined)` |
| 1.95 | 1.95 | `Dfpn::read_filter` |
| 1.93 | 0.00 | `{closure#0} (inlined)` |
| 1.93 | 0.00 | `push (inlined)` |
| 1.91 | 0.00 | `generate_pawn_moves_for<(), a::board::{impl#7}::pseudo_legal::{closure_env#0}> (inlined)` |
| 1.83 | 0.00 | `do_move (inlined)` |
| 1.77 | 1.24 | `<a::moves::Mover>::threats` |
| 1.68 | 0.00 | `vaddq_s16 (inlined)` |
| 1.64 | 0.00 | `vsubq_s16 (inlined)` |
| 1.61 | 0.00 | `legal_in<am::position::LegalNode> (inlined)` |

### Area anchors

**dfpn expand / child generation**
- 55.52% `children<..> (inlined)`
- 1.98% `open_group<a::dfpn::model_guide::ModelGuide, Logger> (inlined)`

**child evaluation**
- 24.31% `Dfpn::evaluate`

**simulate / defences replay**
- 16.48% `Dfpn::replay_threat`
- 6.08% `Dfpn::simulate`
- 4.32% `Dfpn::simulate_defences`

**child movegen (pseudo_legal + generators)**
- 6.54% `<a::board::Position>::pseudo_legal`
- 5.84% `for_each_pseudo_legal<(), a::board::{impl#7}::pseudo_legal::{closure_env#0}> (inlined)`
- 5.84% `for_each_pseudo_legal<..>`
- 4.16% `<a::moves::Mover>::new`
- 4.10% `a::moves::material::replies`
- 1.91% `generate_pawn_moves_for<(), a::board::{impl#7}::pseudo_legal::{closure_env#0}> (inlined)`
- 1.21% `generate_piece_moves<(), am::movegen::for_each_pseudo_legal<..>::{closure_env#1}<(), a::board::{impl#7}::pseudo_legal::{closure_en`
- 1.04% `a::moves::material::has_legal_move`

**legality & check detection**
- 6.13% `<a::moves::Mover>::exposes`
- 5.03% `<a::moves::Mover>::plain`
- 4.72% `<a::moves::Mover>::legal`
- 2.36% `<a::moves::Mover>::gives_check`
- 2.22% `<a::board::Position>::attackers_to`
- 2.07% `attackers_to (inlined)`
- 1.77% `<a::moves::Mover>::threats`
- 1.61% `legal_in<am::position::LegalNode> (inlined)`

**hashing / child key / effect**
- 8.68% `<am::board::Board>::child_effect_with_occupancy`
- 6.14% `effect (inlined)`
- 6.14% `effect_with_occupancy (inlined)`
- 1.58% `child_key_from_parts (inlined)`
- 1.37% `effect (inlined)`
- 1.37% `effect_with_occupancy (inlined)`
- 1.29% `am::board::castling_rights_after`
- 0.91% `castling_rights_after (inlined)`

**NNUE accumulator update**
- 14.63% `update (inlined)`
- 6.92% `change_rows (inlined)`
- 4.51% `transform (inlined)`
- 4.51% `transform_for (inlined)`
- 3.92% `of (inlined)`
- 1.16% `type_of (inlined)`
- 0.97% `change_rows (inlined)`
- 0.41% `all<core::iter::adapters::chain::Chain<core::slice::iter::Iter<u32>, core::slice::iter::Iter<u32>>, a::guide::nnue::accumulator::c`

**NNUE inference / dense layers**
- 12.35% `<nnue::stacks::Network>::follow`
- 4.15% `<nnue::stacks::Network>::output_for`
- 3.25% `products (inlined)`
- 3.11% `a::guide::nnue::neon::dense::first_layer`
- 3.11% `first_layer (inlined)`
- 1.48% `layer_dot (inlined)`
- 1.48% `map_or<&[f32; 1024], f32, a::guide::model::{impl#0}::layer_dot::{closure_env#0}> (inlined)`
- 1.48% `dot (inlined)`

**model guide / features / grade**
- 26.88% `<ModelGuide as Guide>::step`
- 25.37% `network_value (inlined)`
- 1.48% `map_or<&[f32; 1024], f32, a::guide::model::{impl#0}::layer_dot::{closure_env#0}> (inlined)`
- 1.36% `features (inlined)`
- 0.77% `a::dfpn::numbers::scale`
- 0.51% `next<core::slice::iter::IterMut<a::dfpn::numbers::Child>, a::dfpn::numbers::scale::{closure_env#4}> (inlined)`
- 0.51% `find<a::dfpn::numbers::Child, &mut a::dfpn::numbers::scale::{closure_env#4}> (inlined)`
- 0.18% `from_fn<f32, 4, a::guide::model::dot::{closure#0}::{closure_env#0}> (inlined)`

**table probe / store / filter / memo / combine**
- 7.77% `combine<..>> (inlined)`
- 1.95% `Dfpn::read_filter`
- 1.24% `Dfpn::prefetch_child`
- 0.85% `sum<core::iter::adapters::map::Map<a::types::Squares, core::iter::adapters::filter::{impl#3}::count::to_usize::{closure_env#0}<am:`
- 0.85% `sum<core::iter::adapters::map::Map<a::types::Squares, core::iter::adapters::filter::{impl#3}::count::to_usize::{closure_env#0}<am:`
- 0.85% `fold<usize, a::types::Squares, core::iter::adapters::filter::{impl#3}::count::to_usize::{closure_env#0}<am::types::Square, a::move`
- 0.85% `fold<a::types::Squares, usize, core::iter::adapters::map::map_fold::{closure_env#0}<am::types::Square, usize, usize, core::iter::a`
- 0.75% `seen<a::dfpn::model_guide::ModelGuide, a::progress::Noop> (inlined)`

**proof table**
- 0.80% `<a::proofs::Proofs>::get`
- 0.19% `or_else<a::proofs::entry::Proof, a::dfpn::record::{impl#0}::record_proof::{closure#0}::{closure_env#0}<a::dfpn::model_guide::Model`
- 0.11% `or_else<a::proofs::entry::Proof, a::dfpn::replay::{impl#0}::replay_threat::{closure_env#0}<a::dfpn::model_guide::ModelGuide, Logge`
- 0.06% `<a::proofs::Proofs>::insert`
- 0.05% `<a::proofs::entry::Entry>::proof`
- 0.03% `then<a::board::Move, a::proofs::entry::{impl#2}::proof::{closure_env#0}> (inlined)`
- 0.03% `deref<a::proofs::entry::Slot> (inlined)`
- 0.03% `prefetch<a::proofs::entry::Slot> (inlined)`

**play / do_move (real move)**
- 2.55% `<a::board::Position>::play`
- 1.83% `do_move (inlined)`

**alloc / libc mem**
- 1.10% `__memcpy_generic`
- 0.43% `push<(a::board::Move, a::board::Effect, bool), alloc::alloc::Global> (inlined)`
- 0.43% `push_mut<(a::board::Move, a::board::Effect, bool), alloc::alloc::Global> (inlined)`
- 0.34% `push<a::dfpn::numbers::Child, alloc::alloc::Global> (inlined)`
- 0.34% `push_mut<a::dfpn::numbers::Child, alloc::alloc::Global> (inlined)`
- 0.26% `index<u32, usize, alloc::alloc::Global> (inlined)`
- 0.21% `pop<u64, alloc::alloc::Global> (inlined)`
- 0.18% `memcpy@plt`

## 1051b3d28a27 — top 50 symbols by inclusive %

| Children | Self | Symbol |
|---|---|---|
| 86.60 | 11.03 | `Dfpn::mid` |
| 55.97 | 0.00 | `children<..> (inlined)` |
| 29.29 | 12.63 | `<ModelGuide as Guide>::step` |
| 27.69 | 0.00 | `network_value (inlined)` |
| 22.76 | 5.70 | `Dfpn::evaluate` |
| 19.37 | 0.00 | `470MI::app::commands::prove::prove_with::<a::dfpn::model_guide::ModelGuide>` |
| 19.36 | 0.00 | `solve<a::dfpn::model_guide::ModelGuide, Logger> (inlined)` |
| 15.62 | 0.00 | `update (inlined)` |
| 15.05 | 0.82 | `Dfpn::replay_threat` |
| 13.40 | 10.22 | `<nnue::stacks::Network>::follow` |
| 8.05 | 0.00 | `change_rows (inlined)` |
| 7.85 | 5.77 | `<am::board::Board>::child_effect_with_occupancy` |
| 7.28 | 0.00 | `combine<..>> (inlined)` |
| 6.86 | 6.32 | `<a::board::Position>::pseudo_legal` |
| 6.15 | 0.00 | `for_each_pseudo_legal<(), a::board::{impl#7}::pseudo_legal::{closure_env#0}> (inlined)` |
| 6.15 | 0.00 | `for_each_pseudo_legal<..>` |
| 5.84 | 0.00 | `effect (inlined)` |
| 5.84 | 0.00 | `effect_with_occupancy (inlined)` |
| 5.34 | 0.15 | `Dfpn::simulate` |
| 5.24 | 4.72 | `<a::moves::Mover>::exposes` |
| 5.23 | 0.00 | `transform (inlined)` |
| 5.23 | 0.00 | `transform_for (inlined)` |
| 4.78 | 4.78 | `<a::moves::Mover>::plain` |
| 4.70 | 0.20 | `<nnue::stacks::Network>::output_for` |
| 4.21 | 0.88 | `a::moves::material::replies` |
| 4.20 | 4.19 | `<a::moves::Mover>::legal` |
| 4.03 | 0.00 | `{closure#0} (inlined)` |
| 4.03 | 3.18 | `<a::moves::Mover>::new` |
| 4.00 | 0.00 | `products (inlined)` |
| 3.83 | 0.21 | `Dfpn::simulate_defences` |
| 3.80 | 0.00 | `first_layer (inlined)` |
| 3.74 | 0.00 | `of (inlined)` |
| 3.70 | 3.70 | `a::guide::nnue::neon::dense::first_layer` |
| 2.51 | 1.97 | `<a::board::Position>::play` |
| 2.42 | 1.95 | `<a::moves::Mover>::gives_check` |
| 2.13 | 0.00 | `{closure#0} (inlined)` |
| 2.10 | 0.00 | `vsubq_s16 (inlined)` |
| 2.05 | 0.00 | `legal (inlined)` |
| 2.03 | 0.00 | `generate_pawn_moves_for<(), a::board::{impl#7}::pseudo_legal::{closure_env#0}> (inlined)` |
| 2.02 | 0.00 | `open_group<a::dfpn::model_guide::ModelGuide, Logger> (inlined)` |
| 2.01 | 0.00 | `push (inlined)` |
| 1.80 | 1.80 | `Dfpn::read_filter` |
| 1.78 | 0.00 | `next<core::slice::iter::IterMut<u8>> (inlined)` |
| 1.78 | 0.00 | `next<u8> (inlined)` |
| 1.75 | 1.75 | `<a::board::Position>::attackers_to` |
| 1.74 | 0.00 | `do_move (inlined)` |
| 1.68 | 0.00 | `vaddq_s16 (inlined)` |
| 1.66 | 1.05 | `<a::moves::Mover>::threats` |
| 1.62 | 0.00 | `vld1q_s16 (inlined)` |
| 1.62 | 0.00 | `read_unaligned<core::core_arch::arm_shared::neon::int16x8_t> (inlined)` |

### Area anchors

**dfpn expand / child generation**
- 55.97% `children<..> (inlined)`
- 2.02% `open_group<a::dfpn::model_guide::ModelGuide, Logger> (inlined)`

**child evaluation**
- 22.76% `Dfpn::evaluate`

**simulate / defences replay**
- 15.05% `Dfpn::replay_threat`
- 5.34% `Dfpn::simulate`
- 3.83% `Dfpn::simulate_defences`

**child movegen (pseudo_legal + generators)**
- 6.86% `<a::board::Position>::pseudo_legal`
- 6.15% `for_each_pseudo_legal<(), a::board::{impl#7}::pseudo_legal::{closure_env#0}> (inlined)`
- 6.15% `for_each_pseudo_legal<..>`
- 4.21% `a::moves::material::replies`
- 4.03% `<a::moves::Mover>::new`
- 2.03% `generate_pawn_moves_for<(), a::board::{impl#7}::pseudo_legal::{closure_env#0}> (inlined)`
- 1.08% `generate_piece_moves<(), am::movegen::for_each_pseudo_legal<..>::{closure_env#1}<(), a::board::{impl#7}::pseudo_legal::{closure_en`
- 1.04% `a::moves::material::has_legal_move`

**legality & check detection**
- 5.24% `<a::moves::Mover>::exposes`
- 4.78% `<a::moves::Mover>::plain`
- 4.20% `<a::moves::Mover>::legal`
- 2.42% `<a::moves::Mover>::gives_check`
- 1.75% `<a::board::Position>::attackers_to`
- 1.66% `<a::moves::Mover>::threats`
- 1.53% `legal_in<am::position::LegalNode> (inlined)`
- 1.48% `attackers_to (inlined)`

**hashing / child key / effect**
- 7.85% `<am::board::Board>::child_effect_with_occupancy`
- 5.84% `effect (inlined)`
- 5.84% `effect_with_occupancy (inlined)`
- 1.46% `child_key_from_parts (inlined)`
- 1.18% `effect (inlined)`
- 1.18% `effect_with_occupancy (inlined)`
- 1.18% `am::board::castling_rights_after`
- 0.67% `castling_rights_after (inlined)`

**NNUE accumulator update**
- 15.62% `update (inlined)`
- 8.05% `change_rows (inlined)`
- 5.23% `transform (inlined)`
- 5.23% `transform_for (inlined)`
- 3.74% `of (inlined)`
- 1.24% `type_of (inlined)`
- 1.13% `change_rows (inlined)`
- 0.58% `check_of (inlined)`

**NNUE inference / dense layers**
- 13.40% `<nnue::stacks::Network>::follow`
- 4.70% `<nnue::stacks::Network>::output_for`
- 4.00% `products (inlined)`
- 3.80% `first_layer (inlined)`
- 3.70% `a::guide::nnue::neon::dense::first_layer`
- 1.53% `layer_dot (inlined)`
- 1.53% `map_or<&[f32; 1024], f32, a::guide::model::{impl#0}::layer_dot::{closure_env#0}> (inlined)`
- 1.53% `dot (inlined)`

**model guide / features / grade**
- 29.29% `<ModelGuide as Guide>::step`
- 27.69% `network_value (inlined)`
- 1.53% `map_or<&[f32; 1024], f32, a::guide::model::{impl#0}::layer_dot::{closure_env#0}> (inlined)`
- 1.34% `features (inlined)`
- 0.77% `a::dfpn::numbers::scale`
- 0.51% `next<core::slice::iter::IterMut<a::dfpn::numbers::Child>, a::dfpn::numbers::scale::{closure_env#4}> (inlined)`
- 0.51% `find<a::dfpn::numbers::Child, &mut a::dfpn::numbers::scale::{closure_env#4}> (inlined)`
- 0.28% `from_fn<f32, 4, a::guide::model::dot::{closure#0}::{closure_env#0}> (inlined)`

**table probe / store / filter / memo / combine**
- 7.28% `combine<..>> (inlined)`
- 1.80% `Dfpn::read_filter`
- 1.09% `Dfpn::prefetch_child`
- 0.99% `Dfpn::store`
- 0.93% `lookup<a::dfpn::model_guide::ModelGuide, Logger, a::dfpn::evaluate::{impl#0}::evaluate::{closure_env#3}<a::dfpn::model_guide::Mode`
- 0.82% `sum<core::iter::adapters::map::Map<a::types::Squares, core::iter::adapters::filter::{impl#3}::count::to_usize::{closure_env#0}<am:`
- 0.82% `sum<core::iter::adapters::map::Map<a::types::Squares, core::iter::adapters::filter::{impl#3}::count::to_usize::{closure_env#0}<am:`
- 0.82% `fold<usize, a::types::Squares, core::iter::adapters::filter::{impl#3}::count::to_usize::{closure_env#0}<am::types::Square, a::move`

**proof table**
- 0.85% `<a::proofs::Proofs>::get`
- 0.15% `or_else<a::proofs::entry::Proof, a::dfpn::record::{impl#0}::record_proof::{closure#0}::{closure_env#0}<a::dfpn::model_guide::Model`
- 0.14% `<a::proofs::Proofs>::insert`
- 0.08% `or_else<a::proofs::entry::Proof, a::dfpn::replay::{impl#0}::replay_threat::{closure_env#0}<a::dfpn::model_guide::ModelGuide, Logge`
- 0.08% `prefetch<a::proofs::entry::Slot> (inlined)`
- 0.05% `deref<a::proofs::entry::Slot> (inlined)`
- 0.05% `<a::proofs::entry::Entry>::proof`
- 0.03% `deref<a::proofs::entry::Slot> (inlined)`

**play / do_move (real move)**
- 2.51% `<a::board::Position>::play`
- 1.74% `do_move (inlined)`

**alloc / libc mem**
- 0.98% `__memcpy_generic`
- 0.43% `push<a::dfpn::numbers::Child, alloc::alloc::Global> (inlined)`
- 0.43% `push_mut<a::dfpn::numbers::Child, alloc::alloc::Global> (inlined)`
- 0.31% `push<(a::board::Move, a::board::Effect, bool), alloc::alloc::Global> (inlined)`
- 0.31% `push_mut<(a::board::Move, a::board::Effect, bool), alloc::alloc::Global> (inlined)`
- 0.24% `index<u32, usize, alloc::alloc::Global> (inlined)`
- 0.17% `pop<u64, alloc::alloc::Global> (inlined)`
- 0.15% `deref<u32, alloc::alloc::Global> (inlined)`

