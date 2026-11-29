//! The threat judgements: connecting kings, plain moves, blasts that are
//! cheap to parry, and immediate threats.
//!
//! Provenance: adapted from provari `src/moves.rs`; moved here by plan 6, no
//! code re-copied. See `PROVENANCE.md`.
use crate::board::{Effect, Move};
use crate::types::{
    Bitboard, BitboardExt, Role, attacks, attacks_from, castle_rook_to, castle_side,
};

use super::Mover;
use super::map::piece_value;

impl Mover<'_> {
    /// Whether after a legal move their king touches ours, or can step beside
    /// it, where neither king can be checked or exploded.
    pub fn connectable(&self, m: Move, effect: &Effect) -> bool {
        let (Some(their_king), Some(our_king)) = (self.their_king, self.our_king_after(m)) else {
            return false;
        };
        let theirs = attacks::king_attacks(their_king);
        theirs.contains(our_king)
            || (theirs & attacks::king_attacks(our_king) & !effect.occupied).any()
    }

    /// Whether a pseudo-legal move is plain: quiet, by a piece other than the
    /// king, neither promoting nor uncovering anything, and neither checking
    /// nor threatening to explode their king. Exact, and much cheaper than
    /// scoring the move.
    pub fn plain(&self, m: Move) -> bool {
        let Some((from, to)) = self.quiet(m) else {
            return false;
        };
        if m.promotion().is_some() || (self.uncovering | self.uncovering_targets).contains(from) {
            return false;
        }
        let role = self
            .pos
            .role_at(from)
            .expect("invariant: a legal move's from-square holds a piece");
        if !self.touching && self.check_squares[role as usize].contains(to) {
            return false;
        }
        let occupied = self.occupied ^ Bitboard::square_bb(from) ^ Bitboard::square_bb(to);
        (attacks_from(role, self.us, to, occupied) & self.targets).is_empty()
    }

    /// Whether the defender can blow up the piece a quiet move just moved
    /// without losing material, which makes the threat it brings cheap to
    /// parry and a plain move a gift: their cheapest capture on its square,
    /// blast and all.
    pub fn blasted_cheaply(&self, m: Move, effect: &Effect) -> bool {
        let Some((from, to)) = self.quiet(m) else {
            return false;
        };
        let occupied = effect.occupied;
        let ring = attacks::king_attacks(to) & occupied;
        // Taking beside one's own king is suicide, and beside ours a win the
        // search has seen already.
        if self.their_king.is_some_and(|king| ring.contains(king)) {
            return false;
        }
        let theirs = self.theirs & occupied;
        let capturers =
            self.pos.attackers_to(to, occupied) & theirs & !self.pos.by_role(Role::Commoner);
        if capturers.is_empty() {
            return false;
        }
        let role = m.promotion().unwrap_or_else(|| {
            self.pos
                .role_at(from)
                .expect("invariant: a legal move's from-square holds a piece")
        });
        let destroyed = ring & !self.pos.by_role(Role::Pawn);
        let mut gain = piece_value(role);
        for square in destroyed.squares() {
            let value = self.pos.role_at(square).map_or(0, piece_value);
            gain += if theirs.contains(square) {
                -value
            } else {
                value
            };
        }
        // A capturer inside the blast is lost anyway; one outside costs itself.
        let cost = capturers
            .squares()
            .map(|square| {
                if destroyed.contains(square) {
                    0
                } else {
                    self.pos.role_at(square).map_or(0, piece_value)
                }
            })
            .min()
            .unwrap_or(0);
        gain - cost >= 0
    }

    /// After a legal move, how many of their pieces we could take to explode
    /// their king at once. A position with such a threat already wins at
    /// once, which makes the answer moot there; elsewhere a quiet move other
    /// than a king's threatens only with the moved piece, or by uncovering a
    /// slider.
    pub fn threats(&self, m: Move, effect: &Effect) -> u32 {
        if let Some((from, to)) = self.quiet(m)
            && !self.uncovering_targets.contains(from)
        {
            let role = m.promotion().unwrap_or_else(|| {
                self.pos
                    .role_at(from)
                    .expect("invariant: a legal move's from-square holds a piece")
            });
            let attacked = attacks_from(role, self.us, to, effect.occupied);
            return (attacked & self.targets).count();
        }
        // Otherwise judge the board the move leaves.
        let occupied = effect.occupied;
        let Some(their_king) = self.their_king.filter(|king| occupied.contains(*king)) else {
            return 0;
        };
        let near_ours = self
            .our_king_after(m)
            .map_or(Bitboard::EMPTY, attacks::king_attacks);
        let targets = attacks::king_attacks(their_king) & self.theirs & occupied & !near_ours;
        if targets.is_empty() {
            return 0;
        }
        let (from, to) = (m.from(), m.to());
        let mut vacated = Bitboard::square_bb(from);
        if m.is_castle() {
            vacated.add(to);
        }
        let stayed = self.ours & occupied & !vacated & !self.pos.by_role(Role::Commoner);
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
        let landed_attacks = landed.map_or(Bitboard::EMPTY, |(square, role)| {
            attacks_from(role, self.us, square, occupied)
        });
        targets
            .squares()
            .filter(|&target| {
                landed_attacks.contains(target)
                    || (self.pos.attackers_to(target, occupied) & stayed).any()
            })
            .count() as u32
    }
}
