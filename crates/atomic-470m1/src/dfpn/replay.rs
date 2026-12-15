//! The null-threat replay: the win the attacker would have at once if the
//! defender passed, replayed on every defence it still answers.
//!
//! Provenance: adapted from provari `v0.1.0` (`src/dfpn.rs`, the passed-position
//! replay); see `PROVENANCE.md`.

use super::mates::mated;
use super::simulate::SIMULATION;
use super::*;

impl<G: Guide, O: Observer, S: ProofSink> Dfpn<G, O, S> {
    /// Replays on a defender position's open defences the win the attacker
    /// would have at once if the defender passed: the first move the tactics
    /// that score moves find winning (an explosion, a check every evasion of
    /// loses, a double threat no defence parries, or a move into a known
    /// proof). It becomes the passed position's proof, and each defence it
    /// still answers is proven by replaying it, as a proven sibling's proof
    /// is replayed; a defence that parries it starts at half its proof
    /// number. Plain moves are not tried: they win at once only into a known
    /// proof.
    pub(super) fn replay_threat(&mut self, pos: &Position, remaining: u32, children: &mut [Child]) {
        let passed = pos.null();
        let left = remaining.saturating_sub(1);
        let counter = passed.halfmoves();
        if counter > LAST {
            return;
        }
        if self.proof_at(passed.hash(), counter).is_none() {
            let mover = Mover::new(&passed);
            let mut win = None;
            // The moves first, their table reads started, as `children` does.
            let mut moves = std::mem::take(&mut self.scratch);
            moves.clear();
            let filtering = self.table().filtering();
            for &m in passed.pseudo_legal().as_slice() {
                if mover.plain(m) || !mover.legal(m) {
                    continue;
                }
                let effect = mover.effect(m);
                self.prefetch_child(effect.hash, left, filtering);
                moves.push((m, effect, !filtering));
            }
            if filtering {
                self.read_filter(&mut moves, left);
            }
            self.mark_repetitions(passed.halfmoves());
            for &(m, effect, seen) in &moves {
                // Only whether the move wins at once counts here, so a check
                // needs one surviving evasion, not their number.
                let child = self.evaluate(&passed, &mover, m, &effect, seen, true, left, 1);
                if child.value.numbers.proof != 0 {
                    continue;
                }
                let (length, limit) = if child.exploded {
                    (0, u32::MAX)
                } else if let Some(proof) = self
                    .proof_at(child.hash, child.counter)
                    .or_else(|| self.recomputed(&passed.play(m)))
                {
                    (proof.length, proof.limit)
                } else {
                    continue;
                };
                let mates = !child.exploded && mated(length, limit);
                let limit = if child.counter == 0 {
                    LAST
                } else {
                    limit.saturating_sub(1).min(LAST)
                };
                let proof = Proof {
                    m: Some(m),
                    length: length + 1,
                    limit,
                };
                win = Some((proof, mates));
                break;
            }
            self.scratch = moves;
            let Some((proof, mates)) = win else {
                return;
            };
            self.keep_proof(&passed, proof, mates);
        }
        for child in children.iter_mut() {
            if child.value.numbers.proof == 0 || child.value.numbers.disproof == 0 {
                continue;
            }
            let position = pos.play(child.m);
            let mut budget = SIMULATION;
            let mut line = std::mem::take(&mut self.line);
            let reached = self.simulate(&position, &passed, remaining, &mut budget, &mut line);
            self.line = line;
            if reached.is_some_and(|(length, _)| length <= remaining) {
                child.value = Value::WON;
                child.simulated = true;
            } else if child.fresh {
                child.value.numbers.proof = (child.value.numbers.proof / 2).max(1);
            }
        }
    }
}
