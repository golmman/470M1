//! The descent: `mid` proves one position within its thresholds, expands it, and
//! combines its children until one is settled.
//!
//! Provenance: adapted from provari `v0.1.0` (`src/dfpn.rs`, the descent); see
//! `PROVENANCE.md`.

use super::memory::GROUP;
use super::simulate::SIMULATION;
use super::together::REFRESH_AFTER;
use super::*;

impl<G: Guide, O: Observer, S: ProofSink> Dfpn<G, O, S> {
    pub(super) fn mid(&mut self, pos: &Position, proof_limit: u32, disproof_limit: u32) -> Value {
        let start = self.nodes;
        let hash = pos.hash();
        let counter = pos.halfmoves();
        let remaining = self.remaining(self.path.len());
        // A transposition may have settled the position, or taken it past the
        // limits, since its parent looked.
        if self.proof_within(hash, counter, remaining).is_some() {
            return Value::WON;
        }
        // Out of attacker moves, a game that goes on is lost to the limit.
        if remaining == 0 {
            return Value::DRAWN;
        }
        let key = self.key(hash, remaining);
        let known = self.lookup(key, counter, |m| self.mates_with(pos, m));
        // A mate in one the table notes comes back won, its disproof number
        // past every limit.
        if let Some(value) = known {
            let numbers = value.numbers;
            if numbers.disproof == 0
                || numbers.proof >= proof_limit
                || numbers.disproof >= disproof_limit
            {
                return value;
            }
        }
        self.tick();
        self.expansions += 1;
        let attacking = pos.turn() == self.attacker;
        let level = self.path.len();
        if self.buffers.len() <= level {
            self.buffers.resize_with(level + 1, Vec::new);
        }
        let mut children = std::mem::take(&mut self.buffers[level]);
        let depth = level as u32;
        let (step, in_check) = self.children(pos, attacking, remaining, &mut children, depth);
        if !attacking && known.is_none() && !children.is_empty() && !in_check {
            self.replay_threat(pos, remaining, &mut children);
        }
        if children.is_empty() {
            self.buffers[level] = children;
            // A mate is settled before the search reaches it, except at the
            // root; anything else is a stalemate, a draw.
            let value = if in_check {
                self.mated(pos).unwrap_or(Value::DRAWN)
            } else {
                Value::DRAWN
            };
            return self.settle(key, counter, value, 1);
        }
        self.path.push(hash);
        let mut opened = None;
        // Together: this thread's nodes when it last read the children.
        let mut read = self.nodes;
        let (value, best) = loop {
            let (value, best, second) = if self.together {
                combine(&children, attacking, self.seed, |child, d| {
                    self.crowded(child, d)
                })
            } else {
                combine(&children, attacking, self.seed, |_, d| d)
            };
            if depth == 0 {
                self.live_root = Some((value.numbers.proof, value.numbers.disproof));
            }
            let numbers = value.numbers;
            if numbers.proof == 0
                || numbers.disproof == 0
                || numbers.proof >= proof_limit
                || numbers.disproof >= disproof_limit
                || self.budget.stopped()
            {
                break (value, best);
            }
            if children[best].group {
                children.swap_remove(best);
                opened = Some(children.len());
                self.path.pop();
                self.open_group(pos, remaining, &mut children, step, depth);
                self.path.push(hash);
                continue;
            }
            let current = children[best].value.numbers;
            let (child_proof, child_disproof) = if attacking {
                (
                    proof_limit.min(widen(second)),
                    share(disproof_limit, numbers.disproof, current.disproof),
                )
            } else {
                (
                    share(proof_limit, numbers.proof, current.proof),
                    disproof_limit.min(widen(second)),
                )
            };
            let next = pos.play(children[best].m);
            debug_assert_eq!(next.hash(), children[best].hash);
            // Together, the other threads see this one below the child while
            // it searches there.
            let busy = self.together.then(|| busy_slot(children[best].hash));
            if let Some(slot) = busy {
                self.store.busy[slot].fetch_add(1, Relaxed);
            }
            let value = self.mid(&next, child_proof, child_disproof);
            if let Some(slot) = busy {
                self.store.busy[slot].fetch_sub(1, Relaxed);
            }
            children[best].value = value;
            // A defence just proven may prove its siblings too: replay its
            // proof on each defence still open.
            if !attacking && value.numbers.proof == 0 {
                for (index, sibling) in children.iter_mut().enumerate() {
                    let open =
                        sibling.value.numbers.proof != 0 && sibling.value.numbers.disproof != 0;
                    if index == best || sibling.simulated || !open {
                        continue;
                    }
                    sibling.simulated = true;
                    let position = pos.play(sibling.m);
                    let mut left = SIMULATION;
                    let mut line = std::mem::take(&mut self.line);
                    let reached = self.simulate(&position, &next, remaining, &mut left, &mut line);
                    self.line = line;
                    if reached.is_some_and(|(length, _)| length <= remaining) {
                        debug_assert!(
                            self.full
                                || self.proof_at(sibling.hash, sibling.counter).is_some()
                                || self.recomputed(&position).is_some()
                        );
                        sibling.value = Value::WON;
                    }
                }
            }
            if self.together && !self.budget.stopped() && self.nodes - read >= REFRESH_AFTER {
                read = self.nodes;
                self.refresh(pos, &mut children);
            }
        };
        self.path.pop();
        if !attacking && value.numbers.disproof == 0 {
            let index = history_index(pos, children[best].m);
            self.defense_history[index] = self.defense_history[index].saturating_add(1);
        }
        // Repeating this position, or one after it, refutes it on any line.
        let value = if value.cycle >= depth {
            Value {
                cycle: ANY_LINE,
                ..value
            }
        } else {
            value
        };
        if let Some(first) = opened
            && value.numbers.proof != 0
            && !self.budget.stopped()
        {
            let plain = &children[first..];
            let proof = plain.iter().map(|child| child.value.numbers.proof).min();
            let disproof = plain
                .iter()
                .map(|child| child.value.numbers.disproof)
                .fold(0, u32::saturating_add);
            if let Some(proof) = proof
                && proof != 0
                && proof < INFINITY
                && disproof != 0
            {
                let numbers = Numbers {
                    proof,
                    disproof: disproof.min(INFINITY - 1),
                };
                self.store(
                    key ^ GROUP,
                    counter,
                    Value::open(numbers),
                    self.nodes - start,
                );
            }
        }
        if value.numbers.proof == 0 {
            self.record_proof(pos, hash, &children, attacking);
            debug_assert!(
                self.full
                    || self.proof_at(hash, counter).is_some()
                    || self.recomputed(pos).is_some(),
                "a win without a proof"
            );
        } else if !self.budget.stopped() {
            self.store(key, counter, value, self.nodes - start);
        }
        self.buffers[level] = children;
        value
    }
}
