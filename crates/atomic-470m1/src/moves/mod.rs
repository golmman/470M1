//! Adapted from provari `bceb1ee1faf7d9cf2422eb89c931be69ae30619d`
//! (`src/moves.rs`): per-position move precomputation and legality; tablebase,
//! NNUE, model, web and UCI code removed. This tree is plan 6's split of that
//! one file; see `PROVENANCE.md`. `Mover`'s fields stay private here, so every
//! child module reaches them; a helper stays private unless a sibling uses it,
//! and then `pub(super)` stops at `moves` and never widens the crate's surface.
//! What the search needs to know of each move of a position, worked out from
//! the position and the move as Atomic-Stockfish works it out, without
//! playing it: legality, checks, and whether either side could then explode
//! the other king at once. Per position an engine keeps pins, the squares
//! that check the other king, and attack maps, which settle most moves with
//! a bit test; the rest are judged from the occupancy the move leaves.

use atomic_movegen::{Counts, LegalityContext};

use crate::board::Position;
use crate::types::{Bitboard, BitboardExt, Color, Role, Square, attacks};

mod check;
mod explosion;
mod exposure;
mod map;
mod material;
mod rules;
mod threat;

pub use explosion::exploding_capture;
use map::{attack_map, blockers};
pub use material::{cannot_win, has_legal_move, replies};

/// Works out one position's moves.
pub struct Mover<'a> {
    pos: &'a Position,
    us: Color,
    /// The node-local legality context and the counts it was built from.
    context: LegalityContext,
    counts: Counts,
    /// The side to move is in check.
    in_check: bool,
    /// The parent's occupancy, shared by legality, the fast path and effects.
    occupied: Bitboard,
    our_king: Option<Square>,
    their_king: Option<Square>,
    /// Our pieces whose quiet moves need a legality test: every piece while
    /// our king is in check, the pinned ones otherwise, none while the kings
    /// touch, since touching kings are never in check.
    tested: Bitboard,
    /// The kings touch, so no move but a king's checks the other one.
    touching: bool,
    /// For each role, the squares from which it checks the other king.
    check_squares: [Bitboard; Role::NB],
    /// Our pieces alone between one of our sliders and the other king.
    uncovering: Bitboard,
    ours: Bitboard,
    theirs: Bitboard,
    /// The squares beside our king and away from theirs, where a piece of
    /// ours explodes our king when taken, and our pieces on them.
    beside_us: Bitboard,
    exposed: Bitboard,
    beside_them: Bitboard,
    /// What their pawns and knights attack, what their sliders reach, and
    /// their diagonal and straight sliders.
    their_steps: Bitboard,
    their_reach: Bitboard,
    their_diagonal: Bitboard,
    their_straight: Bitboard,
    /// Their pieces beside their king and away from ours, and our pieces
    /// alone between one of our sliders and one of those.
    targets: Bitboard,
    uncovering_targets: Bitboard,
}

impl<'a> Mover<'a> {
    pub fn new(pos: &'a Position) -> Mover<'a> {
        let us = pos.turn();
        let ours = pos.by_color(us);
        let theirs = pos.by_color(us.flip());
        let occupied = pos.occupied();
        let our_king = pos.king(us);
        let their_king = pos.king(us.flip());
        let touching = matches!((our_king, their_king),
            (Some(ours), Some(theirs)) if attacks::king_attacks(ours).contains(theirs));
        let mut state = atomic_movegen::StateInfo::new();
        pos.board().populate_state(&mut state);
        let counts = Counts::from(&state);
        let in_check = !state.checkers.is_empty();
        let context = pos.board().legality_context_with_state(counts, &state);
        let tested = match our_king {
            _ if touching => Bitboard::EMPTY,
            _ if in_check => ours,
            Some(_) => Bitboard(state.pinned.0) & ours,
            None => ours,
        };
        let mut check_squares = [Bitboard::EMPTY; Role::NB];
        let mut uncovering = Bitboard::EMPTY;
        if let Some(king) = their_king
            && !touching
        {
            check_squares[Role::Pawn as usize] = attacks::pawn_attacks(us.flip(), king);
            check_squares[Role::Knight as usize] = attacks::knight_attacks(king);
            check_squares[Role::Bishop as usize] = attacks::bishop_attacks(king, occupied);
            check_squares[Role::Rook as usize] = attacks::rook_attacks(king, occupied);
            check_squares[Role::Queen as usize] =
                check_squares[Role::Bishop as usize] | check_squares[Role::Rook as usize];
            uncovering = blockers(pos, king, us) & ours;
        }
        let beside = |king: Option<Square>| king.map_or(Bitboard::EMPTY, attacks::king_attacks);
        let beside_us = beside(our_king) & !beside(their_king);
        let targets = beside(their_king) & !beside(our_king) & theirs;
        let (their_steps, their_reach) = attack_map(pos, us.flip());
        let mut uncovering_targets = Bitboard::EMPTY;
        for target in targets.squares() {
            uncovering_targets = uncovering_targets | blockers(pos, target, us) & ours;
        }
        let diagonal = pos.by_role(Role::Bishop) | pos.by_role(Role::Queen);
        let straight = pos.by_role(Role::Rook) | pos.by_role(Role::Queen);
        Mover {
            pos,
            us,
            context,
            counts,
            in_check,
            occupied,
            our_king,
            their_king,
            tested,
            touching,
            check_squares,
            uncovering,
            ours,
            theirs,
            beside_us,
            exposed: beside_us & ours,
            beside_them: beside(their_king),
            their_steps,
            their_reach,
            their_diagonal: diagonal & theirs,
            their_straight: straight & theirs,
            targets,
            uncovering_targets,
        }
    }

    /// Whether the side to move is in check, from the context already built
    /// for legality, so the search does not ask the position again.
    #[inline]
    pub fn in_check(&self) -> bool {
        self.in_check
    }

    /// The squares from which one of our roles checks the other king, as the
    /// evaluation needs them; empty when the kings touch or there is no king.
    #[inline]
    pub(crate) fn check_squares(&self) -> &[Bitboard; Role::NB] {
        &self.check_squares
    }
}

#[cfg(test)]
mod tests;
