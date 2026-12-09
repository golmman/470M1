# Top 60 self functions per side, aggregated over the 12 long cells

Cost unit: est. ns from cpu-clock samples at 4000 Hz. us/node = total est. cost / total nodes.

## Ours (probe-lt, atomic_470m1)

| # | function | self % | us/node |
|---|---|---|---|
| 1 | `guide | change_rows` | 8.45 | 0.140 |
| 2 | `search | combine<atomic_470m1::dfpn::mid::{impl#0}::mid::{closure_env#2}<atomic_470m1::dfpn::model_guide::ModelGuide, &mut 470MI::app::log::Logger>>` | 6.93 | 0.115 |
| 3 | `guide | {closure#0}` | 4.25 | 0.070 |
| 4 | `search | <atomic_470m1::dfpn::Dfpn<atomic_470m1::dfpn::model_guide::ModelGuide, &mut 470MI::app::log::Logger>>::evaluate` | 3.38 | 0.056 |
| 5 | `rules | <atomic_470m1::moves::Mover>::exposes` | 2.80 | 0.046 |
| 6 | `rules | <atomic_movegen::board::Board>::child_effect_with_occupancy` | 2.50 | 0.041 |
| 7 | `rules | type_of` | 2.16 | 0.036 |
| 8 | `rules | <atomic_470m1::moves::Mover>::plain` | 2.11 | 0.035 |
| 9 | `rules | push` | 2.07 | 0.034 |
| 10 | `guide | of` | 2.05 | 0.034 |
| 11 | `guide | atomic_470m1::guide::nnue::neon::dense::first_layer` | 1.88 | 0.031 |
| 12 | `rules | <atomic_470m1::moves::Mover>::legal` | 1.59 | 0.026 |
| 13 | `search | children<atomic_470m1::dfpn::model_guide::ModelGuide, &mut 470MI::app::log::Logger>` | 1.57 | 0.026 |
| 14 | `rules | bishop_attacks` | 1.52 | 0.025 |
| 15 | `rules | quiet` | 1.45 | 0.024 |
| 16 | `rules | <atomic_470m1::moves::Mover>::gives_check` | 1.45 | 0.024 |
| 17 | `rules | bitand` | 1.43 | 0.024 |
| 18 | `guide | products` | 1.37 | 0.023 |
| 19 | `rules | next` | 1.28 | 0.021 |
| 20 | `rules | rook_attacks` | 1.24 | 0.021 |
| 21 | `rules | atomic_movegen::board::castling_rights_after` | 1.23 | 0.020 |
| 22 | `rules | piece_on` | 1.18 | 0.019 |
| 23 | `guide | list` | 1.14 | 0.019 |
| 24 | `search | features` | 1.13 | 0.019 |
| 25 | `rules | legal` | 1.11 | 0.018 |
| 26 | `rules | pawn_attacks` | 1.11 | 0.018 |
| 27 | `rules | move_type` | 1.08 | 0.018 |
| 28 | `search | <atomic_470m1::dfpn::Dfpn<atomic_470m1::dfpn::model_guide::ModelGuide, &mut 470MI::app::log::Logger>>::mid` | 1.03 | 0.017 |
| 29 | `rules | to_sq` | 1.01 | 0.017 |
| 30 | `rules | bitor` | 0.99 | 0.016 |
| 31 | `guide | <atomic_470m1::guide::nnue::stacks::Network>::follow` | 0.94 | 0.016 |
| 32 | `guide | <atomic_470m1::guide::nnue::board::Board>::row` | 0.94 | 0.016 |
| 33 | `rules | pieces_color_pt` | 0.89 | 0.015 |
| 34 | `search | <atomic_470m1::dfpn::Dfpn<atomic_470m1::dfpn::model_guide::ModelGuide>>::read_filter` | 0.88 | 0.015 |
| 35 | `rules | king_attacks` | 0.82 | 0.014 |
| 36 | `rules | lsb` | 0.82 | 0.014 |
| 37 | `rules | do_move` | 0.73 | 0.012 |
| 38 | `rules | castling_rights_after` | 0.70 | 0.012 |
| 39 | `proofs | <atomic_470m1::proofs::Proofs>::get` | 0.69 | 0.011 |
| 40 | `rules | <atomic_470m1::moves::Mover>::new` | 0.69 | 0.011 |
| 41 | `rules | atomic_movegen::position::legal_in::<atomic_movegen::position::LegalNode>` | 0.67 | 0.011 |
| 42 | `rules | <atomic_470m1::board::Position>::play` | 0.66 | 0.011 |
| 43 | `search | atomic_470m1::dfpn::numbers::scale` | 0.66 | 0.011 |
| 44 | `search | <atomic_470m1::dfpn::Dfpn<atomic_470m1::dfpn::model_guide::ModelGuide, &mut 470MI::app::log::Logger>>::replay_threat` | 0.65 | 0.011 |
| 45 | `rules | attacks_from` | 0.63 | 0.010 |
| 46 | `guide | dot` | 0.62 | 0.010 |
| 47 | `guide | push_if` | 0.61 | 0.010 |
| 48 | `guide | {closure#1}` | 0.57 | 0.009 |
| 49 | `rules | generate_piece_moves<(), atomic_movegen::movegen::for_each_pseudo_legal_in_view::{closure_env#1}<(), atomic_470m1::board::{impl#7}::pseudo_legal::{closure_env#0}>, atomic_470m1::board::{impl#7}::pseudo_legal::{closure_env#0}>` | 0.52 | 0.009 |
| 50 | `rules | piece_key_raw` | 0.52 | 0.009 |
| 51 | `guide | atomic_470m1::guide::nnue::neon::dense::later_layers` | 0.51 | 0.008 |
| 52 | `rules | from_sq` | 0.51 | 0.008 |
| 53 | `rules | square_bb` | 0.50 | 0.008 |
| 54 | `table | deref<core::sync::atomic::Atomic<u64>>` | 0.50 | 0.008 |
| 55 | `rules | atomic_470m1::moves::material::replies` | 0.50 | 0.008 |
| 56 | `table | {closure#0}` | 0.50 | 0.008 |
| 57 | `search | <atomic_470m1::dfpn::Dfpn<atomic_470m1::dfpn::model_guide::ModelGuide>>::prefetch_child` | 0.48 | 0.008 |
| 58 | `rules | knight_attacks` | 0.48 | 0.008 |
| 59 | `table | check_of` | 0.42 | 0.007 |
| 60 | `rules | generate_pawn_moves_for<(), atomic_470m1::board::{impl#7}::pseudo_legal::{closure_env#0}>` | 0.41 | 0.007 |

## Reference (provari-lt)

| # | function | self % | us/node |
|---|---|---|---|
| 1 | `guide | provari::nnue::sfnnv20::change_rows` | 6.03 | 0.093 |
| 2 | `search | combine<provari::dfpn::{impl#6}::mid::{closure_env#1}<provari::variant::Atomic>>` | 5.95 | 0.092 |
| 3 | `guide | {closure#0}` | 5.55 | 0.086 |
| 4 | `search | <provari::dfpn::Dfpn>::evaluate` | 4.07 | 0.063 |
| 5 | `rules | <provari::moves::Mover>::exposes` | 2.88 | 0.044 |
| 6 | `rules | push` | 2.76 | 0.043 |
| 7 | `rules | <provari::board::Position>::effect` | 2.44 | 0.038 |
| 8 | `guide | provari::nnue::sfnnv20::first_layer_dotprod` | 2.33 | 0.036 |
| 9 | `rules | <provari::moves::Mover>::plain` | 2.08 | 0.032 |
| 10 | `search | children` | 1.87 | 0.029 |
| 11 | `rules | any` | 1.76 | 0.027 |
| 12 | `rules | <provari::moves::Mover>::gives_check` | 1.49 | 0.023 |
| 13 | `rules | rook_attacks` | 1.48 | 0.023 |
| 14 | `guide | products_neon` | 1.47 | 0.023 |
| 15 | `rules | first` | 1.45 | 0.022 |
| 16 | `rules | bishop_attacks` | 1.42 | 0.022 |
| 17 | `rules | apply` | 1.39 | 0.021 |
| 18 | `rules | <provari::board::Position>::legal` | 1.37 | 0.021 |
| 19 | `search | <provari::dfpn::Dfpn>::features` | 1.32 | 0.020 |
| 20 | `rules | push_all` | 1.24 | 0.019 |
| 21 | `guide | list_neon` | 1.22 | 0.019 |
| 22 | `guide | <provari::nnue::sfnnv20::Board>::row` | 1.17 | 0.018 |
| 23 | `rules | bitand<shakmaty::bitboard::Bitboard>` | 1.17 | 0.018 |
| 24 | `rules | shakmaty::attacks::attacks` | 1.14 | 0.018 |
| 25 | `rules | king_attacks` | 1.11 | 0.017 |
| 26 | `guide | later_layers_with<provari::nnue::sfnnv20::later_layers_dotprod::{closure_env#0}>` | 1.09 | 0.017 |
| 27 | `rules | quiet` | 1.08 | 0.017 |
| 28 | `search | <provari::dfpn::Dfpn>::read_filter` | 1.03 | 0.016 |
| 29 | `rules | bitor<shakmaty::bitboard::Bitboard>` | 1.03 | 0.016 |
| 30 | `rules | pawn_attacks` | 1.03 | 0.016 |
| 31 | `rules | <provari::board::Position>::play` | 0.96 | 0.015 |
| 32 | `guide | push_if` | 0.92 | 0.014 |
| 33 | `rules | king` | 0.91 | 0.014 |
| 34 | `search | <provari::dfpn::Dfpn>::mid` | 0.86 | 0.013 |
| 35 | `guide | dot` | 0.86 | 0.013 |
| 36 | `rules | legal` | 0.83 | 0.013 |
| 37 | `search | provari::dfpn::atomic::scale` | 0.81 | 0.012 |
| 38 | `rules | occupied` | 0.76 | 0.012 |
| 39 | `rules | clone` | 0.75 | 0.012 |
| 40 | `rules | kind` | 0.73 | 0.011 |
| 41 | `guide | {closure#1}` | 0.72 | 0.011 |
| 42 | `rules | attackers_to` | 0.65 | 0.010 |
| 43 | `rules | by_piece` | 0.63 | 0.010 |
| 44 | `rules | zobrist_for_piece` | 0.62 | 0.010 |
| 45 | `rules | occupied_after` | 0.61 | 0.009 |
| 46 | `search | <provari::dfpn::Dfpn>::prefetch_child` | 0.58 | 0.009 |
| 47 | `guide | <provari::nnue::sfnnv20::Network>::follow` | 0.58 | 0.009 |
| 48 | `rules | {closure#0}` | 0.58 | 0.009 |
| 49 | `table | {closure#0}` | 0.57 | 0.009 |
| 50 | `search | replay_threat` | 0.55 | 0.008 |
| 51 | `rules | promotion` | 0.54 | 0.008 |
| 52 | `rules | without_first` | 0.50 | 0.008 |
| 53 | `rules | <provari::board::Position>::pseudo_legal` | 0.50 | 0.008 |
| 54 | `rules | <provari::moves::Mover>::threats` | 0.50 | 0.008 |
| 55 | `rules | <provari::board::Position>::checked_after` | 0.50 | 0.008 |
| 56 | `rules | from_square` | 0.49 | 0.008 |
| 57 | `table | contains` | 0.49 | 0.008 |
| 58 | `rules | provari::moves::replies` | 0.47 | 0.007 |
| 59 | `rules | provari::board::pawn_moves_to` | 0.47 | 0.007 |
| 60 | `search | seen<provari::variant::Atomic>` | 0.42 | 0.007 |

## Ours by crate/module

| module | self % | us/node |
|---|---|---|
| other | 73.46 | 1.216 |
| atomic_470m1::dfpn::* | 17.59 | 0.291 |
| atomic_470m1::guide::nnue | 2.43 | 0.040 |
| atomic_movegen::* | 2.10 | 0.035 |
| atomic_470m1::moves::* | 0.52 | 0.009 |
