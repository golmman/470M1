//! The checkpointable descent: an explicit frame machine that mirrors `mid`
//! Size note: this mirrors `mid` stage for stage with explicit frames; keeping
//! it one file makes the identity test against `mid` direct.
//! exactly, pauses at the existing wall tick, and continues from the saved
//! frames after a checkpoint is written.

use std::mem::take;

use super::super::memory::GROUP;
use super::super::simulate::SIMULATION;
use super::super::*;
use super::SolveOutcome;
use super::frame::{Frame, Stage};

#[allow(clippy::large_enum_variant)]
enum Step {
    Done(Value),
    Again,
    Child(Frame),
}

impl<G: Guide, O: Observer, S: ProofSink> Dfpn<G, O, S> {
    /// Enables the checkpointable descent, optionally pausing for a
    /// checkpoint every `every` seconds.
    pub fn enable_resumable(&mut self, every: Option<std::time::Duration>) {
        self.resumable = true;
        self.checkpoint_every = every;
        if let Some(every) = every {
            self.next_checkpoint = Instant::now() + every;
        }
    }

    /// Whether the checkpointable descent is active.
    pub fn resumable(&self) -> bool {
        self.resumable
    }

    /// Starts or continues the checkpointable search; returns when the root is
    /// settled or the search pauses for a checkpoint.
    pub fn solve_or_pause(&mut self, root: &Position) -> SolveOutcome {
        debug_assert!(!self.together, "exact resume is single-threaded");
        if !self.resumable_started {
            self.resumable_started = true;
            self.live_root = None;
            match status(root, self.attacker) {
                Status::Won => {
                    self.add_proof(root.hash(), Proof::FINISHED);
                    self.root_numbers = Some((0, INFINITY));
                    return SolveOutcome::Finished(Some(0));
                }
                Status::Over => {
                    self.root_numbers = Some((INFINITY, 0));
                    return SolveOutcome::Finished(None);
                }
                Status::Open => {}
            }
            self.root_attacking = root.turn() == self.attacker;
            self.frames.clear();
            self.frames
                .push(Frame::new(root.clone(), INFINITY, INFINITY));
        } else if self.paused {
            self.paused = false;
            if let Some(every) = self.checkpoint_every {
                self.next_checkpoint = Instant::now() + every;
            }
        }
        let Some(value) = self.drive_resumable() else {
            return SolveOutcome::Paused;
        };
        let numbers = value.numbers;
        self.root_numbers = Some((numbers.proof, numbers.disproof));
        if numbers.proof != 0 || self.full {
            return SolveOutcome::Finished(None);
        }
        let moves = self
            .proof_at(root.hash(), root.halfmoves())
            .or_else(|| self.recomputed(root))
            .map(|proof| proof.length);
        SolveOutcome::Finished(moves)
    }

    /// Runs frames until the root finishes or a tick pauses the search.
    fn drive_resumable(&mut self) -> Option<Value> {
        let mut returned: Option<Value> = None;
        loop {
            if self.paused {
                return None;
            }
            let Some(mut frame) = self.frames.pop() else {
                return returned.take();
            };
            match frame.stage {
                Stage::Prelude => {
                    if let Some(value) = self.prelude(&mut frame) {
                        if let Some(root) = self.deliver(value, &mut returned) {
                            return Some(root);
                        }
                    } else if self.paused {
                        self.frames.push(frame);
                        return None;
                    } else {
                        self.frames.push(frame);
                    }
                }
                Stage::AfterTick => {
                    if let Some(value) = self.after_tick(&mut frame) {
                        if let Some(root) = self.deliver(value, &mut returned) {
                            return Some(root);
                        }
                    } else {
                        self.frames.push(frame);
                    }
                }
                Stage::Loop => match self.loop_step(&mut frame) {
                    Step::Done(value) => {
                        if let Some(root) = self.deliver(value, &mut returned) {
                            return Some(root);
                        }
                    }
                    Step::Again => self.frames.push(frame),
                    Step::Child(child) => {
                        self.frames.push(frame);
                        self.frames.push(child);
                    }
                },
                Stage::AwaitingChild => {
                    let value = returned
                        .take()
                        .expect("invariant: a child frame delivered its value");
                    self.after_child(&mut frame, value);
                    frame.stage = Stage::Loop;
                    self.frames.push(frame);
                }
            }
        }
    }

    /// Hands a finished frame's value to its parent or returns it as the
    /// root's value.
    fn deliver(&mut self, value: Value, returned: &mut Option<Value>) -> Option<Value> {
        if self.frames.is_empty() {
            Some(value)
        } else {
            *returned = Some(value);
            None
        }
    }

    /// The prelude before the expansion; returns a value for an early
    /// return, else leaves the frame at `AfterTick` or pauses.
    fn prelude(&mut self, frame: &mut Frame) -> Option<Value> {
        frame.start = self.nodes;
        frame.hash = frame.pos.hash();
        frame.counter = frame.pos.halfmoves();
        frame.remaining = self.remaining(self.path.len());
        if self
            .proof_within(frame.hash, frame.counter, frame.remaining)
            .is_some()
        {
            return Some(Value::WON);
        }
        if frame.remaining == 0 {
            return Some(Value::DRAWN);
        }
        frame.key = self.key(frame.hash, frame.remaining);
        let known = self.lookup(frame.key, frame.counter, |m| self.mates_with(&frame.pos, m));
        if let Some(value) = known {
            let numbers = value.numbers;
            if numbers.disproof == 0
                || numbers.proof >= frame.proof_limit
                || numbers.disproof >= frame.disproof_limit
            {
                return Some(value);
            }
        }
        frame.known = known;
        self.tick();
        frame.stage = Stage::AfterTick;
        None
    }

    /// The expansion after the tick; returns a value when the position is
    /// settled with no children.
    fn after_tick(&mut self, frame: &mut Frame) -> Option<Value> {
        self.expansions += 1;
        frame.attacking = frame.pos.turn() == self.attacker;
        frame.level = self.path.len();
        if self.buffers.len() <= frame.level {
            self.buffers.resize_with(frame.level + 1, Vec::new);
        }
        frame.children = take(&mut self.buffers[frame.level]);
        frame.depth = frame.level as u32;
        let (step, in_check) = self.children(
            &frame.pos,
            frame.attacking,
            frame.remaining,
            &mut frame.children,
            frame.depth,
        );
        frame.step = step;
        frame.in_check = in_check;
        if !frame.attacking && frame.known.is_none() && !frame.children.is_empty() && !in_check {
            let remaining = frame.remaining;
            self.replay_threat(&frame.pos, remaining, &mut frame.children);
        }
        if frame.children.is_empty() {
            self.buffers[frame.level] = take(&mut frame.children);
            let value = if in_check {
                self.mated(&frame.pos).unwrap_or(Value::DRAWN)
            } else {
                Value::DRAWN
            };
            let key = frame.key;
            let counter = frame.counter;
            return Some(self.settle(key, counter, value, 1));
        }
        self.path.push(frame.hash);
        frame.opened = None;
        frame.read = self.nodes;
        frame.stage = Stage::Loop;
        None
    }

    /// One iteration of the children-combining loop.
    fn loop_step(&mut self, frame: &mut Frame) -> Step {
        let (value, best, second) = combine(&frame.children, frame.attacking, self.seed, |_, d| d);
        if frame.depth == 0 {
            self.live_root = Some((value.numbers.proof, value.numbers.disproof));
        }
        let numbers = value.numbers;
        if numbers.proof == 0
            || numbers.disproof == 0
            || numbers.proof >= frame.proof_limit
            || numbers.disproof >= frame.disproof_limit
            || self.budget.stopped()
        {
            return Step::Done(self.finish_frame(frame, value, best));
        }
        if frame.children[best].group {
            frame.children.swap_remove(best);
            frame.opened = Some(frame.children.len());
            self.path.pop();
            let (pos, remaining, step, depth) =
                (frame.pos.clone(), frame.remaining, frame.step, frame.depth);
            self.open_group(&pos, remaining, &mut frame.children, step, depth);
            self.path.push(frame.hash);
            return Step::Again;
        }
        let current = frame.children[best].value.numbers;
        let (child_proof, child_disproof) = if frame.attacking {
            (
                frame.proof_limit.min(widen(second)),
                share(frame.disproof_limit, numbers.disproof, current.disproof),
            )
        } else {
            (
                share(frame.proof_limit, numbers.proof, current.proof),
                frame.disproof_limit.min(widen(second)),
            )
        };
        let next = frame.pos.play(frame.children[best].m);
        debug_assert_eq!(next.hash(), frame.children[best].hash);
        frame.best = best;
        frame.next = Some(next.clone());
        frame.child_proof = child_proof;
        frame.child_disproof = child_disproof;
        frame.stage = Stage::AwaitingChild;
        Step::Child(Frame::new(next, child_proof, child_disproof))
    }

    /// Applies a child frame's value to its waiting parent.
    fn after_child(&mut self, frame: &mut Frame, value: Value) {
        let best = frame.best;
        frame.children[best].value = value;
        if !frame.attacking && value.numbers.proof == 0 {
            let next = frame
                .next
                .take()
                .expect("invariant: an awaiting parent has its child position");
            let remaining = frame.remaining;
            let Frame { pos, children, .. } = frame;
            for (index, sibling) in children.iter_mut().enumerate() {
                let open = sibling.value.numbers.proof != 0 && sibling.value.numbers.disproof != 0;
                if index == best || sibling.simulated || !open {
                    continue;
                }
                sibling.simulated = true;
                let position = pos.play(sibling.m);
                let mut left = SIMULATION;
                let mut line = take(&mut self.line);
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
    }

    /// The post-loop bookkeeping of `mid`.
    fn finish_frame(&mut self, frame: &mut Frame, value: Value, best: usize) -> Value {
        self.path.pop();
        if !frame.attacking && value.numbers.disproof == 0 {
            let index = history_index(&frame.pos, frame.children[best].m);
            self.defense_history[index] = self.defense_history[index].saturating_add(1);
        }
        let value = if value.cycle >= frame.depth {
            Value {
                cycle: ANY_LINE,
                ..value
            }
        } else {
            value
        };
        if let Some(first) = frame.opened
            && value.numbers.proof != 0
            && !self.budget.stopped()
        {
            let plain = &frame.children[first..];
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
                let key = frame.key ^ GROUP;
                let counter = frame.counter;
                let work = self.nodes - frame.start;
                self.store(key, counter, Value::open(numbers), work);
            }
        }
        if value.numbers.proof == 0 {
            self.record_proof(&frame.pos, frame.hash, &frame.children, frame.attacking);
            debug_assert!(
                self.full
                    || self.proof_at(frame.hash, frame.counter).is_some()
                    || self.recomputed(&frame.pos).is_some(),
                "a win without a proof"
            );
        } else if !self.budget.stopped() {
            let key = frame.key;
            let counter = frame.counter;
            let work = self.nodes - frame.start;
            self.store(key, counter, value, work);
        }
        self.buffers[frame.level] = take(&mut frame.children);
        value
    }
}
