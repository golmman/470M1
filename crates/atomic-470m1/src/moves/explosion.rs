//! Explosions: whether a move explodes the other king, and the capture that
//! explodes it at once.
//!
//! Provenance: adapted from provari `src/moves.rs`; moved here by plan 6, no
//! code re-copied. See `PROVENANCE.md`.
use crate::board::{Effect, Move, Position};
use crate::types::{Bitboard, BitboardExt, Color, Role, Square, attacks};

use super::Mover;

impl Mover<'_> {
    /// Whether a legal move explodes the other king.
    pub fn explodes_them(&self, effect: &Effect) -> bool {
        effect.capture
            && self
                .their_king
                .is_some_and(|king| !effect.occupied.contains(king))
    }
}

/// A capture by `side`, as if it were to move, that explodes the other king:
/// of a piece beside that king, by a piece other than a king, and away from
/// its own king, which the blast would take too. Such a capture is legal
/// whatever else it exposes, since the game ends with it.
pub fn exploding_capture(pos: &Position, side: Color) -> Option<Move> {
    let king = pos.king(side.flip())?;
    let own = pos
        .king(side)
        .map_or(Bitboard::EMPTY, attacks::king_attacks);
    let targets = attacks::king_attacks(king) & pos.by_color(side.flip()) & !own;
    let capturers = pos.by_color(side) & !pos.by_role(Role::Commoner);
    targets
        .squares()
        .find_map(|to| {
            let from = (pos.attackers_to(to, pos.occupied()) & capturers).first()?;
            Some(pos.capture_move(from, to))
        })
        .or_else(|| exploding_en_passant(pos, side, king))
}

/// An en passant capture by `side` that explodes the other king beside the
/// passed square, which is empty and so not among the piece targets.
fn exploding_en_passant(pos: &Position, side: Color, king: Square) -> Option<Move> {
    if pos.turn() != side {
        return None;
    }
    let to = pos.maybe_ep_square()?;
    let takers = pos.attackers_to(to, pos.occupied()) & pos.by_color_role(side, Role::Pawn);
    let from = takers.first()?;
    if !ep_explodes(to, Some(king), pos.king(side)) {
        return None;
    }
    let m = pos.en_passant_move(from, to);
    pos.legal(m).then_some(m)
}

/// Whether an en passant capture on `to` explodes `victim`: the blast there
/// takes the victim and, beside the taker's own king, would take it too.
pub(super) fn ep_explodes(to: Square, victim: Option<Square>, taker: Option<Square>) -> bool {
    let beside =
        |king: Option<Square>| king.is_some_and(|king| attacks::king_attacks(king).contains(to));
    beside(victim) && !beside(taker)
}
