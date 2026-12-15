//! Mates, explosions and which proofs are worked out again rather than kept: the
//! positions the search settles without a search.
//!
//! Provenance: adapted from provari `v0.1.0` (`src/dfpn.rs`, mates and
//! explosions); see `PROVENANCE.md`.

use super::*;

impl<G: Guide, O: Observer, S: ProofSink> Dfpn<G, O, S> {
    /// The proof of a position, defender to move, in which every move lets
    /// the attacker explode the king at once, short of the 50-move limit: a
    /// win in two attacker moves, settled without a search and not kept.
    pub(super) fn exposed(&self, pos: &Position) -> Option<Proof> {
        if pos.halfmoves() >= LAST {
            return None;
        }
        let mover = Mover::new(pos);
        let mut any = false;
        let mut limit = LAST;
        for &reply in pos.pseudo_legal().as_slice() {
            if !mover.legal(reply) {
                continue;
            }
            let effect = mover.effect(reply);
            if mover.explodes_them(&effect) || !mover.exposes(reply, &effect) {
                return None;
            }
            any = true;
            // Where a reply leaves the 50-move counter running, the win holds
            // at one counter less.
            if effect.counter != 0 {
                limit = LAST - 1;
            }
        }
        any.then_some(Proof {
            m: None,
            length: 1,
            limit,
        })
    }

    /// The proof of a position whose proof is not kept because it comes out
    /// the same whenever it is worked out again: the attacker exploding the
    /// king at once, the defender mated, or a defence after which every move
    /// lets the king be exploded; and once the proofs have dropped them, a
    /// mate in one.
    pub(super) fn recomputed(&self, pos: &Position) -> Option<Proof> {
        if pos.turn() == self.attacker {
            let m = self.explosion(pos).or_else(|| self.dropped_mate(pos))?;
            return Some(Proof {
                m: Some(m),
                length: 1,
                limit: LAST,
            });
        }
        if pos.in_check() && !moves::has_legal_move(pos) {
            return Some(Proof::FINISHED);
        }
        self.exposed(pos)
    }

    /// A check the defender has no move against, before the 50-move limit.
    pub(super) fn mate_in_one(&self, pos: &Position) -> Option<Move> {
        if pos.halfmoves() > LAST {
            return None;
        }
        let mover = Mover::new(pos);
        pos.pseudo_legal()
            .as_slice()
            .iter()
            .copied()
            .find(|&m| mates(&mover, pos, m))
    }

    /// A mate in one, once the proofs have dropped them and keep none.
    pub(super) fn dropped_mate(&self, pos: &Position) -> Option<Move> {
        if self.mates_kept() {
            None
        } else {
            self.mate_in_one(pos)
        }
    }

    /// Whether a move mates at once in an attacker position, as `mate_in_one`
    /// finds a mate: how a mate in one the table notes is checked.
    pub(super) fn mates_with(&self, pos: &Position, m: Move) -> bool {
        pos.turn() == self.attacker
            && pos.halfmoves() <= LAST
            && pos.is_pseudo_legal(m)
            && mates(&Mover::new(pos), pos, m)
    }

    /// The proof of the attacker exploding the king at once.
    pub(super) fn exploding(&self, pos: &Position) -> Option<Proof> {
        self.explosion(pos).map(|m| Proof {
            m: Some(m),
            length: 1,
            limit: LAST,
        })
    }

    /// The attacker's capture that explodes the defender's king at once before
    /// the 50-move limit: the proof of a position whose proof is not kept.
    pub(super) fn explosion(&self, pos: &Position) -> Option<Move> {
        if pos.halfmoves() > LAST {
            return None;
        }
        moves::exploding_capture(pos, self.attacker)
    }

    /// The value of a mate, if the side to move, in check, is mated.
    pub(super) fn mated(&self, pos: &Position) -> Option<Value> {
        if moves::has_legal_move(pos) {
            return None;
        }
        Some(if pos.turn() == self.attacker {
            Value::DRAWN
        } else {
            Value::WON
        })
    }
}

/// Whether a pseudo-legal move mates: a check the other side has no move
/// against, rather than an explosion of its king.
pub(super) fn mates(mover: &Mover, pos: &Position, m: Move) -> bool {
    // Plain moves check nothing, and telling them costs a bit test.
    if mover.plain(m) || !mover.legal(m) {
        return false;
    }
    let effect = mover.effect(m);
    !mover.explodes_them(&effect)
        && mover.gives_check(m, &effect)
        && !moves::has_legal_move(&pos.play(m))
}

/// Whether a child's proof, by its length and limit, is a finished game: for
/// a defender position, mated.
pub(super) fn mated(length: u32, limit: u32) -> bool {
    length == Proof::FINISHED.length && limit == Proof::FINISHED.limit
}
impl Proof {
    /// A finished game: won at any counter.
    pub(super) const FINISHED: Proof = Proof {
        m: None,
        length: 0,
        limit: u32::MAX,
    };
}
