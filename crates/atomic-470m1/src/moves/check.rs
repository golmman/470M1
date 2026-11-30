//! Whether a legal move gives check.
//!
//! Provenance: adapted from provari `src/moves.rs`; moved here by plan 6, no
//! code re-copied. See `PROVENANCE.md`.
use crate::board::{Effect, Move};
use crate::types::{
    Bitboard, BitboardExt, Role, aligned, attacks, attacks_from, castle_rook_to, castle_side,
};

use super::Mover;

impl Mover<'_> {
    /// Whether a legal move checks the other king: for a quiet move other
    /// than a king's or a promotion, from the check squares and the uncovering
    /// pieces; otherwise from the occupancy it leaves.
    pub fn gives_check(&self, m: Move, effect: &Effect) -> bool {
        let Some(their_king) = self.their_king else {
            return false;
        };
        let (from, to) = (m.from(), m.to());
        if let Some((from, to)) = self.quiet(m)
            && m.promotion().is_none()
        {
            let role = self
                .pos
                .role_at(from)
                .expect("invariant: a legal move's from-square holds a piece");
            return !self.touching
                && (self.check_squares[role as usize].contains(to)
                    || (self.uncovering.contains(from) && !aligned(from, to, their_king)));
        }
        // A king checks only by uncovering a slider, unless it leaves the
        // other king, whose attackers then count again.
        if Some(from) == self.our_king && !m.is_castle() && !self.touching {
            return !attacks::king_attacks(to).contains(their_king)
                && self.uncovering.contains(from)
                && !aligned(from, to, their_king);
        }
        let occupied = effect.occupied;
        if !occupied.contains(their_king) {
            return false;
        }
        let our_king = self.our_king_after(m);
        if our_king.is_some_and(|king| attacks::king_attacks(king).contains(their_king)) {
            return false;
        }
        // The pieces that stayed where they were, then the one that landed.
        let landed = if m.is_castle() {
            let side = castle_side(to < from);
            Some((castle_rook_to(side, self.us), Role::Rook))
        } else if effect.capture || Some(from) == self.our_king {
            None
        } else {
            let role = self
                .pos
                .role_at(from)
                .expect("invariant: a legal move's from-square holds a piece");
            Some((to, m.promotion().unwrap_or(role)))
        };
        let mut vacated = Bitboard::square_bb(from);
        if m.is_castle() {
            vacated.add(to);
        }
        let stayed = self.ours & occupied & !vacated & !self.pos.by_role(Role::Commoner);
        if (self.pos.attackers_to(their_king, occupied) & stayed).any() {
            return true;
        }
        landed.is_some_and(|(square, role)| {
            attacks_from(role, self.us, square, occupied).contains(their_king)
        })
    }
}
