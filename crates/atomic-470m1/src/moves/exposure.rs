//! Whether a legal move lets the other side explode our king at once.
//!
//! Provenance: adapted from provari `src/moves.rs`; moved here by plan 6, no
//! code re-copied. See `PROVENANCE.md`.
use crate::board::{Effect, Move};
use crate::types::{Bitboard, BitboardExt, Role, Square, attacks};

use super::Mover;
use super::explosion::ep_explodes;

impl Mover<'_> {
    /// Whether, after a legal move, the other side could explode our king at
    /// once. A quiet move takes nothing, so their pawns and knights attack
    /// what they did, and a slider's attacks change only through the squares
    /// the move touches.
    pub fn exposes(&self, m: Move, effect: &Effect) -> bool {
        let (from, to) = (m.from(), m.to());
        let occupied = effect.occupied;
        if !effect.capture && !m.is_castle() {
            let exposed = if Some(from) == self.our_king {
                attacks::king_attacks(to) & self.ours.without(from) & !self.beside_them
            } else {
                self.exposed.without(from) | (self.beside_us & Bitboard::square_bb(to))
            };
            let covered = if (exposed & self.their_steps).any() {
                true
            } else if !self.their_reach.contains(from) && !self.their_reach.contains(to) {
                (exposed & self.their_reach).any()
            } else {
                exposed.squares().any(|square| {
                    (attacks::bishop_attacks(square, occupied) & self.their_diagonal).any()
                        || (attacks::rook_attacks(square, occupied) & self.their_straight).any()
                })
            };
            return covered || (self.ep_threat(m) && self.ep_exposes(m, effect));
        }
        // A capture or castling: judge the board it leaves.
        let Some(our_king) = self
            .our_king_after(m)
            .filter(|king| occupied.contains(*king))
        else {
            return false;
        };
        let Some(their_king) = self.their_king.filter(|king| occupied.contains(*king)) else {
            return false;
        };
        let ours = self.ours_after(m, effect);
        let exposed = attacks::king_attacks(our_king) & ours & !attacks::king_attacks(their_king);
        let capturers = self.theirs & occupied & !self.pos.by_role(Role::Commoner);
        exposed
            .squares()
            .any(|square| (self.pos.attackers_to(square, occupied) & capturers).any())
    }

    /// Whether a double push `m` lets an enemy pawn take en passant.
    fn ep_threat(&self, m: Move) -> bool {
        if !self.pos.is_double_push(m) {
            return false;
        }
        let (from, to) = (m.from(), m.to());
        let passed = Square::from_u8(((from as u32 + to as u32) / 2) as u8);
        (attacks::pawn_attacks(self.us, passed)
            & self.pos.by_color_role(self.us.flip(), Role::Pawn))
        .any()
    }

    /// Whether the en passant capture a double push `m` allows explodes our
    /// king: the passed square is beside our king and away from theirs.
    fn ep_exposes(&self, m: Move, effect: &Effect) -> bool {
        let (from, to) = (m.from(), m.to());
        let passed = Square::from_u8(((from as u32 + to as u32) / 2) as u8);
        let victim = self
            .our_king_after(m)
            .filter(|king| effect.occupied.contains(*king));
        ep_explodes(passed, victim, self.their_king)
    }
}
