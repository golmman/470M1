//! Position facts the move judgements share: Atomic-Stockfish's blast values,
//! the pieces between a square and a slider aimed at it, and a side's attack
//! map.
//!
//! Provenance: adapted from provari `src/moves.rs`; moved here by plan 6, no
//! code re-copied. See `PROVENANCE.md`.
use crate::board::Position;
use crate::types::{Bitboard, BitboardExt, Color, Role, Square, attacks};

/// Atomic-Stockfish's piece values for blasts.
pub(super) fn piece_value(role: Role) -> i32 {
    match role {
        Role::Pawn => 301,
        Role::Knight => 702,
        Role::Bishop => 738,
        Role::Rook => 1079,
        Role::Queen => 1862,
        _ => 0,
    }
}

/// The pieces alone between a square and a slider of `sliders` aimed at it.
pub(super) fn blockers(pos: &Position, square: Square, sliders: Color) -> Bitboard {
    let diagonal = pos.by_role(Role::Bishop) | pos.by_role(Role::Queen);
    let straight = pos.by_role(Role::Rook) | pos.by_role(Role::Queen);
    let aimed = (attacks::rook_attacks(square, Bitboard::EMPTY) & straight)
        | (attacks::bishop_attacks(square, Bitboard::EMPTY) & diagonal);
    let mut blockers = Bitboard::EMPTY;
    for slider in (aimed & pos.by_color(sliders)).squares() {
        let between = attacks::between(square, slider) & pos.occupied();
        if !between.more_than_one() {
            blockers = blockers | between;
        }
    }
    blockers
}

/// What a side's pawns and knights attack, and what its sliders reach.
pub(super) fn attack_map(pos: &Position, side: Color) -> (Bitboard, Bitboard) {
    let occupied = pos.occupied();
    let mut steps = Bitboard::EMPTY;
    for from in pos.by_color_role(side, Role::Pawn).squares() {
        steps = steps | attacks::pawn_attacks(side, from);
    }
    for from in pos.by_color_role(side, Role::Knight).squares() {
        steps = steps | attacks::knight_attacks(from);
    }
    let mut reach = Bitboard::EMPTY;
    for from in pos.by_color_role(side, Role::Bishop).squares() {
        reach = reach | attacks::bishop_attacks(from, occupied);
    }
    for from in pos.by_color_role(side, Role::Rook).squares() {
        reach = reach | attacks::rook_attacks(from, occupied);
    }
    for from in pos.by_color_role(side, Role::Queen).squares() {
        reach = reach | attacks::queen_attacks(from, occupied);
    }
    (steps, reach)
}
