//! Repetition and Kawano's simulation: a proven sibling's proof replayed on the
//! other defences, and the line a replay walks.
//!
//! Provenance: adapted from provari `v0.1.0` (`src/dfpn.rs`, simulation and
//! repetition); see `PROVENANCE.md`.

use super::mates::mated;
use super::*;

/// How many positions a replay of a sibling's proof may visit.
pub(super) const SIMULATION: u32 = 16;

impl<G: Guide, O: Observer> Dfpn<G, O> {
    /// The depth of a child's position on the current line, if it repeats
    /// one. The line ends with the child's parent's parent, and only positions
    /// since the last capture or pawn move can recur, with the same side to
    /// move: an even number of plies back.
    pub(super) fn repeated(&self, hash: u64, counter: u32) -> Option<u32> {
        let bit = (hash >> 54) as usize;
        if self.repetitions[bit >> 6] & (1 << (bit & 63)) == 0 {
            return None;
        }
        let len = self.path.len();
        let back = (counter as usize).min(len + 1);
        (2..=back)
            .step_by(2)
            .map(|plies| len + 1 - plies)
            .find(|&depth| self.path[depth] == hash)
            .map(|depth| depth as u32)
    }

    /// Sets the bits `repeated` reads for the moves of a position whose
    /// 50-move counter is `counter`: their children's counters are at most one
    /// more, so only the line's positions that many plies back, with the
    /// children's side to move, could repeat.
    pub(super) fn mark_repetitions(&mut self, counter: u32) {
        self.repetitions = [0; 16];
        let len = self.path.len();
        let back = (counter as usize + 1).min(len + 1);
        for plies in (2..=back).step_by(2) {
            let bit = (self.path[len + 1 - plies] >> 54) as usize;
            self.repetitions[bit >> 6] |= 1 << (bit & 63);
        }
    }

    /// Tries to prove `pos`, attacker to move, by replaying the proof of
    /// `guide`, a similar position (Kawano's simulation): the attacker plays
    /// the guide's winning moves, and every defence must be answered by a
    /// known proof, an explosion at once, or the same defence in the guide.
    /// The proofs it finds are recorded as the search records its own, so it
    /// is exact; it gives up when the budget runs out. Under a limit, a proof
    /// must take at most `remaining` attacker moves: a known one that takes
    /// more leaves the replay to look for a shorter one.
    pub(super) fn simulate(
        &mut self,
        pos: &Position,
        guide: &Position,
        remaining: u32,
        budget: &mut u32,
        line: &mut Vec<u64>,
    ) -> Option<(u32, u32)> {
        let counter = pos.halfmoves();
        if let Some(proof) = self.proof_at(pos.hash(), counter)
            && proof.length <= remaining
        {
            return Some((proof.length, proof.limit));
        }
        if counter > LAST || *budget == 0 || remaining == 0 || self.on_line(pos.hash(), line) {
            return None;
        }
        *budget -= 1;
        self.nodes += 1;
        let m = match self.proof_at(guide.hash(), guide.halfmoves()) {
            Some(proof) => proof.m?,
            None => self.explosion(guide).or_else(|| self.dropped_mate(guide))?,
        };
        if !pos.is_pseudo_legal(m) || !pos.legal(m) {
            return None;
        }
        let after = pos.play(m);
        line.push(pos.hash());
        let reached = self.simulate_defences(&after, &guide.play(m), remaining - 1, budget, line);
        line.pop();
        let (length, limit) = reached?;
        let mates = mated(length, limit);
        let limit = if after.halfmoves() == 0 {
            LAST
        } else {
            limit.saturating_sub(1).min(LAST)
        };
        let proof = Proof {
            m: Some(m),
            length: length + 1,
            limit,
        };
        // A capture that explodes the king at once is not kept.
        if after.king(self.attacker.flip()).is_some() {
            self.keep_attacker(pos, proof, mates);
        }
        Some((proof.length, proof.limit))
    }

    /// The defender's side of `simulate`, with `remaining` attacker moves
    /// left.
    pub(super) fn simulate_defences(
        &mut self,
        pos: &Position,
        guide: &Position,
        remaining: u32,
        budget: &mut u32,
        line: &mut Vec<u64>,
    ) -> Option<(u32, u32)> {
        if pos.king(self.attacker.flip()).is_none() {
            return Some((0, u32::MAX));
        }
        let counter = pos.halfmoves();
        if let Some(proof) = self.proof_at(pos.hash(), counter)
            && proof.length <= remaining
        {
            return Some((proof.length, proof.limit));
        }
        if counter > LAST || self.on_line(pos.hash(), line) {
            return None;
        }
        let mover = Mover::new(pos);
        let mut length = 0;
        let mut limit = LAST;
        let mut defences = 0;
        line.push(pos.hash());
        let mut answered = true;
        // Whether every defence lets the king be exploded at once, which
        // makes the proof one `recomputed` finds again.
        let mut exposed = true;
        for &reply in pos.pseudo_legal().as_slice() {
            if !mover.legal(reply) {
                continue;
            }
            defences += 1;
            let effect = mover.effect(reply);
            if mover.explodes_them(&effect) {
                answered = false;
                break;
            }
            let next = pos.play(reply);
            let exposing = next.halfmoves() <= LAST && mover.exposes(reply, &effect);
            exposed &= exposing;
            let reached = if exposing {
                moves::exploding_capture(&next, self.attacker)
                    .filter(|_| remaining > 0)
                    .map(|_| (1, LAST))
            } else if let Some(proof) = self
                .proof_at(next.hash(), next.halfmoves())
                .filter(|proof| proof.length <= remaining)
            {
                Some((proof.length, proof.limit))
            } else if guide.is_pseudo_legal(reply) && guide.legal(reply) {
                self.simulate(&next, &guide.play(reply), remaining, budget, line)
            } else {
                None
            };
            let Some((reply_length, reply_limit)) = reached else {
                answered = false;
                break;
            };
            length = length.max(reply_length);
            limit = limit.min(if next.halfmoves() == 0 {
                LAST
            } else {
                reply_limit.saturating_sub(1).min(LAST)
            });
        }
        line.pop();
        // No defence at all is a mate if in check, else a stalemate.
        if !answered || (defences == 0 && !pos.in_check()) {
            return None;
        }
        let proof = if defences == 0 {
            Proof::FINISHED
        } else {
            Proof {
                m: None,
                length,
                limit,
            }
        };
        // A mate, or a defence every move of which lets the king be exploded,
        // is not kept: `recomputed` finds it again.
        if defences != 0 && !(exposed && counter < LAST) {
            self.add_proof(pos.hash(), proof);
        }
        debug_assert!(
            defences != 0 && !(exposed && counter < LAST) || self.recomputed(pos) == Some(proof)
        );
        Some((proof.length, proof.limit))
    }

    /// Whether a position is on the search's line or the replay's.
    pub(super) fn on_line(&self, hash: u64, line: &[u64]) -> bool {
        self.path.contains(&hash) || line.contains(&hash)
    }
}
