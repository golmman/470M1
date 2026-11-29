//! Material and replies: whether either side can still win, whether a side
//! has a legal move, and how many of its replies are safe.
//!
//! Provenance: adapted from provari `src/moves.rs`; moved here by plan 6, no
//! code re-copied. See `PROVENANCE.md`.
use crate::board::{Effect, Position};
use crate::types::{self, BitboardExt, Color, Role};

use super::Mover;

impl Mover<'_> {
    /// Whether `color` might no longer win after a capture or promotion: only
    /// with at most two pieces besides its king, or bishops alone on the board,
    /// can it be so. Anything else keeps a way to explode the other king.
    pub fn might_end_material(&self, color: Color, effect: &Effect) -> bool {
        let kings = self.pos.by_role(Role::Commoner);
        let pieces = self.pos.by_color(color) & effect.occupied & !kings;
        let bishops_only = (effect.occupied & !kings & !self.pos.by_role(Role::Bishop)).is_empty();
        pieces.count() <= 2 || bishops_only
    }
}

/// Whether `color` can no longer win, by the checker's broad Atomic rule.
pub fn cannot_win(pos: &Position, color: Color) -> bool {
    let kings = pos.by_role(Role::Commoner);
    let mine = pos.by_color(color);
    let other = pos.by_color(color.flip());
    if (other & kings).is_empty() {
        return false;
    }
    if (mine & !kings).is_empty() {
        return true;
    }
    // While the other side has pieces, one of them may explode beside its king,
    // unless only bishops that cannot reach one another remain.
    if (other & !kings).any() {
        let bishops = pos.by_role(Role::Bishop);
        if pos.occupied() == kings | bishops {
            let white = bishops & pos.by_color(Color::White);
            let black = bishops & pos.by_color(Color::Black);
            if (white & types::DARK_SQUARES).is_empty() {
                return (black & types::LIGHT_SQUARES).is_empty();
            }
            if (white & types::LIGHT_SQUARES).is_empty() {
                return (black & types::DARK_SQUARES).is_empty();
            }
        }
        return false;
    }
    if pos.by_role(Role::Queen).any() || pos.by_role(Role::Pawn).any() {
        return false;
    }
    let knights = pos.by_role(Role::Knight);
    if (knights | pos.by_role(Role::Bishop) | pos.by_role(Role::Rook)).count() == 1 {
        return true;
    }
    if pos.occupied() == kings | knights {
        return knights.count() <= 2;
    }
    false
}

/// Whether the side to move has a legal move, and how many of its legal
/// moves do not let the other side explode its king at once, counting up to
/// `most`: what a check's scoring needs, in one pass over the moves.
pub fn replies(pos: &Position, most: u32) -> (bool, u32) {
    let mover = Mover::new(pos);
    let mut any = false;
    let mut safe = 0;
    for &m in pos.pseudo_legal().as_slice() {
        if mover.legal(m) {
            any = true;
            if !mover.exposes(m, &mover.effect(m)) {
                safe += 1;
                if safe >= most {
                    break;
                }
            }
        }
    }
    (any, safe)
}

/// Whether the side to move has a legal move, trying king moves first.
pub fn has_legal_move(pos: &Position) -> bool {
    let mover = Mover::new(pos);
    pos.pseudo_legal()
        .as_slice()
        .iter()
        .rev()
        .any(|m| mover.legal(*m))
}
