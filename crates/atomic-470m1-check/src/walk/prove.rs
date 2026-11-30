//! The compact walk's proving step: a move, its defences, and the two-move
//! checks the proof leaves out.
//!
//! Provenance: adapted from provari `src/check.rs`; split here by plan 7, no
//! code re-copied. See `PROVENANCE.md`.
use shakmaty::{Move, Position, uci::UciMove, variant::Atomic};

use crate::compact::number;
use crate::error::Rejection;
use crate::limits::LAST;
use crate::rules::{fen, legal};

use super::{State, Walker};

impl Walker<'_> {
    pub(super) fn prove(
        &mut self,
        pos: &Atomic,
        id: u32,
        legal: Vec<Move>,
    ) -> Result<(u32, u32), Rejection> {
        let mut moves: Vec<(Atomic, u32, bool)> = Vec::with_capacity(legal.len());
        for m in legal {
            let mut next = pos.clone();
            next.play_unchecked(m);
            let check = next.is_check();
            if Self::won_at_once(&next, m.is_capture(), check) {
                return Ok((1, LAST));
            }
            moves.push((next, number(m), check));
        }
        moves.sort_by_key(|&(_, number, check)| (!check, number));
        for (next, _, check) in &moves {
            if !check {
                break;
            }
            if let Some((length, holds)) = self.wins_in_two(next) {
                return Ok((length, through(next, holds)));
            }
        }
        let index = *self
            .moves
            .get(self.next)
            .ok_or_else(|| Rejection::invalid("the proof's moves run out"))?
            as usize;
        self.next += 1;
        let Some((next, ..)) = moves.get(index) else {
            return Err(Rejection::invalid(format!(
                "move {index} of {} in {}",
                moves.len(),
                fen(pos)
            )));
        };
        let next = next.clone();
        let next_id = self.id(&next);
        self.edges[id as usize].push(next_id);
        let (length, holds) = self.defender_to_move(&next, next_id)?;
        Ok((1 + length, through(&next, holds)))
    }

    /// Whether a check leaves the defender lost at once whatever it does:
    /// every defence lets a capture win at once; and the length then, with the
    /// counter up to which that holds.
    #[inline(never)]
    fn wins_in_two(&self, pos: &Atomic) -> Option<(u32, u32)> {
        let replies = pos.legal_moves();
        if self.judge(pos, &replies) != State::Open {
            return None;
        }
        let (mut longest, mut holds) = (0, LAST);
        for reply in replies {
            let mut next = pos.clone();
            next.play_unchecked(reply);
            let legal = next.legal_moves();
            if self.judge(&next, &legal) != State::Open {
                return None;
            }
            if !Self::capture_wins(&next, &legal) {
                return None;
            }
            longest = 1;
            holds = holds.min(through(&next, LAST));
        }
        Some((1 + longest, holds))
    }

    fn capture_wins(pos: &Atomic, legal: &[Move]) -> bool {
        legal.iter().any(|m| {
            m.is_capture() && {
                let mut next = pos.clone();
                next.play_unchecked(*m);
                let check = next.is_check();
                Self::won_at_once(&next, true, check)
            }
        })
    }

    /// Follows every defence, in square order, and returns the longest,
    /// with the counter up to which every defence still loses.
    pub(super) fn defender_to_move(
        &mut self,
        pos: &Atomic,
        id: u32,
    ) -> Result<(u32, u32), Rejection> {
        let mut replies = legal(pos);
        match self.judge(pos, &replies) {
            State::Won => return Ok((0, LAST)),
            State::Failed => {
                return Err(Rejection::invalid(format!(
                    "the line ends without the attacker winning: {}",
                    fen(pos)
                )));
            }
            State::Open => {}
        }
        if !self.line.insert(id) {
            return Err(Rejection::invalid(format!("a line repeats {}", fen(pos))));
        }
        replies.sort_by_key(|&m| number(m));
        let (mut longest, mut holds) = (0, LAST);
        for reply in replies {
            let mut next = pos.clone();
            next.play_unchecked(reply);
            let legal = legal(&next);
            if self.judge(&next, &legal) != State::Open {
                return Err(Rejection::invalid(format!(
                    "the defence {} ends the line without the attacker winning: {}",
                    UciMove::from_standard(reply),
                    fen(pos)
                )));
            }
            let next_id = self.id(&next);
            self.edges[id as usize].push(next_id);
            let (length, after) = self.attacker_to_move(&next, next_id, legal)?;
            longest = longest.max(length);
            holds = holds.min(through(&next, after));
        }
        self.line.remove(&id);
        Ok((longest, holds))
    }
}

/// The counter up to which a position's proof holds through its move to
/// `next`, whose own proof holds up to `holds`: `LAST` after a capture or
/// pawn move, which resets the counter, and otherwise one below `holds`, as
/// `next`'s counter is one above.
pub(crate) fn through(next: &Atomic, holds: u32) -> u32 {
    if next.halfmoves() == 0 {
        LAST
    } else {
        holds.saturating_sub(1)
    }
}
