//! How a game stands for the attacker, and the proof's move order and
//! capture test.
//!
//! Provenance: adapted from provari `src/format.rs`; moved here by plan 6, no
//! code re-copied. See `PROVENANCE.md`.
use crate::board::{Move, Position};
use crate::moves;
use crate::types::{Color, Role, castle_king_to, castle_side};

/// How a game stands for the attacker.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum State {
    Won,
    /// Over otherwise, or at the 50-move limit.
    Failed,
    Open,
}

/// How the game stands under the prover's Atomic rules: a king exploded, a
/// mate, a stalemate, too little material for either side to win, the
/// 50-move limit. `legal` holds the side to move's legal moves.
pub(super) fn judge(pos: &Position, attacker: Color, legal: &[Move]) -> State {
    if pos.king(attacker.flip()).is_none() {
        return State::Won;
    }
    if pos.king(attacker).is_none() {
        return State::Failed;
    }
    if legal.is_empty() {
        return if pos.in_check() && pos.turn() != attacker {
            State::Won
        } else {
            State::Failed
        };
    }
    if moves::cannot_win(pos, Color::White) && moves::cannot_win(pos, Color::Black) {
        return State::Failed;
    }
    if pos.halfmoves() >= 100 {
        return State::Failed;
    }
    State::Open
}

/// Whether the attacker's move just played won at once: the defender's king
/// exploded, which only a capture does, or the defender mated, which only a
/// check does.
pub(super) fn won_at_once(next: &Position, attacker: Color, capture: bool, check: bool) -> bool {
    (capture && next.king(attacker.flip()).is_none()) || (check && !moves::has_legal_move(next))
}

/// A move's number in the format's order: the square it leaves, the square it
/// reaches (the king's, castling), its promotion.
pub(super) fn number(pos: &Position, m: Move) -> u32 {
    let to = if m.is_castle() {
        castle_king_to(castle_side(m.to() < m.from()), pos.turn())
    } else {
        m.to()
    };
    let promotion = match m.promotion() {
        None => 0,
        Some(Role::Knight) => 1,
        Some(Role::Bishop) => 2,
        Some(Role::Rook) => 3,
        Some(_) => 4,
    };
    (m.from() as u32 * 64 + to as u32) * 5 + promotion
}

pub(super) fn is_capture(pos: &Position, m: Move) -> bool {
    m.is_en_passant()
        || pos
            .piece_at(m.to())
            .is_some_and(|piece| piece.color() != Some(pos.turn()))
}
