//! Recording a proven position: the shortest attacker proof or every defence's,
//! which proofs are kept, and the two moments the proof table fills and drops
//! its mates in one.
//!
//! Provenance: adapted from provari `v0.1.0` (`src/dfpn.rs`, proof recording and
//! `drop_mates`); see `PROVENANCE.md`.

use super::mates::mated;
use super::*;
use std::sync::atomic::Ordering::Relaxed;

impl<G: Guide, O: Observer, S: ProofSink> Dfpn<G, O, S> {
    /// Keeps an attacker position's proof, mated whether its move mates,
    /// unless it explodes the king at once: those make up most short proofs,
    /// and replays make many of them.
    pub(super) fn keep_proof(&mut self, pos: &Position, proof: Proof, mated: bool) {
        if proof.length <= 1 && self.exploding(pos) == Some(proof) {
            return;
        }
        self.keep_attacker(pos, proof, mated);
    }

    /// Keeps an attacker position's proof, mated whether its move mates. Once
    /// the proofs have dropped their mates in one, a position that has one
    /// keeps no proof, and drops any it kept before: a parent may count on
    /// the mate, as `recomputed` finds it, and a longer proof found by lookup
    /// would make the parent's win longer than it says. The table notes the
    /// mate instead, so that meeting the position again costs a check of its
    /// move rather than a node.
    pub(super) fn keep_attacker(&mut self, pos: &Position, proof: Proof, mated: bool) {
        let hash = pos.hash();
        if self.mates_kept() {
            if !mated {
                self.add_proof(hash, proof);
                return;
            }
            self.table().note(hash);
            if self.proofs().add_mate_with_sink(hash, proof, &self.sink) {
                return;
            }
            // Dropped with the others.
            self.drop_mates();
        }
        let mate = if mated {
            proof.m
        } else {
            self.mate_in_one(pos)
        };
        match mate {
            Some(m) => {
                self.proofs().remove(hash);
                // With a limit, the table's keys count the moves left.
                if self.budget.most().is_none() {
                    self.table().put(hash, Known::Mate(m.proof_bits()), 1);
                    self.puts += usize::from(self.together);
                    self.refresh_filter();
                }
            }
            None => self.add_proof(hash, proof),
        }
    }

    /// Records a proven position: attacking, through the shortest winning
    /// move; defending, through every defence.
    pub(super) fn record_proof(
        &mut self,
        pos: &Position,
        hash: u64,
        children: &[Child],
        attacking: bool,
    ) {
        // A child's proof seen from here: its length, the highest counter
        // here it holds at, which a capture or pawn move frees, and whether it
        // is the defender mated.
        let reach = |child: &Child| -> Option<(u32, u32, bool)> {
            let counter = child.counter;
            let (length, limit) = if child.exploded {
                (0, u32::MAX)
            } else if child.winning {
                (1, LAST)
            } else {
                if child.value.numbers.proof != 0 {
                    return None;
                }
                let proof = self
                    .proof_at(child.hash, counter)
                    .or_else(|| self.recomputed(&pos.play(child.m)))?;
                (proof.length, proof.limit)
            };
            let mates = !child.exploded && mated(length, limit);
            let limit = if counter == 0 {
                LAST
            } else {
                limit.saturating_sub(1).min(LAST)
            };
            Some((length, limit, mates))
        };
        let proof = if attacking {
            children
                .iter()
                .filter(|child| !child.group)
                .filter_map(|child| reach(child).map(|reached| (child.m, reached)))
                .min_by_key(|&(_, (length, limit, _))| (length, Reverse(limit)))
                .map(|(m, (length, limit, mates))| {
                    let proof = Proof {
                        m: Some(m),
                        length: length + 1,
                        limit,
                    };
                    (proof, mates)
                })
        } else {
            children
                .iter()
                .map(reach)
                .try_fold(
                    Proof {
                        m: None,
                        length: 0,
                        limit: LAST,
                    },
                    |proof, reached| {
                        let (length, limit, _) = reached?;
                        Some(Proof {
                            m: None,
                            length: proof.length.max(length),
                            limit: proof.limit.min(limit),
                        })
                    },
                )
                .map(|proof| (proof, false))
        };
        if attacking && let Some((Proof { m: Some(m), .. }, _)) = proof {
            let index = history_index(pos, m);
            self.attack_history[index] = self.attack_history[index].saturating_add(1);
        }
        if let Some((proof, mates)) = proof {
            debug_assert_eq!(hash, pos.hash());
            // An attacker's shortest win longer than one move leaves no mate
            // in one there: one would have been shorter.
            if attacking && proof.length <= 1 {
                self.keep_proof(pos, proof, mates);
            } else if attacking
                || !(pos.halfmoves() < LAST && children.iter().all(|child| child.winning))
            {
                self.add_proof(hash, proof);
            }
        }
    }

    /// Keeps a proof. When the proofs fill, the first time they drop their
    /// mates in one (`drop_mates`), and the second the search stops.
    pub(super) fn add_proof(&mut self, hash: u64, proof: Proof) {
        self.table().note(hash);
        if self.proofs().add_with_sink(hash, proof, &self.sink) {
            return;
        }
        if self.mates_kept() {
            self.drop_mates();
            if self.proofs().add_with_sink(hash, proof, &self.sink) {
                return;
            }
        }
        self.full = true;
        self.budget.stop();
        if self.together {
            self.store.full.store(true, Relaxed);
            self.store.stop.store(true, Relaxed);
        }
    }

    /// Drops the mates in one from the proofs, so that the search goes on once
    /// they fill: from then on it keeps none (`keep_attacker`), and works each
    /// out again where it needs one (`recomputed`).
    fn drop_mates(&mut self) {
        if self.together {
            return self.drop_mates_alone();
        }
        self.store.mates_kept.store(false, Relaxed);
        self.proofs().drop_mates();
    }
}
