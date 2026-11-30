//! The move rules: a move's effect, legality, and where the king and our
//! pieces stand after it.
//!
//! Provenance: adapted from provari `src/moves.rs`; moved here by plan 6, no
//! code re-copied. See `PROVENANCE.md`.
use crate::board::{Effect, Move};
use crate::types::{Bitboard, BitboardExt, Square, castle_king_to, castle_rook_to, castle_side};

use super::Mover;

impl Mover<'_> {
    #[inline]
    pub fn effect(&self, m: Move) -> Effect {
        self.pos
            .effect_with_occupancy(m, self.occupied, self.counts)
    }

    /// The squares of a quiet move by a piece other than the king.
    pub(super) fn quiet(&self, m: Move) -> Option<(Square, Square)> {
        let (from, to) = (m.from(), m.to());
        let quiet = !m.is_castle()
            && !m.is_en_passant()
            && !self.occupied.contains(to)
            && Some(from) != self.our_king;
        quiet.then_some((from, to))
    }

    /// Whether a pseudo-legal move is legal: a quiet move by a piece that is
    /// neither the king nor tested always is.
    #[inline]
    pub fn legal(&self, m: Move) -> bool {
        if let Some((from, _)) = self.quiet(m)
            && !self.tested.contains(from)
        {
            return true;
        }
        self.context.legal(m.native())
    }

    /// Where our king stands after a legal move.
    pub(super) fn our_king_after(&self, m: Move) -> Option<Square> {
        let (from, to) = (m.from(), m.to());
        if m.is_castle() {
            Some(castle_king_to(castle_side(to < from), self.us))
        } else if Some(from) == self.our_king {
            Some(to)
        } else {
            self.our_king
        }
    }

    /// Our pieces after a legal move, by the board's occupancy after it.
    pub(super) fn ours_after(&self, m: Move, effect: &Effect) -> Bitboard {
        let (from, to) = (m.from(), m.to());
        if m.is_castle() {
            let side = castle_side(to < from);
            return self
                .ours
                .without(from)
                .without(to)
                .with(castle_king_to(side, self.us))
                .with(castle_rook_to(side, self.us));
        }
        if effect.capture {
            return self.ours & effect.occupied;
        }
        self.ours.without(from).with(to)
    }
}
